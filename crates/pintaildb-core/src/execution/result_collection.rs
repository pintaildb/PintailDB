// Ported from cpp-baseline/src/common/types/column/column_data_collection.cpp (`ColumnDataAllocatorType::
// BUFFER_MANAGER_ALLOCATOR`) and cpp-baseline/src/execution/operator/helper/physical_result_collector.cpp
// @ rust-port-baseline
//
//! The rows of a materialized result. C++ gathers them in a `ColumnDataCollection` whose blocks belong to the buffer
//! manager (`ChunkFormat::BufferManaged`), which writes blocks to a temporary file when the pool needs room, so a
//! result can be larger than memory. Here the collector keeps chunks in memory while the query's memory lets it
//! ([`OperatorMemory`]) and writes the others to a temporary file ([`StoredFile`]). A chunk in a file is read back
//! when it is asked for, and not kept.

use super::temporary::{OperatorMemory, SpillFile, StoredFile, StoredReader, current, estimated_bytes};
use parking_lot::Mutex;
use pintaildb_common::column_data::ColumnDataCollection;
use pintaildb_common::memory_tag::MemoryTag;
use pintaildb_common::types::{LogicalType, PhysicalType, StringT};
use pintaildb_common::value::Value;
use pintaildb_common::vector::{DataChunk, Vector, VectorType};
use pintaildb_common::{Result, STANDARD_VECTOR_SIZE};
use std::borrow::Cow;
use std::sync::Arc;

/// A run of a result's rows: in memory, or chunks of a temporary file at their positions.
#[derive(Debug)]
enum Segment {
    /// rows in memory, and roughly what they take ([`estimated_bytes`])
    Memory(ColumnDataCollection, usize),
    File {
        file: Arc<StoredFile>,
        /// the position of each chunk and the row it starts at, counted from the segment's first row
        chunks: Vec<(u64, usize)>,
        rows: usize,
    },
}

impl Segment {
    fn rows(&self) -> usize {
        match self {
            Segment::Memory(rows, _) => rows.len(),
            Segment::File { rows, .. } => *rows,
        }
    }

    fn chunk_count(&self) -> usize {
        match self {
            Segment::Memory(rows, _) => rows.chunk_count(),
            Segment::File { chunks, .. } => chunks.len(),
        }
    }
}

/// The rows of a result, in memory as far as the memory limit let them be and in temporary files past that
/// (`ColumnDataCollection` with `ChunkFormat::BufferManaged`). The files go away with it.
#[derive(Debug)]
pub struct ResultCollection {
    types: Vec<LogicalType>,
    segments: Vec<Segment>,
    /// the first row and the first chunk of each segment
    starts: Vec<(usize, usize)>,
    count: usize,
    chunks: usize,
    /// what reads of single chunks and rows keep between them
    cache: Mutex<ReadCache>,
}

/// The chunk of a file that was read last, by its index, for reads of one row at a time, and a reader of the
/// segment it is in, by the segment's index, which reads the next chunk without a seek.
#[derive(Debug, Default)]
struct ReadCache {
    chunk: Option<(usize, Arc<DataChunk>)>,
    reader: Option<(usize, StoredReader)>,
}

impl From<ColumnDataCollection> for ResultCollection {
    fn from(rows: ColumnDataCollection) -> Self {
        let mut result = Self::new(rows.types().to_vec());
        let bytes = rows.chunks().map(estimated_bytes).sum();
        result.push_memory(rows, bytes);
        result
    }
}

impl ResultCollection {
    pub fn new(types: Vec<LogicalType>) -> Self {
        Self {
            types,
            segments: Vec::new(),
            starts: Vec::new(),
            count: 0,
            chunks: 0,
            cache: Mutex::default(),
        }
    }

    pub fn types(&self) -> &[LogicalType] {
        &self.types
    }

    pub fn column_count(&self) -> usize {
        self.types.len()
    }

