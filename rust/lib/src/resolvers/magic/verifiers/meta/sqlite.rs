// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! SQLite 3 database metaformat verifiers (`sqlite`, `geopackage`, `mbtiles`, `qgis`) and
//! bounded `sqlite_schema` B-tree subformat identification.

mod schemas;

use crate::resolvers::magic::*;
use crate::{ContentType as Label, Input};

pub(crate) const SQLITE3_MAGIC: &[u8; 16] = b"SQLite format 3\0"; // @0..16: SQLite 3 header magic
const AUTOCAD_FDO_PAGE_SIZE: u32 = 51200; // AutoCAD Map 3D FDO (.sdf) custom SQLite 3 page size (0xC800)
const APP_GPKG: u32 = tag_u32(b"GPKG");
const APP_GP10: u32 = tag_u32(b"GP10");
const APP_GP11: u32 = tag_u32(b"GP11");
static GEOPACKAGE_1_0: Subformat = Subformat::with_fdd("GeoPackage 1.0", "fdd000419");
static GEOPACKAGE_1_1: Subformat = Subformat::new("GeoPackage 1.1");
static GEOPACKAGE_1_2: Subformat = Subformat::new("GeoPackage 1.2+");

/// GeoPackage version named by an already-validated `application_id`.
fn geopackage_subformat(app_id: u32) -> &'static Subformat {
    match app_id {
        APP_GP10 => &GEOPACKAGE_1_0,
        APP_GP11 => &GEOPACKAGE_1_1,
        _ => &GEOPACKAGE_1_2,
    }
}

/// OGC GeoPackage: SQLite 3 database header (`"SQLite format 3\0"`) whose `application_id` at
/// offset 68 is `"GPKG"`, `"GP10"`, or `"GP11"`.
pub(crate) fn geopackage(prefix: &[u8]) -> Option<Label> {
    const APPLICATION_ID: usize = 68; // @68: u32 BE — SQLite application_id field
    const MIN_LEN: usize = 100; // complete 100-byte SQLite database header

    require!(
        prefix.len() >= MIN_LEN,
        starts(prefix, SQLITE3_MAGIC),
        matches!(be32(prefix, APPLICATION_ID)?, APP_GPKG | APP_GP10 | APP_GP11),
    );
    with_subformat(Label::Geopackage, geopackage_subformat(be32(prefix, APPLICATION_ID)?))
}

/// SQLite 3 database container: header `"SQLite format 3\0"` at `@0..16`, power-of-two page size
/// (or AutoCAD Map 3D FDO's `51200`) at `@16`, format write/read versions `1|2` at `@18..20`,
/// payload fractions `64, 32, 32` at `@21..24`, schema format `0..=4` at `@44`, and text encoding
/// `0..=3` at `@56`; dispatches on `application_id` at `@68` between `geopackage`, `qgis`,
/// `mbtiles`, and `sqlite`.
pub(crate) fn sqlite_family(prefix: &[u8], size: u64) -> Option<Label> {
    static QGIS_SQLITE: Subformat = Subformat::new("QGIS SQLite database");
    static MBTILES_HEADER: Subformat = Subformat::new("MBTiles (MPBX header)");
    const APP_ID: usize = 68;
    const QGIS: u32 = tag_u32(b"QGIS");
    const MPBX: u32 = tag_u32(b"MPBX");
    const MBTILES_TABLE_TILES: &[u8] = b"CREATE TABLE tiles";
    const MBTILES_VIEW_TILES: &[u8] = b"CREATE VIEW tiles";
    const MBTILES_TABLE_METADATA: &[u8] = b"CREATE TABLE metadata";
    const SQLITE_FRACTIONS: &[u8; 3] = &[64, 32, 32];

    require!(size >= 100, prefix.len() >= 100, starts(prefix, SQLITE3_MAGIC),);
    let app_id = be32(prefix, APP_ID)?;
    if matches!(app_id, APP_GPKG | APP_GP10) {
        return with_subformat(Label::Geopackage, geopackage_subformat(app_id));
    }
    if app_id == QGIS {
        return with_subformat(Label::Qgis, &QGIS_SQLITE);
    }
    if app_id == MPBX {
        return with_subformat(Label::Mbtiles, &MBTILES_HEADER);
    }
    if (contains(prefix, MBTILES_TABLE_TILES) || contains(prefix, MBTILES_VIEW_TILES))
        && contains(prefix, MBTILES_TABLE_METADATA)
    {
        return with_subformat(Label::Mbtiles, &schemas::SUB_MBTILES_SCHEMA);
    }
    let page_raw = be16(prefix, 16)?;
    let page_size: u32 = if page_raw == 1 { 65536 } else { page_raw as u32 };
    require!(
        (512..=65536).contains(&page_size),
        page_size.is_power_of_two() || page_size == AUTOCAD_FDO_PAGE_SIZE,
        matches!(u8_at(prefix, 18)?, 1 | 2),
        matches!(u8_at(prefix, 19)?, 1 | 2),
        eq_at(prefix, 21, SQLITE_FRACTIONS),
        be32(prefix, 44)? <= 4,
        be32(prefix, 56)? <= 3,
    );
    if app_id != 0
        && let Some(sub) = schemas::sqlite_app_subformat(app_id)
    {
        return with_subformat(Label::Sqlite, sub);
    }
    if be32(prefix, 60)? == schemas::MONOTONE_USER_VERSION {
        return with_subformat(Label::Sqlite, &schemas::SUB_MONOTONE_REPO);
    }
    Some(Label::Sqlite)
}

/// Disambiguates SQLite 3 database containers (`geopackage`, `qgis`, `mbtiles`, `sqlite`).
#[inline]
pub(crate) fn sqlite_or_geopackage(prefix: &[u8], size: u64) -> Option<Label> {
    probe(|| geopackage(prefix)).or_else(|| probe(|| sqlite_family(prefix, size)))
}

// ============================================================================
// Bounded `sqlite_schema` B-tree loader & FNV-1a64 schema subformat matcher
// ============================================================================

const DB_HEADER_LEN: usize = 100; // @0..100: SQLite 3 database header
const PAGE_SIZE_OFF: usize = 16; // @16: u16 BE — page size in bytes (`1` encodes `65536`)
const RESERVED_SPACE_OFF: usize = 20; // @20: u8 — reserved bytes at the end of every page
const TEXT_ENCODING_OFF: usize = 56; // @56: u32 BE — 1=UTF-8, 2=UTF-16LE, 3=UTF-16BE
const MIN_USABLE_PAGE_SIZE: usize = 480; // SQLite 3 minimum usable page size

