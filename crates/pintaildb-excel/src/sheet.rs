// Ported from pintaildb-excel src/excel/include/xlsx/parsers/worksheet_parser.hpp @ 253b166: the rows and cells of a
// worksheet (`SheetParserBase`), and the readers built on them: `RangeSniffer`, `HeaderSniffer` and `SheetParser`.

use pintaildb_common::{Error, ErrorKind, Result};

use crate::parsers::leading_integer;
use crate::parts::{Cell, CellPos, CellRange, CellType, MAX_CELL_SIZE};
use crate::xml::{XmlEvent, XmlReader, attribute, match_tag};

fn invalid_input(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

/// What [`SheetEvents`] gives: the rows and their cells, in the order of the sheet.
pub enum SheetEvent {
    BeginRow(u64),
    /// a cell: where it is, its type, its text (a shared string's index, for one of those) and its style
    Cell(CellPos, CellType, Vec<u8>, u64),
    EndRow(u64),
    /// the end of `sheetData`, or of the document
    End,
}

/// `SheetParserBase`: the events of a worksheet's `sheetData`.
pub struct SheetEvents {
    xml: XmlReader,
    state: State,
    pos: CellPos,
    cell_type: CellType,
    cell_data: Vec<u8>,
    cell_style: u64,
    done: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Start,
    SheetData,
    Row,
    Cell,
    V,
    Is,
    T,
}

impl SheetEvents {
    pub fn new(xml: XmlReader) -> Self {
        Self {
            xml,
            state: State::Start,
            pos: CellPos::new(0, 0),
            cell_type: CellType::Number,
            cell_data: Vec::new(),
            cell_style: 0,
            done: false,
        }
    }

    /// The next row or cell event.
    pub fn next(&mut self) -> Result<SheetEvent> {
        if self.done {
            return Ok(SheetEvent::End);
        }
        loop {
            match self.xml.next()? {
                XmlEvent::Start(start) => {
                    let name = start.name();
                    let name = name.as_ref();
                    match self.state {
                        State::Start if match_tag(b"sheetData", name) => self.state = State::SheetData,
                        State::SheetData if match_tag(b"row", name) => {
                            self.state = State::Row;
                            self.pos.col = 0;
                            match attribute(&start, b"r")? {
                                // TODO (as the extension has it): verify this
                                Some(r) => self.pos.row = leading_integer(r.as_bytes()).max(0) as u64,
                                None => self.pos.row += 1,
                            }
                            return Ok(SheetEvent::BeginRow(self.pos.row));
                        }
                        State::Row if match_tag(b"c", name) => {
                            self.state = State::Cell;
                            self.cell_data.clear();
                            let mut cell_type = None;
                            let mut reference = None;
                            let mut style = None;
                            for attr in start.attributes().with_checks(false) {
                                let attr = attr.map_err(|e| invalid_input(format!("XML parse error: {e}")))?;
                                match attr.key.as_ref() {
                                    b"t" => cell_type = Some(attr.value.into_owned()),
                                    b"r" => reference = Some(attr.value.into_owned()),
                                    b"s" => style = Some(attr.value.into_owned()),
                                    _ => {}
                                }
                            }
                            self.cell_style = style.map_or(0, |s| leading_integer(&s).max(0) as u64);
                            self.cell_type = cell_type.map_or(CellType::Number, |t| CellType::parse(&t));
                            match reference {
                                None => self.pos.col += 1,
                                Some(reference) => {
                                    let mut cell = CellPos::new(1, 1);
                                    if cell.try_parse(&reference).is_none() {
                                        return Err(invalid_input(format!(
                                            "Invalid cell reference in sheet: {}",
                                            String::from_utf8_lossy(&reference)
                                        )));
                                    }
                                    if cell.row != self.pos.row {
                                        return Err(invalid_input(
                                            "Cell reference does not match row reference in sheet".to_string(),
                                        ));
                                    }
                                    self.pos.col = cell.col;
                                }
                            }
                        }
                        State::Cell if match_tag(b"v", name) => self.state = State::V,
                        State::Cell if match_tag(b"is", name) => self.state = State::Is,
                        State::Is if match_tag(b"t", name) => self.state = State::T,
                        _ => {}
                    }
                }
                XmlEvent::End(name) => match self.state {
                    State::SheetData if match_tag(b"sheetData", &name) => {
                        self.done = true;
                        return Ok(SheetEvent::End);
                    }
                    State::Row if match_tag(b"row", &name) => {
                        self.state = State::SheetData;
                        return Ok(SheetEvent::EndRow(self.pos.row));
                    }
                    State::Cell if match_tag(b"c", &name) => {
                        self.state = State::Row;
                        let data = std::mem::take(&mut self.cell_data);
                        return Ok(SheetEvent::Cell(self.pos, self.cell_type, data, self.cell_style));
                    }
                    State::V if match_tag(b"v", &name) => self.state = State::Cell,
                    State::Is if match_tag(b"is", &name) => self.state = State::Cell,
                    State::T if match_tag(b"t", &name) => self.state = State::Is,
                    _ => {}
                },
                XmlEvent::Text(text) if matches!(self.state, State::V | State::T) => {
                    if self.cell_data.len() + text.len() > MAX_CELL_SIZE * 2 {
                        return Err(invalid_input(
                            "XLSX: Cell data too large (is the file corrupted?)".to_string(),
                        ));
                    }
                    self.cell_data.extend_from_slice(&text);
                }
                XmlEvent::Text(_) => {}
                XmlEvent::Eof => {
                    self.done = true;
                    return Ok(SheetEvent::End);
                }
            }
        }
    }
}

/// `RangeSniffer`: the columns of the first row with data (from its first cell with data to the cell before the
/// first empty one after), which the rest of the sheet is read in.
pub fn sniff_range(events: &mut SheetEvents) -> Result<CellRange> {
    #[derive(PartialEq)]
    enum Sniff {
        Empty,
        Found,
        Ended,
    }
    let mut state = Sniff::Empty;
    let (mut beg_col, mut end_col, mut beg_row) = (0, 0, 0);
    loop {
        match events.next()? {
            SheetEvent::Cell(pos, _, data, _) => match state {
                Sniff::Empty if !data.is_empty() => {
                    state = Sniff::Found;
                    beg_col = pos.col;
                    end_col = pos.col;
                }
                Sniff::Found if data.is_empty() => state = Sniff::Ended,
                Sniff::Found => end_col = pos.col,
                _ => {}
            },
            SheetEvent::EndRow(row) => {
                if state != Sniff::Empty {
                    beg_row = row;
                    break;
                }
                beg_col = 0;
                end_col = 0;
            }
            SheetEvent::BeginRow(_) => {}
            SheetEvent::End => break,
        }
    }
    if beg_row == 0 {
        // no row: the whole sheet
        return Ok(CellRange::default());
    }
    Ok(CellRange::new(beg_row, beg_col, u64::MAX, end_col + 1))
}

/// `XLSXHeaderMode`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderMode {
    Never,
    Maybe,
    Force,
}