    /// Rows in the result (`Count`).
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks
    }

    /// Whether some of the rows are in temporary files.
    pub fn is_offloaded(&self) -> bool {
        self.segments.iter().any(|s| matches!(s, Segment::File { .. }))
    }

    /// Roughly what the rows in memory take ([`estimated_bytes`]), as they were counted when they came in.
    pub fn memory_bytes(&self) -> usize {
        self.segments
            .iter()
            .map(|segment| match segment {
                Segment::Memory(_, bytes) => *bytes,
                Segment::File { .. } => 0,
            })
            .sum()
    }

    fn push(&mut self, segment: Segment) {
        self.starts.push((self.count, self.chunks));
        self.count += segment.rows();
        self.chunks += segment.chunk_count();
        self.segments.push(segment);
    }

    /// Adds rows in memory at the end, which take roughly `bytes`. They join the rows in memory before them when
    /// those end on a full chunk, as their chunks then move over; otherwise they are a segment of their own, as
    /// joining them would copy every row (`ColumnDataCollection::combine`).
    pub fn push_memory(&mut self, rows: ColumnDataCollection, bytes: usize) {
        if rows.is_empty() {
            return;
        }
        assert_eq!(rows.types(), self.types, "appended rows have the wrong types");
        if let Some(Segment::Memory(last, last_bytes)) = self.segments.last_mut()
            && last.len().is_multiple_of(STANDARD_VECTOR_SIZE)
        {
            let before = last.chunk_count();
            self.count += rows.len();
            last.combine(rows);
            *last_bytes += bytes;
            self.chunks += last.chunk_count() - before;
            return;
        }
        self.push(Segment::Memory(rows, bytes));
    }

    /// Adds the chunks of `file` at `positions`, each with its row count, at the end.
    pub fn push_file(&mut self, file: &Arc<StoredFile>, positions: &[(u64, usize)]) {
        let added: usize = positions.iter().map(|&(_, rows)| rows).sum();
        if added == 0 {
            return;
        }
        if let Some(Segment::File {
            file: last,
            chunks,
            rows,
        }) = self.segments.last_mut()
            && Arc::ptr_eq(last, file)
        {
            for &(position, count) in positions {
                chunks.push((position, *rows));
                *rows += count;
            }
            self.count += added;
            self.chunks += positions.len();
            return;
        }
        let mut chunks = Vec::with_capacity(positions.len());
        let mut rows = 0;
        for &(position, count) in positions {
            chunks.push((position, rows));
            rows += count;
        }
        self.push(Segment::File {
            file: file.clone(),
            chunks,
            rows,
        });
    }

    /// Appends the rows of `other`.
    pub fn combine(&mut self, other: ResultCollection) {
        assert_eq!(other.types, self.types, "combined results have different types");
        for segment in other.segments {
            match segment {
                Segment::Memory(rows, bytes) => self.push_memory(rows, bytes),
                Segment::File { file, chunks, rows } => {
                    let positions: Vec<(u64, usize)> = chunks
                        .iter()
                        .enumerate()
                        .map(|(i, &(position, first))| {
                            let next = chunks.get(i + 1).map_or(rows, |&(_, next)| next);
                            (position, next - first)
                        })
                        .collect();
                    self.push_file(&file, &positions);
                }
            }
        }
    }

    /// The segment that holds chunk `index`, and the chunk's index in it.
    fn chunk_segment(&self, index: usize) -> (usize, usize) {
        let segment = self.starts.partition_point(|&(_, first)| first <= index) - 1;
        (segment, index - self.starts[segment].1)
    }

    /// The chunk at `index` (`FetchChunk`): borrowed if it is in memory, read from its file if not.
    pub fn chunk(&self, index: usize) -> Result<Cow<'_, DataChunk>> {
        assert!(
            index < self.chunks,
            "chunk {index} out of range ({} chunks)",
            self.chunks
        );
        let (segment, local) = self.chunk_segment(index);
        match &self.segments[segment] {
            Segment::Memory(rows, _) => Ok(flat_chunk(rows.chunk(local))),
            Segment::File { .. } => Ok(Cow::Owned((*self.read_chunk(index)?).clone())),
        }
    }

    /// The rows of chunk `index`, without reading it.
    pub fn chunk_rows(&self, index: usize) -> usize {
        let (segment, local) = self.chunk_segment(index);
        match &self.segments[segment] {
            Segment::Memory(rows, _) => rows.chunk(local).len(),
            Segment::File { chunks, rows, .. } => {
                chunks.get(local + 1).map_or(*rows, |&(_, next)| next) - chunks[local].1
            }
        }
    }

    /// Chunk `index`, which is in a file, kept as the one read last.
    fn read_chunk(&self, index: usize) -> Result<Arc<DataChunk>> {
        let mut cache = self.cache.lock();
        if let Some((last, chunk)) = &cache.chunk
            && *last == index
        {
            return Ok(chunk.clone());
        }
        let (segment, local) = self.chunk_segment(index);
        let Segment::File { file, chunks, .. } = &self.segments[segment] else {
            unreachable!("read_chunk of a chunk in memory");
        };
        if cache.reader.as_ref().is_none_or(|(at, _)| *at != segment) {
            cache.reader = Some((segment, file.reader()?));
        }
        let (_, reader) = cache.reader.as_mut().expect("just opened");
        let chunk = Arc::new(file.read_at(reader, chunks[local].0)?);
        cache.chunk = Some((index, chunk.clone()));
        Ok(chunk)
    }

    /// The chunks in order (`Chunks()`), each read from its file when it is in one.
    pub fn chunks(&self) -> ResultChunks<'_> {
        ResultChunks {
            result: self,
            segment: 0,
            local: 0,
            reader: None,
        }
    }

    /// The value at `column` of row `row` (`GetValue`).
    pub fn get_value(&self, column: usize, row: usize) -> Result<Value> {
        assert!(row < self.count, "row {row} out of range ({} rows)", self.count);
        let segment = self.starts.partition_point(|&(first, _)| first <= row) - 1;
        let (first_row, first_chunk) = self.starts[segment];
        let row = row - first_row;
        match &self.segments[segment] {
            Segment::Memory(rows, _) => Ok(rows.get_value(column, row)),
            Segment::File { chunks, .. } => {
                let local = chunks.partition_point(|&(_, first)| first <= row) - 1;
                let chunk = self.read_chunk(first_chunk + local)?;
                Ok(chunk.get_value(column, row - chunks[local].1))
            }
        }
    }

    /// One row as values.
    pub fn row(&self, row: usize) -> Result<Vec<Value>> {
        (0..self.types.len()).map(|c| self.get_value(c, row)).collect()
    }

    /// Lets go of the rows in memory without freeing them, for a process that is about to exit: freeing millions
    /// of chunks one at a time takes seconds that the exit frees at once. The rows in temporary files are kept, so
    /// that the files are still removed when the result is dropped.
    pub fn forget_memory_rows(&mut self) {
        for segment in std::mem::take(&mut self.segments) {
            match segment {
                Segment::Memory(rows, _) => std::mem::forget(rows),
                file @ Segment::File { .. } => self.segments.push(file),
            }
        }
        // what is left no longer matches the counts: nothing is read from it again
        self.starts.clear();
        self.count = 0;
        self.chunks = 0;
    }

    /// The rows, all in memory: for a result that the caller keeps whole, which the 2 GiB cap of what does not
    /// spill applies to.
    pub fn into_memory(self) -> Result<ColumnDataCollection> {
        if !self.is_offloaded() {
            let mut rows = ColumnDataCollection::new(self.types);
            for segment in self.segments {
                if let Segment::Memory(segment, _) = segment {
                    rows.combine(segment);
                }
            }
            rows.flatten();
            return Ok(rows);
        }
        super::physical::check_buffered_rows(&self.types, self.count)?;
        let mut rows = ColumnDataCollection::new(self.types.clone());
        for chunk in self.chunks() {
            rows.append(&*chunk?);
        }
        Ok(rows)
    }
}

