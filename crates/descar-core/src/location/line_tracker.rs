use crate::location::{source_location::SourceLocation, source_span::SourceSpan};
use std::sync::Arc;

/// log2 of the number of source bytes described by one index block.
const BLOCK_SHIFT: u32 = 6;
/// Source bytes per index block. It must match the width of the `u64` masks.
const BLOCK: usize = 1 << BLOCK_SHIFT;

/// Integer width of the stored offsets: `u32` below 4 GiB, `usize` otherwise.
trait Offset: Copy + Eq + std::fmt::Debug {
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
}

impl Offset for u32 {
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    fn pack(value: usize) -> Self {
        debug_assert!(Self::try_from(value).is_ok());
        value as Self
    }
    #[inline]
    fn get(self) -> usize {
        self as usize
    }
}

impl Offset for usize {
    #[inline]
    fn pack(value: usize) -> Self {
        value
    }
    #[inline]
    fn get(self) -> usize {
        self
    }
}

/// Prefix counts for one block of a non-ASCII source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CharBlock<I> {
    /// Bit `i` is set if byte `base + i` starts a Unicode scalar value.
    leads: u64,
    /// Bit `i` is set if byte `base + i` starts a 4-byte scalar (2 UTF-16 units).
    astral: u64,
    /// Number of line starts at byte offsets `<= base`.
    line_rank: I,
    /// Code points before `base`.
    chars: I,
    /// Supplementary code points before `base`.
    supplementary: I,
}