const BTREE_INTERIOR_TABLE: u8 = 0x05; // Table B-tree interior page (12-byte header)
const BTREE_LEAF_TABLE: u8 = 0x0D; // Table B-tree leaf page (8-byte header)
const BTREE_LEAF_HDR_LEN: usize = 8;
const BTREE_INTERIOR_HDR_LEN: usize = 12;

const MAX_VISITED_PAGES: usize = 64;
const MAX_BTREE_DEPTH: u8 = 16;
const MAX_STACK: usize = 128;
const MAX_CELLS_PER_PAGE: usize = 256;
const MAX_SCHEMA_ROWS: usize = 512;
const MAX_TABLES: usize = 256;
const ARENA_SIZE: usize = 16_384;
const CELL_PREFIX_BUF_LEN: usize = 256;
const MAX_BOOKMARKS: usize = 3;
const MAX_SQL_LEN: usize = 4096;
const MAX_OVERFLOW_HOPS: usize = 9;

const FNV1A64_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
const FNV1A64_PRIME: u64 = 0x0000_0100_0000_01B3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TextEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
}

#[derive(Clone, Copy)]
struct CellRecordLoc {
    page_file_offset: u64,
    cell_off: usize,
    rec_start: usize,
    payload_size: usize,
    local_payload: usize,
}

impl CellRecordLoc {
    const EMPTY: Self =
        Self { page_file_offset: 0, cell_off: 0, rec_start: 0, payload_size: 0, local_payload: 0 };
}

#[derive(Clone, Copy)]
struct TableSqlBookmark {
    loc: CellRecordLoc,
    sql_offset_in_rec: usize,
    sql_len: usize,
}

impl TableSqlBookmark {
    const EMPTY: Self = Self { loc: CellRecordLoc::EMPTY, sql_offset_in_rec: 0, sql_len: 0 };
}

/// Rolling window size for [`PageReader`] (one standard SQLite page).
const PAGE_READER_WINDOW: usize = 4096;
/// Hard ceiling on 4 KiB window refills per file (`128 * 4 KiB = 512 KiB` max I/O).
const MAX_WINDOW_READS: usize = 128;

/// Rolling 4 KiB cached reader over [`Input`] for positioned B-tree page reads.
struct PageReader<'a, 'b, 'c> {
    input: &'a mut Input<'b>,
    win_start: u64,
    win_len: usize,
    window_reads: usize,
    buf: &'c mut [u8],
}

impl<'a, 'b, 'c> PageReader<'a, 'b, 'c> {
    fn new(input: &'a mut Input<'b>, buf: &'c mut [u8]) -> Self {
        debug_assert_eq!(buf.len(), PAGE_READER_WINDOW);
        Self { input, win_start: u64::MAX, win_len: 0, window_reads: 0, buf }
    }

    fn read_up_to(&mut self, mut offset: u64, mut dst: &mut [u8]) -> usize {
        let mut total_read = 0usize;
        while !dst.is_empty() {
            let win_end = self.win_start.saturating_add(self.win_len as u64);
            if offset < self.win_start || offset >= win_end {
                if self.window_reads >= MAX_WINDOW_READS {
                    break;
                }
                let aligned = offset & !((PAGE_READER_WINDOW - 1) as u64);
                let n = self.input.read_chunk_at(aligned, self.buf);
                self.window_reads += 1;
                self.win_start = aligned;
                self.win_len = n;
                if offset >= aligned.saturating_add(n as u64) {
                    break;
                }
            }
            let rel = (offset - self.win_start) as usize;
            let take = (self.win_len - rel).min(dst.len());
            dst[..take].copy_from_slice(&self.buf[rel..rel + take]);
            offset += take as u64;
            dst = &mut dst[take..];
            total_read += take;
            if !dst.is_empty() && self.win_len < PAGE_READER_WINDOW {
                break;
            }
        }
        total_read
    }

    fn read_exact(&mut self, offset: u64, dst: &mut [u8]) -> bool {
        self.read_up_to(offset, dst) == dst.len()
    }

    fn read_be32(&mut self, offset: u64) -> Option<u32> {
        let mut b = [0u8; 4];
        self.read_exact(offset, &mut b).then(|| u32::from_be_bytes(b))
    }
}

/// Consolidated heap-allocated index scratch for `sqlite_schema` B-tree walks.
struct WalkIndex {
    visited: [u32; MAX_VISITED_PAGES],
    stack: [(u32, u8); MAX_STACK],
    t_spans: [(u16, u16); MAX_TABLES],
    cell_offs: [u16; MAX_CELLS_PER_PAGE],
}

/// Lazily allocated scratch used only when walking interior `sqlite_schema` B-tree pages.
struct InteriorScratch {
    order: [(u16, u16); MAX_CELLS_PER_PAGE],
    children: [u32; MAX_CELLS_PER_PAGE],
}

pub(super) const fn fnv1a64_step(mut h: u64, bytes: &[u8]) -> u64 {
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(FNV1A64_PRIME);
        i += 1;
    }
    h
}

pub(super) const fn fnv1a64(bytes: &[u8]) -> u64 {
    fnv1a64_step(FNV1A64_OFFSET_BASIS, bytes)
}

/// Decodes an SQLite 3 big-endian varint (1 to 9 bytes) at `off` in `buf`.
fn parse_varint(buf: &[u8], off: usize) -> Option<(u64, usize)> {
    let mut val = 0u64;
    for i in 0..9 {
        let b = *buf.get(off + i)?;
        if i == 8 {
            val = (val << 8) | u64::from(b);
            return Some((val, off + 9));
        }
        val = (val << 7) | u64::from(b & 0x7F);
        if b < 0x80 {
            return Some((val, off + i + 1));
        }
    }
    None
}

/// Byte length of an SQLite 3 record column for the given serial type code.
fn serial_type_len(st: u64) -> Option<usize> {
    match st {
        0 | 8 | 9 | 10 | 11 => Some(0),
        1 => Some(1),
        2 => Some(2),
        3 => Some(3),
        4 => Some(4),
        5 => Some(6),
        6 | 7 => Some(8),
        n if n >= 12 => usize::try_from((n - 12) / 2).ok(),
        _ => None,
    }
}