/// The chunks of a [`ResultCollection`] in order, with a reader of the file they are in.
pub struct ResultChunks<'a> {
    result: &'a ResultCollection,
    segment: usize,
    local: usize,
    reader: Option<StoredReader>,
}

impl<'a> Iterator for ResultChunks<'a> {
    type Item = Result<Cow<'a, DataChunk>>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let segment = self.result.segments.get(self.segment)?;
            if self.local >= segment.chunk_count() {
                self.segment += 1;
                self.local = 0;
                self.reader = None;
                continue;
            }
            let local = self.local;
            self.local += 1;
            return Some(match segment {
                Segment::Memory(rows, _) => Ok(flat_chunk(rows.chunk(local))),
                Segment::File { file, chunks, .. } => {
                    let reader = match &mut self.reader {
                        Some(reader) => reader,
                        None => match file.reader() {
                            Ok(reader) => self.reader.insert(reader),
                            Err(e) => return Some(Err(e)),
                        },
                    };
                    file.read_at(reader, chunks[local].0).map(Cow::Owned)
                }
            });
        }
    }
}

/// A piece of what a collector gathered for one morsel: rows in memory, or chunks of the gatherer's file.
#[derive(Debug)]
enum Piece {
    /// rows, and roughly what they take
    Memory(ColumnDataCollection, usize),
    /// the position of each chunk in the file and its rows
    File(Vec<(u64, usize)>),
}