/// Per-block directory. ASCII sources need no character counts.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Blocks<I> {
    /// Entry `b` is the number of line starts at byte offsets `<= b * BLOCK`.
    Ascii(Arc<[I]>),
    Unicode(Arc<[CharBlock<I>]>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Index<I> {
    /// Byte offset of every logical line. The first element is always 0.
    line_starts: Arc<Vec<I>>,
    /// `source.len() / BLOCK + 1` entries, so the EOF offset has a block.
    blocks: Blocks<I>,
}

/// Packs 64 bytes into a mask: bit `i` is `predicate(chunk[i])`.
///
/// The two loops let LLVM vectorize the comparison without `unsafe`.
#[inline]
fn mask64(chunk: &[u8; BLOCK], predicate: impl Fn(u8) -> bool) -> u64 {
    const { assert!(BLOCK.is_multiple_of(8) && BLOCK <= 64) };

    let mut flags = [0_u8; BLOCK];
    for (flag, &byte) in flags.iter_mut().zip(chunk) {
        *flag = u8::from(predicate(byte));
    }
    let mut mask = 0_u64;
    for (i, &eight) in flags.as_chunks::<8>().0.iter().enumerate() {
        // Gathers the low bit of each of the 8 bytes into the top byte.
        let packed = u64::from_le_bytes(eight).wrapping_mul(0x0102_0408_1020_4080) >> 56;
        mask |= packed << (i * 8);
    }
    mask
}

/// Returns the byte offset of every logical line.
// `|` keeps the candidate test branch-free so that it vectorizes.
#[allow(clippy::needless_bitwise_bool)]
fn scan_line_starts<I: Offset>(bytes: &[u8]) -> Vec<I> {
    let mut starts = Vec::with_capacity(bytes.len() / 32 + 1);
    starts.push(I::pack(0));

    for (block, chunk) in bytes.chunks(BLOCK).enumerate() {
        let mut padded = [0_u8; BLOCK];
        padded[..chunk.len()].copy_from_slice(chunk);
        // LF, VT, FF, CR, and the lead bytes of U+0085, U+2028, U+2029.
        let mut candidates = mask64(&padded, |b| (b.wrapping_sub(b'\n') < 4) | (b == 0xC2) | (b == 0xE2));

        while candidates != 0 {
            let at = block * BLOCK + candidates.trailing_zeros() as usize;
            candidates &= candidates - 1;

            // The source is valid UTF-8, so 0xC2 and 0xE2 are always lead bytes.
            let width = match bytes[at] {
                b'\n' | 0x0B | 0x0C => 1,
                // CRLF is one break: the following LF records the line start.
                b'\r' if bytes.get(at + 1) != Some(&b'\n') => 1,
                0xC2 if bytes.get(at + 1) == Some(&0x85) => 2,
                0xE2 if matches!(bytes.get(at + 1..at + 3), Some([0x80, 0xA8 | 0xA9])) => 3,
                _ => continue,
            };
            starts.push(I::pack(at + width));
        }
    }

    starts.shrink_to_fit();
    starts
}

impl<I: Offset> Index<I> {
    fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let line_starts = scan_line_starts::<I>(bytes);
        let block_count = bytes.len() / BLOCK + 1;

        let mut rank = 0;
        let mut line_rank = |block: usize| {
            while line_starts.get(rank).is_some_and(|start| start.get() <= block * BLOCK) {
                rank += 1;
            }
            I::pack(rank)
        };

        let blocks = if source.is_ascii() {
            Blocks::Ascii((0..block_count).map(line_rank).collect())
        } else {
            let (mut chars, mut supplementary) = (0, 0);
            Blocks::Unicode(
                (0..block_count)
                    .map(|block| {
                        let rest = &bytes[block * BLOCK..];
                        let len = rest.len().min(BLOCK);
                        // Zero padding must not count as a character.
                        let mut padded = [0x80_u8; BLOCK];
                        padded[..len].copy_from_slice(&rest[..len]);
                        let leads = mask64(&padded, |b| (b & 0xC0) != 0x80);
                        let astral = mask64(&padded, |b| b >= 0xF0);
                        let entry = CharBlock {
                            leads,
                            astral,
                            line_rank: line_rank(block),
                            chars: I::pack(chars),
                            supplementary: I::pack(supplementary),
                        };
                        chars += leads.count_ones() as usize;
                        supplementary += astral.count_ones() as usize;
                        entry
                    })
                    .collect(),
            )
        };

        Self { line_starts: Arc::new(line_starts), blocks }
    }

    /// Returns the 0-based line that contains `offset`.
    ///
    /// `rank` and `next_rank` come from the block of `offset` and the block after it.
    /// At most `BLOCK` lines start between them, so the search has a constant bound.
    #[inline]
    fn line_index(&self, offset: usize, rank: usize, next_rank: Option<usize>) -> usize {
        let tail = &self.line_starts[rank..next_rank.unwrap_or(self.line_starts.len())];
        rank - 1 + tail.partition_point(|start| start.get() <= offset)
    }

    /// Resolves a validated offset in constant time.
    #[inline]
    fn locate(&self, offset: usize) -> SourceLocation {
        let block = offset >> BLOCK_SHIFT;

        match &self.blocks {
            Blocks::Ascii(ranks) => {
                let line = self.line_index(offset, ranks[block].get(), ranks.get(block + 1).map(|r| r.get()));
                let column = offset - self.line_starts[line].get() + 1;
                SourceLocation::new(line + 1, column, offset, offset, offset, offset)
            }
            Blocks::Unicode(blocks) => {
                let entry = &blocks[block];
                let next_rank = blocks.get(block + 1).map(|next| next.line_rank.get());
                let line = self.line_index(offset, entry.line_rank.get(), next_rank);

                let below = (1_u64 << (offset % BLOCK)) - 1;
                let code_points = entry.chars.get() + (entry.leads & below).count_ones() as usize;
                let utf16 = code_points + entry.supplementary.get() + (entry.astral & below).count_ones() as usize;

                let start = self.line_starts[line].get();
                let first = &blocks[start >> BLOCK_SHIFT];
                let start_code_points =
                    first.chars.get() + (first.leads & ((1_u64 << (start % BLOCK)) - 1)).count_ones() as usize;

                SourceLocation::new(line + 1, code_points - start_code_points + 1, offset, utf16, offset, code_points)
            }
        }
    }

    #[inline]
    fn line_bounds(&self, line_index: usize, source_len: usize) -> Option<(usize, usize)> {
        let start = self.line_starts.get(line_index)?.get();
        let end = self.line_starts.get(line_index + 1).map_or(source_len, |end| end.get());
        Some((start, end))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Repr {
    Narrow(Index<u32>),
    Wide(Index<usize>),
}

/// Tracks source positions through efficient offset-to-location conversion.
///
/// The tracker keeps the original UTF-8 source text, the start of every logical line,
/// and one directory entry for every 64 source bytes. `location_for` runs in constant
/// time. A clone shares all buffers and does not allocate.
#[derive(Clone, PartialEq, Eq)]
pub struct LineTracker {
    /// Original source code content, shared via Arc. The text is not copied.
    source: Arc<String>,

    /// Line and character index.
    index: Repr,

    /// Path to source file, shared via Arc.
    file_path: Arc<str>,
}

/// Prints the same text as the dense tables of the previous layout.
///
/// The tables exist only while the value is formatted.
// `index` is printed as the tables it replaces.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for LineTracker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let source = self.source();
        let line_starts: Vec<usize> = (0..).map_while(|line| self.line_bounds(line)).map(|(start, _)| start).collect();
        let char_starts: Vec<usize> = source.char_indices().map(|(at, _)| at).chain([source.len()]).collect();
        let utf16_offsets: Vec<usize> = std::iter::once(0)
            .chain(source.chars().scan(0, |units, ch| {
                *units += ch.len_utf16();
                Some(*units)
            }))
            .collect();
        let line_char_starts: Vec<usize> =
            line_starts.iter().map(|&start| self.location_for(start).code_point_offset()).collect();

        f.debug_struct("LineTracker")
            .field("source", &source)
            .field("line_starts", &line_starts)
            .field("char_starts", &char_starts)
            .field("utf16_offsets", &utf16_offsets)
            .field("line_char_starts", &line_char_starts)
            .field("file_path", &self.file_path)
            .finish()
    }
}