/// Computes local inline payload size `P_local` for a table B-tree leaf cell (SQLite 3 §1.6).
fn table_leaf_local_payload(payload_size: u64, usable_size: usize) -> usize {
    let max_local = usable_size - 35;
    if payload_size <= max_local as u64 {
        return payload_size as usize;
    }
    let min_local = ((usable_size - 12) * 32 / 255).saturating_sub(23);
    let denom = (usable_size - 4) as u64;
    let k = min_local as u64 + ((payload_size - min_local as u64) % denom);
    if k <= max_local as u64 { k as usize } else { min_local }
}

/// Reads `slice_len` bytes starting at `slice_off_in_rec` within a table B-tree leaf cell's
/// record payload, chasing up to [`MAX_OVERFLOW_HOPS`] overflow pages when needed.
fn read_record_slice(
    reader: &mut PageReader<'_, '_, '_>, page_size: usize, usable_size: usize, loc: CellRecordLoc,
    slice_off_in_rec: usize, slice_len: usize, out: &mut [u8],
) -> Option<usize> {
    if slice_len == 0 || slice_len > out.len() {
        return None;
    }
    let avail_on_page = usable_size.saturating_sub(loc.cell_off.saturating_add(loc.rec_start));
    let local_rec_len = loc.local_payload.min(avail_on_page);
    let mut written = 0usize;

    if slice_off_in_rec < local_rec_len {
        let take = (local_rec_len - slice_off_in_rec).min(slice_len);
        let file_off =
            loc.page_file_offset + (loc.cell_off + loc.rec_start + slice_off_in_rec) as u64;
        if !reader.read_exact(file_off, &mut out[..take]) {
            return None;
        }
        written += take;
    }

    if written < slice_len && loc.payload_size > loc.local_payload {
        let ptr_off_in_page =
            loc.cell_off.saturating_add(loc.rec_start).saturating_add(loc.local_payload);
        if ptr_off_in_page + 4 > usable_size {
            return None;
        }
        let mut ovf_pg = reader.read_be32(loc.page_file_offset + ptr_off_in_page as u64)?;
        let mut skip = slice_off_in_rec.saturating_sub(local_rec_len);
        let chunk_cap = usable_size.saturating_sub(4);
        if chunk_cap == 0 {
            return None;
        }
        let mut seen = [0u32; MAX_OVERFLOW_HOPS];
        let mut hops = 0usize;
        while ovf_pg > 1 && written < slice_len && hops < MAX_OVERFLOW_HOPS {
            if seen[..hops].contains(&ovf_pg) {
                return None;
            }
            seen[hops] = ovf_pg;
            hops += 1;

            let ovf_off = u64::from(ovf_pg - 1).checked_mul(page_size as u64)?;
            let next_pg = reader.read_be32(ovf_off)?;
            if skip >= chunk_cap {
                skip -= chunk_cap;
            } else {
                let take = (chunk_cap - skip).min(slice_len - written);
                if !reader.read_exact(ovf_off + 4 + skip as u64, &mut out[written..written + take])
                {
                    return None;
                }
                written += take;
                skip = 0;
            }
            ovf_pg = next_pg;
        }
    }

    (written == slice_len).then_some(written)
}

/// Returns `true` when `raw` decodes as ASCII `"table"` (ignoring trailing NUL padding).
fn is_table_type(raw: &[u8], enc: TextEncoding) -> bool {
    match enc {
        TextEncoding::Utf8 => {
            let mut end = raw.len();
            while end > 0 && raw[end - 1] == 0 {
                end -= 1;
            }
            raw[..end].eq_ignore_ascii_case(b"table")
        }
        TextEncoding::Utf16Le => {
            let mut end = raw.len() & !1;
            while end >= 2 && raw[end - 2] == 0 && raw[end - 1] == 0 {
                end -= 2;
            }
            end == 10
                && raw[1] == 0
                && raw[3] == 0
                && raw[5] == 0
                && raw[7] == 0
                && raw[9] == 0
                && [raw[0], raw[2], raw[4], raw[6], raw[8]].eq_ignore_ascii_case(b"table")
        }
        TextEncoding::Utf16Be => {
            let mut end = raw.len() & !1;
            while end >= 2 && raw[end - 2] == 0 && raw[end - 1] == 0 {
                end -= 2;
            }
            end == 10
                && raw[0] == 0
                && raw[2] == 0
                && raw[4] == 0
                && raw[6] == 0
                && raw[8] == 0
                && [raw[1], raw[3], raw[5], raw[7], raw[9]].eq_ignore_ascii_case(b"table")
        }
    }
}

/// Decodes raw SQLite text bytes into UTF-8 inside `out` (trims trailing NUL units).
/// Returns the written byte length, or `None` if `out` has insufficient capacity.
fn decode_text(raw: &[u8], enc: TextEncoding, out: &mut [u8]) -> Option<usize> {
    match enc {
        TextEncoding::Utf8 => {
            let mut end = raw.len();
            while end > 0 && raw[end - 1] == 0 {
                end -= 1;
            }
            if end > out.len() {
                return None;
            }
            out[..end].copy_from_slice(&raw[..end]);
            Some(end)
        }
        TextEncoding::Utf16Le | TextEncoding::Utf16Be => {
            let mut end = raw.len() & !1;
            while end >= 2 && raw[end - 2] == 0 && raw[end - 1] == 0 {
                end -= 2;
            }
            let units = raw[..end].as_chunks::<2>().0.iter().map(|&c| match enc {
                TextEncoding::Utf16Le => u16::from_le_bytes(c),
                TextEncoding::Utf16Be => u16::from_be_bytes(c),
                TextEncoding::Utf8 => unreachable!(),
            });
            let mut pos = 0usize;
            let mut enc_buf = [0u8; 4];
            for ch in char::decode_utf16(units) {
                let c = ch.unwrap_or('\u{FFFD}');
                let s = c.encode_utf8(&mut enc_buf).as_bytes();
                if pos + s.len() > out.len() {
                    return None;
                }
                out[pos..pos + s.len()].copy_from_slice(s);
                pos += s.len();
            }
            Some(pos)
        }
    }
}