/// What a result collector gathers on one thread: the rows of each morsel, in memory while `memory` lets them be
/// and in the gatherer's temporary file past that (`ColumnDataAppendState` of a buffer-managed collection).
#[derive(Debug, Default)]
pub struct Gatherer {
    batches: Vec<(usize, Vec<Piece>)>,
    file: Option<SpillFile>,
    /// by column, the dictionary the last chunk kept in memory selects from, if it was a dictionary vector: the
    /// chunks a scan reads from one dictionary share it, and keep it alive once
    dictionaries: Vec<Option<Vector>>,
}

impl Gatherer {
    /// Adds the rows of `chunk`, of morsel `batch`, in memory if `memory` has room for them, to the file otherwise.
    pub fn append(&mut self, batch: usize, chunk: &DataChunk, memory: &OperatorMemory) -> Result<()> {
        if chunk.is_empty() {
            return Ok(());
        }
        if self.batches.last().is_none_or(|(last, _)| *last != batch) {
            self.batches.push((batch, Vec::new()));
        }
        // flat vectors hold the strings of their own rows, which the result keeps alive rather than copies, as a
        // buffer-managed collection takes over the blocks a scan made, and so are dictionaries that are not much
        // larger than the rows that select from them, or that the chunk before selected from as well; a vector
        // that selects a few rows of a larger one is copied
        let kept = self.kept_bytes(chunk);
        let shared = kept.is_some();
        let bytes = kept.unwrap_or_else(|| estimated_bytes(chunk));
        let pieces = &mut self.batches.last_mut().expect("just pushed").1;
        if memory.try_grow(bytes) {
            if shared {
                self.dictionaries.resize(chunk.column_count(), None);
                for (last, column) in self.dictionaries.iter_mut().zip(chunk.columns()) {
                    *last = column.dictionary().map(|(_, child)| child.clone());
                }
            }
            if !matches!(pieces.last(), Some(Piece::Memory(..))) {
                pieces.push(Piece::Memory(ColumnDataCollection::new(chunk.types().to_vec()), 0));
            }
            let Some(Piece::Memory(rows, held)) = pieces.last_mut() else {
                unreachable!("just pushed");
            };
            if shared {
                rows.append_shared(chunk);
            } else {
                rows.append(chunk);
            }
            *held += bytes;
            return Ok(());
        }
        if self.file.is_none() {
            self.file = Some(current().spill_file(MemoryTag::ColumnData)?);
        }
        let file = self.file.as_mut().expect("just made");
        let position = file.position();
        file.write(chunk)?;
        if !matches!(pieces.last(), Some(Piece::File(_))) {
            pieces.push(Piece::File(Vec::new()));
        }
        let Some(Piece::File(positions)) = pieces.last_mut() else {
            unreachable!("just pushed");
        };
        positions.push((position, chunk.len()));
        Ok(())
    }