impl LineTracker {
    /// Returns the byte range of a 0-based line, terminator included.
    #[inline]
    fn line_bounds(&self, line_index: usize) -> Option<(usize, usize)> {
        match &self.index {
            Repr::Narrow(index) => index.line_bounds(line_index, self.source.len()),
            Repr::Wide(index) => index.line_bounds(line_index, self.source.len()),
        }
    }

    /// Creates a new line tracker for the given source code.
    ///
    /// Line terminators follow the same semantics as Dersco:
    /// - LF (`\n`)
    /// - CR (`\r`)
    /// - CRLF (`\r\n`) as one logical line break
    /// - VT (`U+000B`)
    /// - FF (`U+000C`)
    /// - Unicode NEXT LINE (`U+0085`)
    /// - Unicode LINE SEPARATOR (`U+2028`)
    /// - Unicode PARAGRAPH SEPARATOR (`U+2029`)
    ///
    /// # Arguments
    ///
    /// * `file_path` - The path of the source file. The tracker stores the path and uses it for spans.
    /// * `source` - The source text. The tracker takes ownership of the text.
    #[must_use]
    pub fn new(file_path: &str, mut source: String) -> Self {
        // `u32::MAX` itself is excluded: the line count can be `len + 1`.
        let index = if u32::try_from(source.len()).is_ok_and(|len| len < u32::MAX) {
            Repr::Narrow(Index::new(&source))
        } else {
            Repr::Wide(Index::new(&source))
        };
        source.shrink_to_fit();

        Self { source: Arc::new(source), index, file_path: Arc::from(file_path) }
    }