/// What [`sniff_header`] finds.
pub struct SniffedHeader {
    /// the range of the data, without the header
    pub range: CellRange,
    pub header_cells: Vec<Cell>,
    /// the first data row, whose cells give the types of the columns
    pub column_cells: Vec<Cell>,
}

/// `HeaderSniffer`: the header of the range (or names for its columns) and its first row of data.
pub fn sniff_header(
    events: &mut SheetEvents,
    mut range: CellRange,
    header_mode: HeaderMode,
    absolute_range: bool,
    default_cell_type: CellType,
) -> Result<SniffedHeader> {
    let mut header_cells: Vec<Cell> = Vec::new();
    let mut column_cells: Vec<Cell> = Vec::new();
    let mut last_col = range.beg.col.wrapping_sub(1);
    let mut first_row = true;
    loop {
        match events.next()? {
            SheetEvent::BeginRow(row) => {
                if range.contains_row(row) {
                    column_cells.clear();
                    last_col = range.beg.col.wrapping_sub(1);
                }
            }
            SheetEvent::Cell(pos, ty, data, style) => {
                if !range.contains_col(pos.col) {
                    continue;
                }
                // pad the columns skipped with empty cells
                let mut col = last_col.wrapping_add(1);
                while col < pos.col {
                    column_cells.push(Cell::new(
                        default_cell_type,
                        CellPos::new(pos.row, col),
                        String::new(),
                        0,
                    ));
                    col += 1;
                }
                let data = String::from_utf8(data).map_err(|_| invalid_input("XLSX: invalid UTF-8".to_string()))?;
                column_cells.push(Cell::new(ty, pos, data, style));
                last_col = pos.col;
            }
            SheetEvent::EndRow(row) => {
                if !range.contains_row(row) {
                    column_cells.clear();
                    last_col = range.beg.col.wrapping_sub(1);
                    continue;
                }
                // pad the columns missing at the end with empty cells
                let mut col = last_col.wrapping_add(1);
                while col < range.end.col {
                    column_cells.push(Cell::new(default_cell_type, CellPos::new(row, col), String::new(), 0));
                    col += 1;
                }
                if !first_row {
                    // the first data row
                    break;
                }
                let has_header = match header_mode {
                    HeaderMode::Never => false,
                    HeaderMode::Force => true,
                    // a header is a row of strings, none of them empty
                    HeaderMode::Maybe => column_cells.iter().all(|cell| {
                        matches!(cell.ty, CellType::SharedString | CellType::InlineString) && !cell.data.is_empty()
                    }),
                };
                if !has_header {
                    // names for the columns, by their cells
                    header_cells = column_cells.clone();
                    for cell in &mut header_cells {
                        cell.ty = CellType::InlineString;
                        cell.style = 0;
                        cell.data = if absolute_range {
                            cell.pos.column_name()
                        } else {
                            cell.pos.to_string()
                        };
                    }
                    break;
                }
                header_cells = std::mem::take(&mut column_cells);
                last_col = range.beg.col.wrapping_sub(1);
                first_row = false;
                // the data starts below the header
                range.beg.row = row + 1;
            }
            SheetEvent::End => break,
        }
    }
    Ok(SniffedHeader {
        range,
        header_cells,
        column_cells,
    })
}