    /// What the rows of `chunk` keep alive when the result keeps its vectors as they are, or `None` if it copies
    /// them: their values, and the bytes of every string, short ones too, as a scan's buffer holds them all, where
    /// [`estimated_bytes`] counts only the strings a copy puts in a heap. A dictionary is counted with the first
    /// chunk that selects from it.
    fn kept_bytes(&self, chunk: &DataChunk) -> Option<usize> {
        let count = chunk.len();
        let mut bytes = count / 8;
        for (index, column) in chunk.columns().iter().enumerate() {
            bytes += match column.vector_type() {
                VectorType::Flat => column_bytes(column, count),
                VectorType::Dictionary => {
                    let (_, child) = column.dictionary().expect("a dictionary vector");
                    if child.vector_type() != VectorType::Flat
                        || matches!(
                            child.physical_type(),
                            PhysicalType::List | PhysicalType::Struct | PhysicalType::Array
                        )
                    {
                        return None;
                    }
                    let selection = count * std::mem::size_of::<u32>();
                    let last = self.dictionaries.get(index).and_then(Option::as_ref);
                    if last.is_some_and(|last| last.same_values(child)) {
                        selection
                    } else if child.capacity() <= 2 * count {
                        selection + column_bytes(child, child.capacity())
                    } else {
                        return None;
                    }
                }
                _ => return None,
            };
        }
        Some(bytes)
    }

    /// The rows of each morsel, as results.
    pub fn finish(self, types: &[LogicalType]) -> Result<Vec<(usize, ResultCollection)>> {
        let file = self.file.map(SpillFile::into_stored).transpose()?.map(Arc::new);
        Ok(self
            .batches
            .into_iter()
            .map(|(batch, pieces)| {
                let mut result = ResultCollection::new(types.to_vec());
                for piece in pieces {
                    match piece {
                        Piece::Memory(rows, bytes) => result.push_memory(rows, bytes),
                        Piece::File(positions) => {
                            let file = file.as_ref().expect("a piece in a file has the file");
                            result.push_file(file, &positions);
                        }
                    }
                }
                (batch, result)
            })
            .collect())
    }
}

/// What the first `count` rows of a flat vector keep alive when the result shares its buffers.
fn column_bytes(column: &Vector, count: usize) -> usize {
    match column.physical_type() {
        PhysicalType::Varchar => {
            let strings: usize = column.data::<StringT>().iter().take(count).map(StringT::len).sum();
            count * std::mem::size_of::<StringT>() + strings
        }
        PhysicalType::List | PhysicalType::Struct | PhysicalType::Array => count * 64,
        physical => count * physical.size().max(1),
    }
}

/// `chunk` with its dictionary vectors made flat, for a reader of the result's chunks, which read the values of a
/// flat vector: the strings of a flat copy point into the dictionary's buffer, which it keeps alive.
fn flat_chunk(chunk: &DataChunk) -> Cow<'_, DataChunk> {
    if chunk
        .columns()
        .iter()
        .all(|column| column.vector_type() != VectorType::Dictionary)
    {
        return Cow::Borrowed(chunk);
    }
    let mut flat = chunk.clone();
    let count = flat.len();
    for column in flat.columns_mut() {
        column.flatten(count);
    }
    Cow::Owned(flat)
}