/// Appends a normalized lowercase SQLite identifier to `arena`, escaping delimiter characters
/// (`\n`, `\r`, `|`, `\`) so single identifiers cannot forge multi-entry hashes.
fn push_normalized_ident(raw_utf8: &[u8], arena: &mut [u8], pos: &mut usize) -> Option<(u16, u16)> {
    let mut start_trim = 0usize;
    let mut end_trim = raw_utf8.len();
    while start_trim < end_trim && raw_utf8[start_trim].is_ascii_whitespace() {
        start_trim += 1;
    }
    while end_trim > start_trim && raw_utf8[end_trim - 1].is_ascii_whitespace() {
        end_trim -= 1;
    }
    let slice = &raw_utf8[start_trim..end_trim];
    if slice.is_empty() {
        return Some((*pos as u16, *pos as u16));
    }
    let start = *pos;
    for &b in slice {
        let lower = b.to_ascii_lowercase();
        match lower {
            b'\n' => {
                if *pos + 2 > arena.len() {
                    *pos = start;
                    return None;
                }
                arena[*pos] = b'\\';
                arena[*pos + 1] = b'n';
                *pos += 2;
            }
            b'\r' => {
                if *pos + 2 > arena.len() {
                    *pos = start;
                    return None;
                }
                arena[*pos] = b'\\';
                arena[*pos + 1] = b'r';
                *pos += 2;
            }
            b'|' | b'\\' => {
                if *pos + 2 > arena.len() {
                    *pos = start;
                    return None;
                }
                arena[*pos] = b'\\';
                arena[*pos + 1] = lower;
                *pos += 2;
            }
            0 => {}
            _ => {
                if *pos + 1 > arena.len() {
                    *pos = start;
                    return None;
                }
                arena[*pos] = lower;
                *pos += 1;
            }
        }
    }
    Some((start as u16, *pos as u16))
}

/// SQLite internal and Android locale bookkeeping tables excluded from schema fingerprinting.
fn is_bookkeeping_table(name_lower: &[u8]) -> bool {
    name_lower.starts_with(b"sqlite_") || name_lower == b"android_metadata"
}