    /// Returns the complete source text of the tracker.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Converts a UTF-8 byte offset to its complete source location.
    ///
    /// The returned coordinates are:
    /// - `line`: 1-based logical line;
    /// - `column`: 1-based Unicode code-point column;
    /// - `offset`: UTF-8 byte offset;
    /// - `index`: UTF-16 code-unit offset;
    /// - `utf8_offset`: UTF-8 byte offset;
    /// - `code_point_offset`: absolute Unicode code-point offset.
    ///
    /// The offset can be equal to the length of the source text. This offset is the
    /// end-of-file position.
    ///
    /// # Arguments
    ///
    /// * `offset` - The UTF-8 byte offset in the source text.
    ///
    /// # Returns
    ///
    /// The [`SourceLocation`] of the offset.
    ///
    /// # Panics
    ///
    /// Panics if `offset` is outside the source or is not a UTF-8
    /// character boundary.
    ///
    /// # Examples
    ///
    /// ```
    /// use descar_core::location::line_tracker::LineTracker;
    /// let tracker = LineTracker::new("main.dr", String::from("ab\ncd"));
    /// let location = tracker.location_for(4);
    /// assert_eq!(location.line(), 2);
    /// assert_eq!(location.column(), 2);
    /// assert_eq!(location.offset(), 4);
    /// ```
    #[inline]
    #[must_use]
    pub fn location_for(&self, offset: usize) -> SourceLocation {
        assert!(
            offset <= self.source.len(),
            "Offset {offset} out of bounds for source of length {}",
            self.source.len()
        );

        assert!(self.source.is_char_boundary(offset), "Offset {offset} is not a UTF-8 character boundary");

        match &self.index {
            Repr::Narrow(index) => index.locate(offset),
            Repr::Wide(index) => index.locate(offset),
        }
    }

    /// Creates a source span from a byte offset range.
    ///
    /// The range follows the half-open `[start, end)` convention.
    ///
    /// # Arguments
    ///
    /// * `range` - The range of UTF-8 byte offsets in the source text.
    ///
    /// # Returns
    ///
    /// A [`SourceSpan`] with the file path of the tracker. The span starts at the location of
    /// `range.start` and ends at the location of `range.end`.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` or `range.end` is not a valid offset. See
    /// [`LineTracker::location_for`].
    #[inline]
    #[must_use]
    pub fn span_for(&self, range: std::ops::Range<usize>) -> SourceSpan {
        SourceSpan::new(self.file_path.clone(), self.location_for(range.start), self.location_for(range.end))
    }

    /// Gets a specific logical line from the source, 1-based.
    ///
    /// The returned text does not include the line terminator. A source text that ends
    /// with a line terminator has an empty last line.
    ///
    /// # Arguments
    ///
    /// * `line_number` - The line number, starting at 1.
    ///
    /// # Returns
    ///
    /// * `Some` with the text of the line.
    /// * `None` if `line_number` is 0 or is larger than the number of lines.
    ///
    /// # Examples
    ///
    /// ```
    /// use descar_core::location::line_tracker::LineTracker;
    /// let tracker = LineTracker::new("main.dr", String::from("first\r\nsecond\n"));
    /// assert_eq!(tracker.get_line(1), Some("first"));
    /// assert_eq!(tracker.get_line(2), Some("second"));
    /// assert_eq!(tracker.get_line(3), Some(""));
    /// assert_eq!(tracker.get_line(4), None);
    /// assert_eq!(tracker.get_line(0), None);
    /// ```
    #[must_use]
    pub fn get_line(&self, line_number: usize) -> Option<&str> {
        let line_index = line_number.checked_sub(1)?;
        let (start, end) = self.line_bounds(line_index)?;

        let line = &self.source[start..end];

        Some(
            line.strip_suffix("\r\n")
                .or_else(|| line.strip_suffix(['\n', '\r', '\u{000B}', '\u{000C}', '\u{0085}', '\u{2028}', '\u{2029}']))
                .unwrap_or(line),
        )
    }
}
