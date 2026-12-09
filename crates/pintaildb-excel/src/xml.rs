// Ported from pintaildb-excel src/excel/include/xlsx/xml_parser.hpp (XMLParser) @ 253b166. The extension drives expat
// with callbacks and suspends it when a chunk is full; here quick-xml is pulled one event at a time, so a reader
// that has what it needs simply stops pulling.

use std::borrow::Cow;
use std::io::BufReader;

use pintaildb_common::{Error, ErrorKind, Result};
use quick_xml::events::{BytesStart, Event};

use crate::zip::EntryReader;

/// An event of the document, with entity and character references resolved in text.
pub enum XmlEvent {
    /// an element starts (an empty element is a start and an end)
    Start(BytesStart<'static>),
    /// an element ends: its name, with its prefix
    End(Vec<u8>),
    /// character data
    Text(Vec<u8>),
    /// the document ended
    Eof,
}

/// `XMLParser`: a document read as a stream of events.
pub struct XmlReader {
    reader: quick_xml::Reader<BufReader<EntryReader>>,
    buf: Vec<u8>,
}

fn parse_error(position: u64, error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::Io, format!("XML parse error at byte {position}: {error}"))
}

impl XmlReader {
    pub fn new(entry: EntryReader) -> Self {
        let mut reader = quick_xml::Reader::from_reader(BufReader::with_capacity(1 << 16, entry));
        let config = reader.config_mut();
        config.expand_empty_elements = true;
        config.trim_text(false);
        Self {
            reader,
            buf: Vec::with_capacity(1024),
        }
    }

    /// The next event that matters to a reader: elements and their text (comments, declarations and processing
    /// instructions are skipped).
    pub fn next(&mut self) -> Result<XmlEvent> {
        loop {
            self.buf.clear();
            let event = self
                .reader
                .read_event_into(&mut self.buf)
                .map_err(|e| parse_error(self.reader.error_position(), e))?;
            let position = self.reader.buffer_position();
            return Ok(match event {
                Event::Start(start) => XmlEvent::Start(start.into_owned()),
                Event::End(end) => XmlEvent::End(end.name().as_ref().to_vec()),
                Event::Text(text) => {
                    let content = text.xml_content().map_err(|e| parse_error(position, e))?;
                    XmlEvent::Text(match content {
                        Cow::Borrowed(s) => s.as_bytes().to_vec(),
                        Cow::Owned(s) => s.into_bytes(),
                    })
                }
                Event::CData(data) => XmlEvent::Text(data.into_inner().into_owned()),
                Event::GeneralRef(reference) => {
                    if reference.is_char_ref() {
                        let c = reference
                            .resolve_char_ref()
                            .map_err(|e| parse_error(position, e))?
                            .ok_or_else(|| parse_error(position, "a character reference to no character"))?;
                        let mut utf8 = [0u8; 4];
                        XmlEvent::Text(c.encode_utf8(&mut utf8).as_bytes().to_vec())
                    } else {
                        let name = reference.decode().map_err(|e| parse_error(position, e))?;
                        match quick_xml::escape::resolve_predefined_entity(&name) {
                            Some(resolved) => XmlEvent::Text(resolved.as_bytes().to_vec()),
                            None => {
                                return Err(parse_error(position, format!("undefined entity &{name};")));
                            }
                        }
                    }
                }
                Event::Eof => XmlEvent::Eof,
                Event::Empty(_) | Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_) => continue,
            });
        }
    }
}

/// `MatchTag`: whether the element `name` is `tag`, whatever its namespace prefix.
pub fn match_tag(tag: &[u8], name: &[u8]) -> bool {
    let local = match name.iter().position(|&c| c == b':') {
        Some(colon) => &name[colon + 1..],
        None => name,
    };
    local == tag
}

/// The value of the attribute `key` (as written, with its prefix) of `start`, unescaped.
pub fn attribute(start: &BytesStart<'_>, key: &[u8]) -> Result<Option<String>> {
    for attr in start.attributes().with_checks(false) {
        let attr = attr.map_err(|e| parse_error(0, e))?;
        if attr.key.as_ref() == key {
            let value = attr.unescape_value().map_err(|e| parse_error(0, e))?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}