/// Identifies a SQLite 3 database's application subformat by walking its `sqlite_schema` B-tree
/// (rooted at page 1) with strict page/row/byte caps and matching normalized table-set and
/// column-list FNV-1a64 hashes. Kept out-of-line with heap-backed working buffers so its buffers
/// stay off the hot path and off small caller stacks.
#[inline(never)]
pub(crate) fn sqlite_schema_subformat(file: &mut Input<'_>) -> Option<&'static Subformat> {
    let mut hdr = [0u8; DB_HEADER_LEN];
    require!(file.read_chunk_at(0, &mut hdr) == DB_HEADER_LEN, starts(&hdr, SQLITE3_MAGIC));

    let page_raw = be16(&hdr, PAGE_SIZE_OFF)?;
    let page_size: usize = if page_raw == 1 { 65536 } else { page_raw as usize };
    require!(
        (512..=65536).contains(&page_size),
        page_size.is_power_of_two() || page_size == AUTOCAD_FDO_PAGE_SIZE as usize
    );

    let reserved = hdr[RESERVED_SPACE_OFF] as usize;
    let usable_size = page_size.checked_sub(reserved)?;
    require!(usable_size >= MIN_USABLE_PAGE_SIZE);

    let enc = match be32(&hdr, TEXT_ENCODING_OFF)? {
        0 | 1 => TextEncoding::Utf8,
        2 => TextEncoding::Utf16Le,
        3 => TextEncoding::Utf16Be,
        _ => return None,
    };

    // Inspect page 1's B-tree header before allocating walk buffers so empty, truncated, or
    // malformed roots exit with zero heap allocations.
    let mut p1_hdr = [0u8; BTREE_LEAF_HDR_LEN];
    require!(file.read_chunk_at(DB_HEADER_LEN as u64, &mut p1_hdr) == BTREE_LEAF_HDR_LEN);
    match p1_hdr[0] {
        BTREE_LEAF_TABLE => {
            if u16::from_be_bytes([p1_hdr[3], p1_hdr[4]]) == 0 {
                return None;
            }
        }
        BTREE_INTERIOR_TABLE => {}
        _ => return None,
    }

    let mut byte_scratch = vec![0u8; PAGE_READER_WINDOW + MAX_CELLS_PER_PAGE * 2 + ARENA_SIZE];
    let (window_buf, rest) = byte_scratch.split_at_mut(PAGE_READER_WINDOW);
    let (ptr_buf, arena) = rest.split_at_mut(MAX_CELLS_PER_PAGE * 2);
    let mut reader = PageReader::new(file, window_buf);

    let mut idx = Box::new(WalkIndex {
        visited: [0u32; MAX_VISITED_PAGES],
        stack: [(0u32, 0u8); MAX_STACK],
        t_spans: [(0u16, 0u16); MAX_TABLES],
        cell_offs: [0u16; MAX_CELLS_PER_PAGE],
    });
    let mut visited_count = 0usize;
    idx.stack[0] = (1, 0);
    let mut stack_len = 1usize;

    let mut arena_pos = 0usize;
    let mut t_count = 0usize;
    let mut bookmarks = [TableSqlBookmark::EMPTY; MAX_BOOKMARKS];
    let mut b_count = 0usize;

    let mut rows_inspected = 0usize;
    let mut schema_complete = true;
    let mut interior: Option<Box<InteriorScratch>> = None;
    let mut cell_buf = [0u8; CELL_PREFIX_BUF_LEN];
    let mut name_utf8 = [0u8; CELL_PREFIX_BUF_LEN];

    'walk: while stack_len > 0 {
        stack_len -= 1;
        let (pgno, depth) = idx.stack[stack_len];
        if pgno == 0 || idx.visited[..visited_count].contains(&pgno) {
            schema_complete = false;
            continue;
        }
        if depth >= MAX_BTREE_DEPTH {
            schema_complete = false;
            continue;
        }
        if visited_count >= MAX_VISITED_PAGES {
            schema_complete = false;
            break;
        }
        idx.visited[visited_count] = pgno;
        visited_count += 1;

        let Some(page_file_offset) = u64::from(pgno - 1).checked_mul(page_size as u64) else {
            schema_complete = false;
            continue;
        };
        let hdr_rel = if pgno == 1 { DB_HEADER_LEN } else { 0 };
        let hdr_off = page_file_offset + hdr_rel as u64;

        let mut ph = [0u8; BTREE_LEAF_HDR_LEN];
        if !reader.read_exact(hdr_off, &mut ph) {
            schema_complete = false;
            continue;
        }
        let page_type = ph[0];
        let cell_count = u16::from_be_bytes([ph[3], ph[4]]) as usize;

        match page_type {
            BTREE_INTERIOR_TABLE => {
                let max_cells = MAX_CELLS_PER_PAGE
                    .min(usable_size.saturating_sub(hdr_rel + BTREE_INTERIOR_HDR_LEN) / 2);
                if cell_count > max_cells {
                    schema_complete = false;
                }
                let bounded_cells = cell_count.min(max_cells);
                let Some(right_child) = reader.read_be32(hdr_off + BTREE_LEAF_HDR_LEN as u64)
                else {
                    schema_complete = false;
                    continue;
                };
                if right_child != 0 {
                    if stack_len < MAX_STACK {
                        idx.stack[stack_len] = (right_child, depth + 1);
                        stack_len += 1;
                    } else {
                        schema_complete = false;
                    }
                } else {
                    schema_complete = false;
                }
                let ptr_array_off = hdr_off + BTREE_INTERIOR_HDR_LEN as u64;
                let ptr_bytes_want = bounded_cells * 2;
                let ptr_bytes_got =
                    reader.read_up_to(ptr_array_off, &mut ptr_buf[..ptr_bytes_want]);
                if ptr_bytes_got < ptr_bytes_want {
                    schema_complete = false;
                }
                let ptr_count = ptr_bytes_got / 2;
                if ptr_count == 0 {
                    continue;
                }
                let scratch = interior.get_or_insert_with(|| {
                    Box::new(InteriorScratch {
                        order: [(0u16, 0u16); MAX_CELLS_PER_PAGE],
                        children: [0u32; MAX_CELLS_PER_PAGE],
                    })
                });
                let mut valid_cells = 0usize;
                for i in 0..ptr_count {
                    let cell_off =
                        u16::from_be_bytes([ptr_buf[i * 2], ptr_buf[i * 2 + 1]]) as usize;
                    if cell_off < hdr_rel + BTREE_INTERIOR_HDR_LEN || cell_off + 4 > usable_size {
                        schema_complete = false;
                        continue;
                    }
                    scratch.order[valid_cells] = (cell_off as u16, i as u16);
                    valid_cells += 1;
                }
                // Read interior cells in ascending file-offset order so PageReader's 4 KiB
                // window touches each 4 KiB slice of a large (8–64 KiB) page at most once, then
                // push children in reverse pointer order to preserve left-to-right B-tree DFS.
                scratch.order[..valid_cells].sort_unstable_by_key(|&(off, _)| off);
                scratch.children[..ptr_count].fill(0);
                for &(cell_off, pos) in &scratch.order[..valid_cells] {
                    let Some(child_pg) = reader.read_be32(page_file_offset + u64::from(cell_off))
                    else {
                        schema_complete = false;
                        continue;
                    };
                    if child_pg == 0 {
                        schema_complete = false;
                    } else {
                        scratch.children[pos as usize] = child_pg;
                    }
                }
                for i in (0..ptr_count).rev() {
                    let child_pg = scratch.children[i];
                    if child_pg != 0 {
                        if stack_len < MAX_STACK {
                            idx.stack[stack_len] = (child_pg, depth + 1);
                            stack_len += 1;
                        } else {
                            schema_complete = false;
                        }
                    }
                }
            }
            BTREE_LEAF_TABLE => {
                let max_cells = MAX_CELLS_PER_PAGE
                    .min(usable_size.saturating_sub(hdr_rel + BTREE_LEAF_HDR_LEN) / 2);
                if cell_count > max_cells {
                    schema_complete = false;
                }
                let bounded_cells = cell_count.min(max_cells);
                let ptr_array_off = hdr_off + BTREE_LEAF_HDR_LEN as u64;
                let ptr_bytes_want = bounded_cells * 2;
                let ptr_bytes_got =
                    reader.read_up_to(ptr_array_off, &mut ptr_buf[..ptr_bytes_want]);
                if ptr_bytes_got < ptr_bytes_want {
                    schema_complete = false;
                }
                let ptr_count = ptr_bytes_got / 2;
                let mut valid_cells = 0usize;
                for i in 0..ptr_count {
                    let ptr = u16::from_be_bytes([ptr_buf[i * 2], ptr_buf[i * 2 + 1]]);
                    let cell_off = ptr as usize;
                    if cell_off < hdr_rel + BTREE_LEAF_HDR_LEN || cell_off >= usable_size {
                        schema_complete = false;
                        continue;
                    }
                    idx.cell_offs[valid_cells] = ptr;
                    valid_cells += 1;
                }
                // Visit cells in ascending file-offset order so PageReader's 4 KiB rolling
                // window touches each 4 KiB slice of a large (8–64 KiB) page at most once.
                idx.cell_offs[..valid_cells].sort_unstable();

                for &cell_ptr in &idx.cell_offs[..valid_cells] {
                    if rows_inspected >= MAX_SCHEMA_ROWS || t_count >= MAX_TABLES {
                        schema_complete = false;
                        break 'walk;
                    }
                    let cell_off = cell_ptr as usize;
                    rows_inspected += 1;

                    let max_read = (usable_size - cell_off).min(CELL_PREFIX_BUF_LEN);
                    let got = reader
                        .read_up_to(page_file_offset + cell_off as u64, &mut cell_buf[..max_read]);
                    if got < 8 {
                        schema_complete = false;
                        continue;
                    }
                    let cell = &cell_buf[..got];
                    let Some((payload_size, pos1)) = parse_varint(cell, 0) else {
                        schema_complete = false;
                        continue;
                    };
                    let Some((_rowid, rec_start)) = parse_varint(cell, pos1) else {
                        schema_complete = false;
                        continue;
                    };
                    let local_payload = table_leaf_local_payload(payload_size, usable_size);
                    let rec_end = rec_start.saturating_add(local_payload).min(cell.len());
                    let Some((hdr_size_u64, mut hpos)) = parse_varint(cell, rec_start) else {
                        schema_complete = false;
                        continue;
                    };
                    let Ok(hdr_size) = usize::try_from(hdr_size_u64) else {
                        schema_complete = false;
                        continue;
                    };
                    if hdr_size < 2 || rec_start.saturating_add(hdr_size) > rec_end {
                        schema_complete = false;
                        continue;
                    }
                    let hdr_end = rec_start + hdr_size;
                    let hdr_slice = &cell[..hdr_end];
                    let mut col_lens = [0usize; 5];
                    let mut col_count = 0usize;
                    while hpos < hdr_end && col_count < 5 {
                        let Some((st, next)) = parse_varint(hdr_slice, hpos) else {
                            schema_complete = false;
                            col_count = 0;
                            break;
                        };
                        let Some(clen) = serial_type_len(st) else {
                            schema_complete = false;
                            col_count = 0;
                            break;
                        };
                        col_lens[col_count] = clen;
                        col_count += 1;
                        hpos = next;
                    }
                    if col_count < 2 {
                        schema_complete = false;
                        continue;
                    }
                    let type_start = hdr_end;
                    let type_end = type_start.saturating_add(col_lens[0]);
                    if type_end > rec_end {
                        schema_complete = false;
                        continue;
                    }
                    if !is_table_type(&cell[type_start..type_end], enc) {
                        continue;
                    }
                    let name_start = type_end;
                    let name_end = name_start.saturating_add(col_lens[1]);
                    let nlen = if name_end <= rec_end {
                        let Some(nlen) =
                            decode_text(&cell[name_start..name_end], enc, &mut name_utf8)
                        else {
                            schema_complete = false;
                            continue;
                        };
                        nlen
                    } else {
                        // On small pages (e.g. 512 B, where `min_local` is 35–39 bytes), a valid
                        // table name can spill into the first overflow page. Reuse `cell_buf` to
                        // assemble the full `name` slice across local + overflow bytes.
                        let name_off_in_rec = hdr_size.checked_add(col_lens[0]);
                        let Some((name_off_in_rec, psize)) = name_off_in_rec
                            .zip(usize::try_from(payload_size).ok())
                            .filter(|&(off, ps)| {
                                col_lens[1] <= CELL_PREFIX_BUF_LEN
                                    && off.checked_add(col_lens[1]).is_some_and(|end| end <= ps)
                            })
                        else {
                            schema_complete = false;
                            continue;
                        };
                        let loc = CellRecordLoc {
                            page_file_offset,
                            cell_off,
                            rec_start,
                            payload_size: psize,
                            local_payload,
                        };
                        let Some(raw_nlen) = read_record_slice(
                            &mut reader,
                            page_size,
                            usable_size,
                            loc,
                            name_off_in_rec,
                            col_lens[1],
                            &mut cell_buf,
                        ) else {
                            schema_complete = false;
                            continue;
                        };
                        let Some(nlen) = decode_text(&cell_buf[..raw_nlen], enc, &mut name_utf8)
                        else {
                            schema_complete = false;
                            continue;
                        };
                        nlen
                    };
                    let saved_pos = arena_pos;
                    let Some((s, e)) =
                        push_normalized_ident(&name_utf8[..nlen], arena, &mut arena_pos)
                    else {
                        schema_complete = false;
                        break 'walk;
                    };
                    let norm_name = &arena[s as usize..e as usize];
                    if norm_name.is_empty() || is_bookkeeping_table(norm_name) {
                        arena_pos = saved_pos;
                        continue;
                    }
                    let already_seen = idx.t_spans[..t_count]
                        .iter()
                        .any(|&(ps, pe)| &arena[ps as usize..pe as usize] == norm_name);
                    if already_seen {
                        arena_pos = saved_pos;
                        continue;
                    }
                    idx.t_spans[t_count] = (s, e);
                    t_count += 1;

                    if b_count < MAX_BOOKMARKS && col_count == 5 && col_lens[4] > 0 {
                        let sql_off_in_rec = hdr_size
                            .checked_add(col_lens[0])
                            .and_then(|v| v.checked_add(col_lens[1]))
                            .and_then(|v| v.checked_add(col_lens[2]))
                            .and_then(|v| v.checked_add(col_lens[3]));
                        if let (Some(sql_off_in_rec), Ok(psize)) =
                            (sql_off_in_rec, usize::try_from(payload_size))
                            && sql_off_in_rec
                                .checked_add(col_lens[4])
                                .is_some_and(|end| end <= psize)
                        {
                            bookmarks[b_count] = TableSqlBookmark {
                                loc: CellRecordLoc {
                                    page_file_offset,
                                    cell_off,
                                    rec_start,
                                    payload_size: psize,
                                    local_payload,
                                },
                                sql_offset_in_rec: sql_off_in_rec,
                                sql_len: col_lens[4],
                            };
                            b_count += 1;
                        } else {
                            schema_complete = false;
                        }
                    }
                }
            }
            _ => {
                schema_complete = false;
            }
        }
    }

    if t_count == 0 {
        return None;
    }

    let spans = &mut idx.t_spans[..t_count];
    spans.sort_unstable_by(|&(as_, ae), &(bs, be)| {
        arena[as_ as usize..ae as usize].cmp(&arena[bs as usize..be as usize])
    });

    let mut s1_hash = FNV1A64_OFFSET_BASIS;
    for (i, &(s, e)) in spans.iter().enumerate() {
        if i > 0 {
            s1_hash = fnv1a64_step(s1_hash, b"\n");
        }
        s1_hash = fnv1a64_step(s1_hash, &arena[s as usize..e as usize]);
    }

    if schema_complete {
        if t_count <= MAX_BOOKMARKS
            && b_count == t_count
            && schemas::is_tier3_candidate(s1_hash)
            && let Some(sub) = resolve_tier3(
                &mut reader,
                page_size,
                usable_size,
                enc,
                s1_hash,
                &bookmarks[..b_count],
            )
        {
            return Some(sub);
        }
        if let Some(sub) = schemas::match_exact_s1_hash(s1_hash, enc) {
            return Some(sub);
        }
    }

    schemas::match_anchor_tables(arena, spans, enc)
}

// ============================================================================
// Tier 3: Disambiguated DDL & ordered column-tuple (`S4`) extraction
// ============================================================================

/// Strips SQL `--` line comments and `/* ... */` block comments outside quoted literals.
fn strip_sql_comments(src: &[u8], out: &mut [u8]) -> usize {
    let mut i = 0usize;
    let mut w = 0usize;
    let mut quote: u8 = 0;
    while i < src.len() && w < out.len() {
        let b = src[i];
        if quote != 0 {
            out[w] = b;
            w += 1;
            i += 1;
            if quote == b']' {
                if b == b']' {
                    quote = 0;
                }
            } else if b == quote {
                if i < src.len() && src[i] == quote && w < out.len() {
                    out[w] = src[i];
                    w += 1;
                    i += 1;
                } else {
                    quote = 0;
                }
            }
            continue;
        }
        if b == b'-' && i + 1 < src.len() && src[i + 1] == b'-' {
            i += 2;
            while i < src.len() && src[i] != b'\n' {
                i += 1;
            }
            if w < out.len() {
                out[w] = b' ';
                w += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < src.len() && src[i + 1] == b'*' {
            i += 2;
            while i + 1 < src.len() && !(src[i] == b'*' && src[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(src.len());
            if w < out.len() {
                out[w] = b' ';
                w += 1;
            }
            continue;
        }
        match b {
            b'\'' | b'"' | b'`' => quote = b,
            b'[' => quote = b']',
            _ => {}
        }
        out[w] = b;
        w += 1;
        i += 1;
    }
    w
}

/// Returns `true` when the comment-stripped SQL prefix before the first top-level `(` is a
/// standard `CREATE [TEMP|TEMPORARY] TABLE [IF NOT EXISTS] [schema.]name` header (rejecting
/// `CREATE VIRTUAL TABLE ... USING ...(...)` and `CREATE TABLE ... AS SELECT fn(...)`).
fn is_create_table_header(prefix: &[u8]) -> bool {
    let mut i = 0usize;
    let mut word_idx = 0usize;
    let mut saw_table = false;
    let mut saw_temp = false;
    while i < prefix.len() {
        let b = prefix[i];
        match b {
            q @ (b'\'' | b'"' | b'`') => {
                i += 1;
                while i < prefix.len() {
                    if prefix[i] == q {
                        if i + 1 < prefix.len() && prefix[i + 1] == q {
                            i += 2;
                            continue;
                        }
                        i += 1;
                        break;
                    }
                    i += 1;
                }
            }
            b'[' => {
                i += 1;
                while i < prefix.len() && prefix[i] != b']' {
                    i += 1;
                }
                if i < prefix.len() {
                    i += 1;
                }
            }
            b if b.is_ascii_alphanumeric() || b == b'_' => {
                let start = i;
                while i < prefix.len() && (prefix[i].is_ascii_alphanumeric() || prefix[i] == b'_') {
                    i += 1;
                }
                let word = &prefix[start..i];
                if word_idx == 0 {
                    if !word.eq_ignore_ascii_case(b"create") {
                        return false;
                    }
                } else if !saw_table {
                    if word.eq_ignore_ascii_case(b"table") {
                        saw_table = true;
                    } else if !saw_temp
                        && (word.eq_ignore_ascii_case(b"temp")
                            || word.eq_ignore_ascii_case(b"temporary"))
                    {
                        saw_temp = true;
                    } else {
                        return false;
                    }
                } else if word.eq_ignore_ascii_case(b"as") || word.eq_ignore_ascii_case(b"using") {
                    return false;
                }
                word_idx += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    saw_table
}

/// Extracts the leading SQL identifier from a single column-definition item, lowercased into
/// `out`, and reports whether it was delimited by quotes (`"`, `` ` ``, `'`, or `[...]`).
fn extract_leading_column_ident(item: &[u8], out: &mut [u8]) -> (usize, bool) {
    let mut i = 0usize;
    while i < item.len() && item[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= item.len() {
        return (0, false);
    }
    let mut w = 0usize;
    match item[i] {
        q @ (b'"' | b'`' | b'\'') => {
            i += 1;
            while i < item.len() && w < out.len() {
                if item[i] == q {
                    if i + 1 < item.len() && item[i + 1] == q {
                        out[w] = q;
                        w += 1;
                        i += 2;
                        continue;
                    }
                    break;
                }
                out[w] = item[i].to_ascii_lowercase();
                w += 1;
                i += 1;
            }
            (w, true)
        }
        b'[' => {
            i += 1;
            while i < item.len() && item[i] != b']' && w < out.len() {
                out[w] = item[i].to_ascii_lowercase();
                w += 1;
                i += 1;
            }
            (w, true)
        }
        _ => {
            while i < item.len() && w < out.len() {
                let b = item[i];
                if b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80 {
                    out[w] = b.to_ascii_lowercase();
                    w += 1;
                    i += 1;
                } else {
                    break;
                }
            }
            (w, false)
        }
    }
}

/// Extracts ordered lowercase column names (`"col1|col2|..."`) from a `CREATE TABLE` DDL statement
/// into `col_arena`, skipping unquoted table-level SQL constraints.
fn extract_ordered_columns(
    sql: &[u8], clean_buf: &mut [u8], col_arena: &mut [u8], pos: &mut usize,
) -> Option<(u16, u16)> {
    let clen = strip_sql_comments(sql, clean_buf);
    let clean = &clean_buf[..clen];

    // Locate the first top-level `(` opening the column list.
    let mut open_idx = None;
    let mut quote: u8 = 0;
    for (idx, &b) in clean.iter().enumerate() {
        if quote != 0 {
            if (quote == b']' && b == b']') || (quote != b']' && b == quote) {
                quote = 0;
            }
            continue;
        }
        match b {
            b'\'' | b'"' | b'`' => quote = b,
            b'[' => quote = b']',
            b'(' => {
                open_idx = Some(idx);
                break;
            }
            _ => {}
        }
    }
    let open = open_idx?;
    if !is_create_table_header(&clean[..open]) {
        return None;
    }
    let body_start = open + 1;

    // Locate the matching top-level `)`.
    let mut depth = 1usize;
    let mut body_end = None;
    quote = 0;
    let mut i = body_start;
    while i < clean.len() {
        let b = clean[i];
        if quote != 0 {
            if quote == b']' {
                if b == b']' {
                    quote = 0;
                }
            } else if b == quote {
                if i + 1 < clean.len() && clean[i + 1] == quote {
                    i += 2;
                    continue;
                }
                quote = 0;
            }
            i += 1;
            continue;
        }
        match b {
            b'\'' | b'"' | b'`' => quote = b,
            b'[' => quote = b']',
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    body_end = Some(i);
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    let body = &clean[body_start..body_end?];

    let tuple_start = *pos;
    let mut col_count = 0usize;
    let mut ident_buf = [0u8; 128];
    let mut item_start = 0usize;
    depth = 0;
    quote = 0;
    let mut j = 0usize;
    while j <= body.len() {
        let at_split = if j == body.len() {
            true
        } else {
            let b = body[j];
            if quote != 0 {
                if quote == b']' {
                    if b == b']' {
                        quote = 0;
                    }
                } else if b == quote {
                    if j + 1 < body.len() && body[j + 1] == quote {
                        j += 2;
                        continue;
                    }
                    quote = 0;
                }
                false
            } else {
                match b {
                    b'\'' | b'"' | b'`' => {
                        quote = b;
                        false
                    }
                    b'[' => {
                        quote = b']';
                        false
                    }
                    b'(' => {
                        depth += 1;
                        false
                    }
                    b')' => {
                        depth = depth.saturating_sub(1);
                        false
                    }
                    b',' if depth == 0 => true,
                    _ => false,
                }
            }
        };

        if at_split {
            let item = &body[item_start..j];
            let (ilen, is_quoted) = extract_leading_column_ident(item, &mut ident_buf);
            let ident = &ident_buf[..ilen];
            let is_constraint = !is_quoted
                && matches!(ident, b"constraint" | b"primary" | b"unique" | b"check" | b"foreign");
            if ilen > 0 && !is_constraint {
                if col_count > 0 {
                    if *pos >= col_arena.len() {
                        *pos = tuple_start;
                        return None;
                    }
                    col_arena[*pos] = b'|';
                    *pos += 1;
                }
                let Some((cs, ce)) = push_normalized_ident(ident, col_arena, pos) else {
                    *pos = tuple_start;
                    return None;
                };
                if cs == ce {
                    if col_count > 0 {
                        *pos -= 1;
                    }
                } else {
                    col_count += 1;
                }
            }
            item_start = j + 1;
        }
        j += 1;
    }

    (col_count > 0).then_some((tuple_start as u16, *pos as u16))
}

/// Disambiguates small (1–3 table) SQLite schemas using exact `CREATE TABLE` DDL hashes and
/// ordered column-tuple (`S4`) hashes. Kept out-of-line with heap-backed buffers.
#[inline(never)]
fn resolve_tier3(
    reader: &mut PageReader<'_, '_, '_>, page_size: usize, usable_size: usize, enc: TextEncoding,
    s1_hash: u64, bookmarks: &[TableSqlBookmark],
) -> Option<&'static Subformat> {
    if bookmarks.is_empty() {
        return None;
    }

    let mut raw_sql = vec![0u8; MAX_SQL_LEN];
    let mut decoded_sql =
        if matches!(enc, TextEncoding::Utf8) { Vec::new() } else { vec![0u8; MAX_SQL_LEN] };
    let mut clean_buf = vec![0u8; MAX_SQL_LEN];
    let mut col_arena = vec![0u8; 2048];
    let mut col_pos = 0usize;
    let mut c_spans = [(0u16, 0u16); MAX_BOOKMARKS];
    let mut c_count = 0usize;
    let mut single_sql_hash = 0u64;

    for &bm in bookmarks {
        let rlen = read_record_slice(
            reader,
            page_size,
            usable_size,
            bm.loc,
            bm.sql_offset_in_rec,
            bm.sql_len,
            &mut raw_sql,
        )?;
        let sql_bytes: &[u8] = match enc {
            TextEncoding::Utf8 => {
                let mut end = rlen;
                while end > 0 && raw_sql[end - 1] == 0 {
                    end -= 1;
                }
                &raw_sql[..end]
            }
            TextEncoding::Utf16Le | TextEncoding::Utf16Be => {
                let dlen = decode_text(&raw_sql[..rlen], enc, &mut decoded_sql)?;
                &decoded_sql[..dlen]
            }
        };
        if bookmarks.len() == 1 {
            single_sql_hash = fnv1a64(sql_bytes);
        }
        if let Some(span) =
            extract_ordered_columns(sql_bytes, &mut clean_buf, &mut col_arena, &mut col_pos)
            && c_count < MAX_BOOKMARKS
        {
            c_spans[c_count] = span;
            c_count += 1;
        }
    }

    let mut s4_hash = 0u64;
    if c_count == bookmarks.len() {
        let c_slice = &mut c_spans[..c_count];
        c_slice.sort_unstable_by(|&(as_, ae), &(bs, be)| {
            col_arena[as_ as usize..ae as usize].cmp(&col_arena[bs as usize..be as usize])
        });

        let mut h = FNV1A64_OFFSET_BASIS;
        for (idx, &(s, e)) in c_slice.iter().enumerate() {
            if idx > 0 {
                h = fnv1a64_step(h, b"\n");
            }
            h = fnv1a64_step(h, &col_arena[s as usize..e as usize]);
        }
        s4_hash = h;
    }

    schemas::match_tier3(s1_hash, s4_hash, single_sql_hash, enc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_reader_does_not_double_read_on_short_eof_window() {
        let data = vec![0xABu8; 512];
        let mut input = Input::from_slice(&data);
        let mut win = vec![0u8; PAGE_READER_WINDOW];
        let mut reader = PageReader::new(&mut input, &mut win);
        let mut out = [0u8; 256];
        let n = reader.read_up_to(400, &mut out);
        assert_eq!(n, 112);
        assert!(out[..112].iter().all(|&b| b == 0xAB));
        assert_eq!(reader.window_reads, 1);
    }

    #[test]
    fn extract_ordered_columns_handles_quoted_keywords_and_rejects_non_column_lists() {
        let mut clean = vec![0u8; MAX_SQL_LEN];
        let mut arena = vec![0u8; 512];
        let mut pos = 0;

        // Quoted column names colliding with table-constraint keywords are preserved, while
        // unquoted table-level constraints are still skipped.
        let sql = br#"CREATE TABLE t ("check" INT, [unique] TEXT, `primary` BLOB, CHECK ("check" > 0), UNIQUE ([unique]))"#;
        let (s, e) = extract_ordered_columns(sql, &mut clean, &mut arena, &mut pos).unwrap();
        assert_eq!(&arena[s as usize..e as usize], b"check|unique|primary");

        // `CREATE VIRTUAL TABLE ... USING fts5(...)` and `CREATE TABLE ... AS SELECT fn(...)`
        // must not have module/function arguments misparsed as column definitions.
        assert_eq!(
            extract_ordered_columns(
                b"CREATE VIRTUAL TABLE payload USING fts5(name, value)",
                &mut clean,
                &mut arena,
                &mut pos,
            ),
            None
        );
        assert_eq!(
            extract_ordered_columns(
                b"CREATE TABLE payload AS SELECT substr(name, 1, 2)",
                &mut clean,
                &mut arena,
                &mut pos,
            ),
            None
        );
    }
}
