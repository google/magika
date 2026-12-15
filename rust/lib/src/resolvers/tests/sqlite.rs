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

//! SQLite 3 (`sqlite`) schema subformat identification: Tier 0/2A/2B/3 coverage, B-tree edge
//! cases, adversarial inputs, and false-positive regressions.

use super::{identify_with_metadata, resolve_slice, resolve_slice_with_metadata};
use crate::{ContentType, Input};

struct TempFileGuard(std::path::PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn encode_sqlite_varint(mut v: u64, out: &mut Vec<u8>) {
    if v <= 0x7F {
        out.push(v as u8);
        return;
    }
    let mut tmp = [0u8; 9];
    let mut n = 0usize;
    while v > 0 && n < 8 {
        tmp[n] = (v & 0x7F) as u8;
        v >>= 7;
        n += 1;
    }
    for i in (0..n).rev() {
        let b = tmp[i] | if i > 0 { 0x80 } else { 0 };
        out.push(b);
    }
}

fn encode_sqlite_text(s: &str, enc: u32) -> Vec<u8> {
    match enc {
        2 => s.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        3 => s.encode_utf16().flat_map(u16::to_be_bytes).collect(),
        _ => s.as_bytes().to_vec(),
    }
}

fn build_sqlite_schema_entry(
    kind: &str, name: &str, tbl_name: &str, sql: &str, enc: u32,
) -> Vec<u8> {
    let typ = encode_sqlite_text(kind, enc);
    let nam = encode_sqlite_text(name, enc);
    let tbl = encode_sqlite_text(tbl_name, enc);
    let sql_b = encode_sqlite_text(sql, enc);

    let mut hdr_body = Vec::new();
    encode_sqlite_varint((typ.len() as u64) * 2 + 13, &mut hdr_body);
    encode_sqlite_varint((nam.len() as u64) * 2 + 13, &mut hdr_body);
    encode_sqlite_varint((tbl.len() as u64) * 2 + 13, &mut hdr_body);
    encode_sqlite_varint(1, &mut hdr_body); // rootpage: 1-byte integer
    if sql_b.is_empty() {
        encode_sqlite_varint(0, &mut hdr_body); // NULL
    } else {
        encode_sqlite_varint((sql_b.len() as u64) * 2 + 13, &mut hdr_body);
    }

    let mut hdr_len_bytes = Vec::new();
    let mut total_hdr = hdr_body.len() + 1;
    loop {
        hdr_len_bytes.clear();
        encode_sqlite_varint(total_hdr as u64, &mut hdr_len_bytes);
        if hdr_len_bytes.len() + hdr_body.len() == total_hdr {
            break;
        }
        total_hdr = hdr_len_bytes.len() + hdr_body.len();
    }

    let mut rec = Vec::new();
    rec.extend_from_slice(&hdr_len_bytes);
    rec.extend_from_slice(&hdr_body);
    rec.extend_from_slice(&typ);
    rec.extend_from_slice(&nam);
    rec.extend_from_slice(&tbl);
    rec.push(2); // rootpage = 2
    rec.extend_from_slice(&sql_b);
    rec
}

fn build_sqlite_schema_record(name: &str, sql: &str, enc: u32) -> Vec<u8> {
    build_sqlite_schema_entry("table", name, name, sql, enc)
}

fn init_sqlite_header(buf: &mut [u8], page_size: usize, enc: u32) {
    buf[..16].copy_from_slice(b"SQLite format 3\0");
    let pg_raw: u16 = if page_size == 65536 { 1 } else { page_size as u16 };
    buf[16..18].copy_from_slice(&pg_raw.to_be_bytes());
    buf[18] = 1; // write version
    buf[19] = 1; // read version
    buf[20] = 0; // reserved space
    buf[21..24].copy_from_slice(&[64, 32, 32]);
    buf[44..48].copy_from_slice(&4u32.to_be_bytes()); // schema format
    buf[56..60].copy_from_slice(&enc.to_be_bytes());
}

fn write_leaf_schema_page(page: &mut [u8], hdr_off: usize, enc: u32, tables: &[(&str, &str)]) {
    page[hdr_off] = 0x0D; // table B-tree leaf page
    page[hdr_off + 3..hdr_off + 5].copy_from_slice(&(tables.len() as u16).to_be_bytes());
    let mut cursor = page.len();
    for (idx, &(name, sql)) in tables.iter().enumerate() {
        let rec = build_sqlite_schema_record(name, sql, enc);
        let mut cell = Vec::new();
        encode_sqlite_varint(rec.len() as u64, &mut cell);
        encode_sqlite_varint((idx + 1) as u64, &mut cell);
        cell.extend_from_slice(&rec);
        cursor -= cell.len();
        page[cursor..cursor + cell.len()].copy_from_slice(&cell);
        let ptr_off = hdr_off + 8 + idx * 2;
        page[ptr_off..ptr_off + 2].copy_from_slice(&(cursor as u16).to_be_bytes());
    }
    page[hdr_off + 5..hdr_off + 7].copy_from_slice(&(cursor as u16).to_be_bytes());
}

fn build_sqlite_leaf_db(page_size: usize, enc: u32, tables: &[(&str, &str)]) -> Vec<u8> {
    let mut db = vec![0u8; page_size];
    init_sqlite_header(&mut db, page_size, enc);
    write_leaf_schema_page(&mut db, 100, enc, tables);
    db
}

fn build_sqlite_interior_db(
    page_size: usize, total_pages: usize, child_page: u32, enc: u32, tables: &[(&str, &str)],
) -> Vec<u8> {
    let mut db = vec![0u8; page_size * total_pages];
    init_sqlite_header(&mut db, page_size, enc);
    // Page 1: interior table B-tree page pointing to `child_page` via right_child.
    db[100] = 0x05;
    db[108..112].copy_from_slice(&child_page.to_be_bytes());
    let child_off = (child_page as usize - 1) * page_size;
    write_leaf_schema_page(&mut db[child_off..child_off + page_size], 0, enc, tables);
    db
}

fn build_sqlite_overflow_tier3_db(table_name: &str, sql: &str) -> Vec<u8> {
    let page_size = 512usize;
    let rec = build_sqlite_schema_record(table_name, sql, 1);
    let max_local = page_size - 35;
    assert!(rec.len() > max_local, "test SQL must spill to an overflow page");
    let min_local = ((page_size - 12) * 32 / 255).saturating_sub(23);
    let k = min_local + ((rec.len() - min_local) % (page_size - 4));
    let local_len = if k <= max_local { k } else { min_local };

    let mut db = vec![0u8; page_size * 2];
    init_sqlite_header(&mut db, page_size, 1);
    db[100] = 0x0D;
    db[103..105].copy_from_slice(&1u16.to_be_bytes());

    let mut cell = Vec::new();
    encode_sqlite_varint(rec.len() as u64, &mut cell);
    encode_sqlite_varint(1, &mut cell);
    cell.extend_from_slice(&rec[..local_len]);
    cell.extend_from_slice(&2u32.to_be_bytes()); // overflow page = 2

    let cell_off = page_size - cell.len();
    db[cell_off..page_size].copy_from_slice(&cell);
    db[108..110].copy_from_slice(&(cell_off as u16).to_be_bytes());
    db[105..107].copy_from_slice(&(cell_off as u16).to_be_bytes());

    // Page 2: overflow page with next_pg = 0 followed by remaining payload bytes.
    let rem = &rec[local_len..];
    assert!(rem.len() <= page_size - 4);
    db[page_size + 4..page_size + 4 + rem.len()].copy_from_slice(rem);
    db
}

/// Builds a 512-byte-page SQLite DB containing arbitrary `sqlite_schema` records, spilling any
/// record exceeding `max_local` into sequential overflow pages starting at page 2.
fn build_512b_db_with_records(enc: u32, records: &[Vec<u8>]) -> Vec<u8> {
    const PG: usize = 512;
    let max_local = PG - 35;
    let min_local = ((PG - 12) * 32 / 255).saturating_sub(23);
    let chunk_cap = PG - 4;

    let mut db = vec![0u8; PG];
    init_sqlite_header(&mut db, PG, enc);
    db[100] = 0x0D;
    db[103..105].copy_from_slice(&(records.len() as u16).to_be_bytes());

    let mut cursor = PG;
    for (idx, rec) in records.iter().enumerate() {
        let mut cell = Vec::new();
        encode_sqlite_varint(rec.len() as u64, &mut cell);
        encode_sqlite_varint((idx + 1) as u64, &mut cell);
        if rec.len() <= max_local {
            cell.extend_from_slice(rec);
        } else {
            let k = min_local + ((rec.len() - min_local) % chunk_cap);
            let local_len = if k <= max_local { k } else { min_local };
            cell.extend_from_slice(&rec[..local_len]);
            let first_ovf = (db.len() / PG + 1) as u32;
            cell.extend_from_slice(&first_ovf.to_be_bytes());
            let mut rem = &rec[local_len..];
            while !rem.is_empty() {
                let take = rem.len().min(chunk_cap);
                let mut ovf = vec![0u8; PG];
                let next_pg = if take < rem.len() { (db.len() / PG + 2) as u32 } else { 0 };
                ovf[..4].copy_from_slice(&next_pg.to_be_bytes());
                ovf[4..4 + take].copy_from_slice(&rem[..take]);
                db.extend_from_slice(&ovf);
                rem = &rem[take..];
            }
        }
        cursor -= cell.len();
        db[cursor..cursor + cell.len()].copy_from_slice(&cell);
        let ptr_off = 108 + idx * 2;
        db[ptr_off..ptr_off + 2].copy_from_slice(&(cursor as u16).to_be_bytes());
    }
    db[105..107].copy_from_slice(&(cursor as u16).to_be_bytes());
    db
}

#[test]
fn resolvers_sqlite_schema_subformats_edge_cases() {
    // Generic existing SQLite fixtures remain ContentType::Sqlite without a subformat.
    for path in [
        "../../tests_data/basic/sqlite/weather_stations.sqlite",
        "../../tests_data/previous_missdetections/sqlite/test-gh-616.db",
        "../../tests_data/resolvers/fixtures/database/sqlite.sqlite",
    ] {
        let mut input = Input::from_file(std::fs::File::open(path).unwrap()).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::Sqlite], "expected sqlite on {path}");
        assert_eq!(meta.get("subformat"), None, "unexpected subformat on {path}");
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/729"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000461"));
    }

    // Generic schemas and Tier-3 table names with unrelated columns must not false-positive.
    for tables in [
        &[("users", "CREATE TABLE users(id INT, name TEXT)")][..],
        &[("cache", "CREATE TABLE cache(k TEXT, v BLOB)")],
        &[("files", "CREATE TABLE files(id INT, name TEXT)")],
        &[("main", "CREATE TABLE main(a INT, b INT)")],
        &[("Dict", "CREATE TABLE Dict(k TEXT, v TEXT)")],
        &[("ItemTable", "CREATE TABLE ItemTable(id INT, label TEXT)")],
        &[("sync_history", "CREATE TABLE sync_history(id INT, status TEXT)")],
        &[("global_config", "CREATE TABLE global_config(k TEXT, v TEXT)")],
        &[("application_usage", "CREATE TABLE application_usage(id INT, name TEXT)")],
        &[("settings", "CREATE TABLE settings(id INT, name TEXT, type TEXT, data BLOB)")],
        &[("origins", "CREATE TABLE origins(origin TEXT, path TEXT)")],
        &[("kine", "CREATE TABLE kine(id INT, label TEXT)")],
        &[("kine", "CREATE TABLE kine(id INT)"), ("extra", "CREATE TABLE extra(id INT)")],
        &[("rep_cache", "CREATE TABLE rep_cache(id INT, val BLOB)")],
        &[("rep_cache", "CREATE TABLE rep_cache(id INT)"), ("extra", "CREATE TABLE extra(id INT)")],
        &[
            ("snapshots", "CREATE TABLE snapshots(id INT)"),
            ("raw", "CREATE TABLE raw(id INT)"),
            ("other", "CREATE TABLE other(id INT)"),
        ],
        &[
            ("groups", "CREATE TABLE groups(a INT)"),
            ("prefs", "CREATE TABLE prefs(b INT)"),
            ("settings", "CREATE TABLE settings(c INT)"),
        ],
        &[
            ("databases", "CREATE TABLE databases(id INT)"),
            ("events", "CREATE TABLE events(id INT)"),
            ("projects", "CREATE TABLE projects(id INT)"),
        ],
        &[("active", "CREATE TABLE active(id INT)"), ("refindex", "CREATE TABLE refindex(id INT)")],
        &[("diffs", "CREATE TABLE diffs(a INT)"), ("metadata", "CREATE TABLE metadata(k TEXT)")],
        &[
            ("android_metadata", "CREATE TABLE android_metadata(locale TEXT)"),
            ("cache", "CREATE TABLE cache(k TEXT, v BLOB)"),
        ],
        &[
            ("data", "CREATE TABLE data(id INT, body BLOB)"),
            ("snapshots", "CREATE TABLE snapshots(id INT, ts INT)"),
        ],
        &[("cookies", "CREATE TABLE cookies(id INT, name TEXT)")],
        &[("messages", "CREATE TABLE messages(id INT, body TEXT)")],
        &[("messages", "CREATE TABLE messages(type INT, entry BLOB)")],
        &[("global_config", "CREATE TABLE global_config(name VARCHAR(64), value BLOB)")],
        // Generic multi-table databases sharing 2-table Chromium/Android/Apple/media names must
        // not false-positive on anchor rules.
        &[
            ("cookies", "CREATE TABLE cookies(k TEXT)"),
            ("meta", "CREATE TABLE meta(k TEXT)"),
            ("sessions", "CREATE TABLE sessions(id INT)"),
        ],
        &[
            ("thumbnails", "CREATE TABLE thumbnails(id INT)"),
            ("meta", "CREATE TABLE meta(k TEXT)"),
            ("photos", "CREATE TABLE photos(id INT)"),
        ],
        &[
            ("bounces", "CREATE TABLE bounces(addr TEXT)"),
            ("meta", "CREATE TABLE meta(k TEXT)"),
            ("campaigns", "CREATE TABLE campaigns(id INT)"),
        ],
        &[
            ("autofill", "CREATE TABLE autofill(k TEXT)"),
            ("meta", "CREATE TABLE meta(k TEXT)"),
            ("other", "CREATE TABLE other(id INT)"),
        ],
        &[
            ("downloads", "CREATE TABLE downloads(id INT)"),
            ("request_headers", "CREATE TABLE request_headers(id INT)"),
            ("crawl_queue", "CREATE TABLE crawl_queue(id INT)"),
        ],
        &[
            ("app", "CREATE TABLE app(id INT)"),
            ("notifications", "CREATE TABLE notifications(id INT)"),
            ("record", "CREATE TABLE record(id INT)"),
        ],
        &[
            ("album_artwork", "CREATE TABLE album_artwork(id INT)"),
            ("genre", "CREATE TABLE genre(id INT)"),
            ("audio", "CREATE TABLE audio(id INT)"),
        ],
        // Tier-3 `(config, results, unmatched)` with unrelated columns must not fall through
        // to Diaphora.
        &[
            ("config", "CREATE TABLE config(k TEXT)"),
            ("results", "CREATE TABLE results(id INT)"),
            ("unmatched", "CREATE TABLE unmatched(id INT)"),
        ],
        // Multi-table Tier-3 where one table lacks a column list or is a virtual / AS SELECT table
        // must not match Sketch via the remaining table's `(name, value)` tuple.
        &[
            ("metadata", "CREATE TABLE metadata(name TEXT, value BLOB)"),
            ("payload", "CREATE VIRTUAL TABLE payload USING fts5"),
        ],
        &[
            ("metadata", "CREATE TABLE metadata(name TEXT, value BLOB)"),
            ("payload", "CREATE VIRTUAL TABLE payload USING fts5(name, value)"),
        ],
        &[
            ("metadata", "CREATE TABLE metadata(name TEXT, value BLOB)"),
            ("payload", "CREATE TABLE payload AS SELECT substr(name, value)"),
        ],
        // Embedded newline in a single table name cannot spoof multi-table S1 ("cookies\nmeta").
        &[("cookies\nmeta", "CREATE TABLE \"cookies\nmeta\"(x INT)")],
        // Embedded pipe in a single quoted column name cannot spoof 5-column sqlar S4.
        &[("sqlar", "CREATE TABLE sqlar(\"name|mode|mtime|sz|data\" TEXT)")],
    ] {
        let db = build_sqlite_leaf_db(4096, 1, tables);
        let (cts, meta) = resolve_slice_with_metadata(&db);
        assert_eq!(cts, vec![ContentType::Sqlite]);
        assert_eq!(meta.get("subformat"), None, "unexpected match on {tables:?}");
    }

    // Tier-3 exact DDL & S4 matches across UTF-8 and UTF-16LE.
    type Tier3Case<'a> = (u32, &'a [(&'a str, &'a str)], &'a str);
    let tier3_cases: &[Tier3Case<'_>] = &[
        (
            1,
            &[(
                "ItemTable",
                "CREATE TABLE ItemTable (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB)",
            )],
            "VS Code workspace state (state.vscdb)",
        ),
        (
            2,
            &[("ItemTable", "CREATE TABLE ItemTable (key TEXT, value BLOB)")],
            "Chromium LocalStorage (ItemTable)",
        ),
        (
            1,
            &[("main", "CREATE TABLE main(key BLOB PRIMARY KEY NOT NULL, value BLOB NOT NULL)")],
            "Bitcoin Core descriptor wallet",
        ),
        (
            1,
            &[("cache", "CREATE TABLE cache(key PRIMARY KEY, value)")],
            "AMD DirectX shader cache (.dxcache)",
        ),
        (
            1,
            &[(
                "Cache",
                "CREATE TABLE Cache (\n    domain    text not null,\n    key       text not null,\n    value     text not null,\n    timestamp integer not null,\n    primary key (domain, key)\n)",
            )],
            "Nix fetcher cache",
        ),
        (
            1,
            &[(
                "Files",
                "CREATE TABLE Files(Filename TEXT PRIMARY KEY,Data BLOB,LastModified INTEGER)",
            )],
            "CEWE Photobook project (.mcfx)",
        ),
        (
            1,
            &[("locks", "CREATE TABLE locks(   lock_file varchar(32),   unique_name varchar(32))")],
            "Python lockfile.sqlitelockfile database",
        ),
        (
            2,
            &[("Origins", "CREATE TABLE Origins (origin TEXT, path TEXT)")],
            "Apple Safari LocalStorage tracker (StorageTracker.db)",
        ),
        (
            1,
            &[(
                "Origins",
                "CREATE TABLE Origins (origin TEXT UNIQUE ON CONFLICT REPLACE, path TEXT)",
            )],
            "Apple Safari LocalStorage tracker (StorageTracker.db)",
        ),
        (
            1,
            &[
                (
                    "tObjDimPts",
                    "CREATE TABLE tObjDimPts(id INT, handle INT, dimblkname TEXT, pt1x REAL, pt1y REAL, pt2x REAL, pt2y REAL, pt3x REAL, pt3y REAL, pt4x REAL, pt4y REAL, pt5x REAL, pt5y REAL, textrot REAL, dimscale REAL, dimstyle TEXT, leaderlen REAL, oblique REAL)",
                ),
                (
                    "tables_version",
                    "CREATE TABLE tables_version(table_name TEXT, table_version INT)",
                ),
            ],
            "AutoCAD dimension points cache",
        ),
        (
            1,
            &[(
                "sync_history",
                "CREATE TABLE sync_history (event_type TEXT NOT NULL,file_event_type TEXT,direction TEXT,file_id TEXT,local_path TEXT,other_user INTEGER,timestamp INTEGER NOT NULL)",
            )],
            "Dropbox sync history database",
        ),
        (
            1,
            &[(
                "cache",
                "CREATE TABLE cache(_id INT, url TEXT, filepath TEXT, lastmodify TEXT, etag TEXT, expires INT, expiresstring TEXT, mimetype TEXT, encoding TEXT, httpstatus INT, location TEXT, contentlength INT, contentdisposition TEXT)",
            )],
            "Android WebView HTTP Cache (webviewCache.db)",
        ),
        (
            1,
            &[(
                "global_config",
                "CREATE TABLE global_config(\n  name TEXT PRIMARY KEY,\n  value TEXT\n)",
            )],
            "Fossil SCM global configuration",
        ),
        (
            1,
            &[
                ("metadata", "CREATE TABLE metadata(name TEXT, value BLOB)"),
                ("payload", "CREATE TABLE payload(name TEXT, value BLOB)"),
            ],
            "Sketch design document (.sketch)",
        ),
    ];
    for &(enc, tables, expected_sub) in tier3_cases {
        let db = build_sqlite_leaf_db(4096, enc, tables);
        let (cts, meta) = resolve_slice_with_metadata(&db);
        assert_eq!(cts, vec![ContentType::Sqlite]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some(expected_sub),
            "Tier-3 mismatch for enc={enc} tables={tables:?}"
        );
    }

    // Tier 0 `BeLn` (Bentley localization) and Tier 2A/2B fallbacks (Binary Ninja exact 2-table,
    // Monotone without user_version, Plaso legacy schema, and framework catch-all ordering).
    let mut beln = vec![0u8; 132];
    init_sqlite_header(&mut beln, 1024, 1);
    beln[68..72].copy_from_slice(b"BeLn");
    let (cts, meta) = resolve_slice_with_metadata(&beln);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("Bentley localization database"));

    let bndb_2tbl = build_sqlite_leaf_db(
        4096,
        1,
        &[("raw", "CREATE TABLE raw(data BLOB)"), ("snapshots", "CREATE TABLE snapshots(id INT)")],
    );
    let (_, meta) = resolve_slice_with_metadata(&bndb_2tbl);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Binary Ninja analysis database (.bndb)")
    );

    let monotone_schema = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("revision_ancestry", "CREATE TABLE revision_ancestry(p, c)"),
            ("revision_certs", "CREATE TABLE revision_certs(id)"),
            ("rosters", "CREATE TABLE rosters(id)"),
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&monotone_schema);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("Monotone SCM repository (.mtn)"));

    let xklb_schema = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("captions", "CREATE TABLE captions(media_id INT)"),
            ("media", "CREATE TABLE media(id INT)"),
            ("playlists", "CREATE TABLE playlists(id INT)"),
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&xklb_schema);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("xklb media library database"));

    let dips_3tbl = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("bounces", "CREATE TABLE bounces(site TEXT)"),
            ("meta", "CREATE TABLE meta(key TEXT, value TEXT)"),
            ("popups", "CREATE TABLE popups(opener_site TEXT)"),
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&dips_3tbl);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Chromium Bounce Tracking Mitigations database (DIPS)")
    );

    // Specific Android / Apple apps with `room_master_table` or CoreData metadata tables must not
    // be shadowed by generic Room / CoreData catch-alls.
    let whatsapp_with_room = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("room_master_table", "CREATE TABLE room_master_table(id INT, identity_hash TEXT)"),
            ("wa_contacts", "CREATE TABLE wa_contacts(jid TEXT)"),
            ("wa_vnames", "CREATE TABLE wa_vnames(jid TEXT)"),
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&whatsapp_with_room);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("WhatsApp Contacts database (wa.db)")
    );

    let pl_with_coredata = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("z_metadata", "CREATE TABLE z_metadata(z_version INT)"),
            ("z_primarykey", "CREATE TABLE z_primarykey(z_ent INT)"),
            ("cloud_entry", "CREATE TABLE cloud_entry(id INT)"),
            ("local_entry", "CREATE TABLE local_entry(id INT)"),
            ("overlay_status", "CREATE TABLE overlay_status(id INT)"),
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&pl_with_coredata);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Google Drive Backup and Sync snapshot database")
    );

    // Plaso storage without `event_tag` / `session_start` resolves via `event_data` +
    // `metadata` + `event_source` + `parser_count`.
    let legacy_plaso = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("event_data", "CREATE TABLE event_data(_identifier INT, _data BLOB)"),
            ("event_source", "CREATE TABLE event_source(_identifier INT, data_type TEXT)"),
            ("metadata", "CREATE TABLE metadata(key TEXT, value TEXT)"),
            ("parser_count", "CREATE TABLE parser_count(_identifier INT, name TEXT)"),
        ],
    );
    let (cts, meta) = resolve_slice_with_metadata(&legacy_plaso);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Plaso forensic event storage (.plaso)")
    );

    // Audacity 3 schema overrides PRONOM PUID to fmt/1826 and clears SQLite's generic LoC FDD.
    let audacity = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("project", "CREATE TABLE project(id INT)"),
            ("sampleblocks", "CREATE TABLE sampleblocks(blockid INT)"),
        ],
    );
    let (cts, meta) = resolve_slice_with_metadata(&audacity);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("Audacity 3 project (.aup3)"));
    assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1826"));
    assert_eq!(meta.get("loc_fdd"), None);

    // Encoding-gated UTF-16BE anchor match (`cachedplugins`).
    let vst_be =
        build_sqlite_leaf_db(4096, 3, &[("CachedPlugins", "CREATE TABLE CachedPlugins(id)")]);
    let (cts, meta) = resolve_slice_with_metadata(&vst_be);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("Audio DAW VST plugin cache"));
    let vst_utf8 =
        build_sqlite_leaf_db(4096, 1, &[("CachedPlugins", "CREATE TABLE CachedPlugins(id)")]);
    let (_, meta) = resolve_slice_with_metadata(&vst_utf8);
    assert_eq!(meta.get("subformat"), None);

    // Tier-3 DDL spanning an overflow page with SQL comments, quoted identifiers, and table
    // constraints still extracts ordered columns and resolves `sqlar`.
    let pad = " ".repeat(430);
    let overflow_sql = format!(
        "CREATE TABLE sqlar /* header comment {pad} */ (\n\
         -- line comment\n\
         \"name\" TEXT PRIMARY KEY, `mode` INT, [mtime] INT, sz INT, data BLOB,\n\
         UNIQUE (name))"
    );
    let overflow_db = build_sqlite_overflow_tier3_db("sqlar", &overflow_sql);
    let (cts, meta) = resolve_slice_with_metadata(&overflow_db);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("SQLite Archive (.sqlar)"));

    // Lazy Content::Partial (> 64 KiB file on disk) with child leaf page past offset 65536
    // exercises PageReader + Input::read_chunk_at without loading the full file into memory.
    let big_db = build_sqlite_interior_db(
        4096,
        25,
        20,
        1,
        &[
            ("cookies", "CREATE TABLE cookies(k TEXT)"),
            ("meta", "CREATE TABLE meta(k TEXT, v TEXT)"),
        ],
    );
    assert!(big_db.len() > 65536);
    let tmp_guard = TempFileGuard(std::env::temp_dir().join(format!(
        "magika_sqlite_partial_test_{}_{:?}.db",
        std::process::id(),
        std::thread::current().id()
    )));
    std::fs::write(&tmp_guard.0, &big_db).unwrap();
    let file_res = {
        let mut input = Input::from_file(std::fs::File::open(&tmp_guard.0).unwrap()).unwrap();
        identify_with_metadata(&mut input).unwrap()
    };
    drop(tmp_guard);
    assert_eq!(file_res.0, vec![ContentType::Sqlite]);
    assert_eq!(file_res.1.get("subformat").map(String::as_str), Some("Chromium Cookies database"));

    // Adversarial: cyclic interior B-tree (page 1 -> page 2 -> page 1).
    let mut cyclic_btree = vec![0u8; 8192];
    init_sqlite_header(&mut cyclic_btree, 4096, 1);
    cyclic_btree[100] = 0x05;
    cyclic_btree[108..112].copy_from_slice(&2u32.to_be_bytes());
    cyclic_btree[4096] = 0x05;
    cyclic_btree[4096 + 8..4096 + 12].copy_from_slice(&1u32.to_be_bytes());
    let (cts, meta) = resolve_slice_with_metadata(&cyclic_btree);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat"), None);

    // Adversarial: cyclic overflow page chain on a Tier-3 candidate (page 2 -> page 2 when
    // the declared SQL length requires a second overflow page).
    let long_pad = " ".repeat(950);
    let long_sql = format!(
        "CREATE TABLE sqlar /* {long_pad} */ (name TEXT, mode INT, mtime INT, sz INT, data BLOB)"
    );
    let rec = build_sqlite_schema_record("sqlar", &long_sql, 1);
    let max_local = 512usize - 35;
    let min_local = ((512usize - 12) * 32 / 255).saturating_sub(23);
    let k = min_local + ((rec.len() - min_local) % (512 - 4));
    let local_len = if k <= max_local { k } else { min_local };
    assert!(rec.len() > local_len + 508, "must require >= 2 overflow pages");
    let mut cyclic_ovf = vec![0u8; 512 * 2];
    init_sqlite_header(&mut cyclic_ovf, 512, 1);
    cyclic_ovf[100] = 0x0D;
    cyclic_ovf[103..105].copy_from_slice(&1u16.to_be_bytes());
    let mut cell = Vec::new();
    encode_sqlite_varint(rec.len() as u64, &mut cell);
    encode_sqlite_varint(1, &mut cell);
    cell.extend_from_slice(&rec[..local_len]);
    cell.extend_from_slice(&2u32.to_be_bytes());
    let cell_off = 512 - cell.len();
    cyclic_ovf[cell_off..512].copy_from_slice(&cell);
    cyclic_ovf[108..110].copy_from_slice(&(cell_off as u16).to_be_bytes());
    cyclic_ovf[105..107].copy_from_slice(&(cell_off as u16).to_be_bytes());
    // Page 2 loops back to page 2.
    cyclic_ovf[512..516].copy_from_slice(&2u32.to_be_bytes());
    cyclic_ovf[516..1024].copy_from_slice(&rec[local_len..local_len + 508]);
    let (cts, meta) = resolve_slice_with_metadata(&cyclic_ovf);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat"), None);

    // Adversarial: malformed 9-byte 0xFF varints and out-of-bounds cell pointer.
    let mut corrupt_varint = vec![0u8; 1024];
    init_sqlite_header(&mut corrupt_varint, 1024, 1);
    corrupt_varint[100] = 0x0D;
    corrupt_varint[103..105].copy_from_slice(&2u16.to_be_bytes());
    corrupt_varint[108..110].copy_from_slice(&200u16.to_be_bytes());
    corrupt_varint[110..112].copy_from_slice(&1020u16.to_be_bytes());
    corrupt_varint[200..232].fill(0xFF);
    let (cts, meta) = resolve_slice_with_metadata(&corrupt_varint);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat"), None);

    // Adversarial: huge 9-byte 0xFF serial types in columns 2 and 3 of a valid `"table"` cell
    // must not overflow when computing `sql_off_in_rec`.
    let mut overflow_cols = vec![0u8; 512];
    init_sqlite_header(&mut overflow_cols, 512, 1);
    overflow_cols[100] = 0x0D;
    overflow_cols[103..105].copy_from_slice(&1u16.to_be_bytes());
    let mut bad_cell = vec![
        40, // payload_size
        1,  // rowid
        22, // hdr_size = 1 + 1 + 1 + 9 + 9 + 1
        23, // col 0: text len 5 ("table")
        15, // col 1: text len 1 ("a")
    ];
    bad_cell.extend_from_slice(&[0xFF; 9]); // col 2: serial type u64::MAX
    bad_cell.extend_from_slice(&[0xFF; 9]); // col 3: serial type u64::MAX
    bad_cell.push(1); // col 4: len 1
    bad_cell.extend_from_slice(b"tablea");
    overflow_cols[200..200 + bad_cell.len()].copy_from_slice(&bad_cell);
    overflow_cols[108..110].copy_from_slice(&200u16.to_be_bytes());
    let (cts, meta) = resolve_slice_with_metadata(&overflow_cols);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat"), None);

    // Adversarial: corrupt record header (varint straddling `hdr_end`) clears
    // `schema_complete` so exact-only S1 does not fire.
    let mut straddling_hdr = build_sqlite_leaf_db(
        4096,
        1,
        &[
            ("opm_data", "CREATE TABLE opm_data(k)"),
            ("opm_data_v2", "CREATE TABLE opm_data_v2(k)"),
            ("opm_meta", "CREATE TABLE opm_meta(k)"),
        ],
    );
    let corrupt_cell_off = 300usize;
    let corrupt_cell = [10u8, 4, 2, 0x80, 0x00, 0, 0, 0, 0, 0, 0, 0];
    straddling_hdr[corrupt_cell_off..corrupt_cell_off + corrupt_cell.len()]
        .copy_from_slice(&corrupt_cell);
    straddling_hdr[103..105].copy_from_slice(&4u16.to_be_bytes());
    straddling_hdr[108 + 6..108 + 8].copy_from_slice(&(corrupt_cell_off as u16).to_be_bytes());
    let (cts, meta) = resolve_slice_with_metadata(&straddling_hdr);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat"), None);

    // Incomplete walk (`schema_complete == false`): exact-only S1 does not fire when a
    // sibling page is missing, whereas an anchor-table match still resolves gracefully.
    let mut s1_only = build_sqlite_interior_db(
        4096,
        2,
        2,
        1,
        &[
            ("opm_data", "CREATE TABLE opm_data(k)"),
            ("opm_data_v2", "CREATE TABLE opm_data_v2(k)"),
            ("opm_meta", "CREATE TABLE opm_meta(k)"),
        ],
    );
    let (_, meta_complete) = resolve_slice_with_metadata(&s1_only);
    assert_eq!(
        meta_complete.get("subformat").map(String::as_str),
        Some("Adobe Creative Cloud OOBE policy database")
    );
    s1_only[103..105].copy_from_slice(&1u16.to_be_bytes());
    s1_only[112..114].copy_from_slice(&4000u16.to_be_bytes());
    s1_only[4000..4004].copy_from_slice(&999u32.to_be_bytes());
    let (_, meta_incomplete) = resolve_slice_with_metadata(&s1_only);
    assert_eq!(meta_incomplete.get("subformat"), None);

    let mut anchor_incomplete = build_sqlite_interior_db(
        4096,
        2,
        2,
        1,
        &[
            ("moz_places", "CREATE TABLE moz_places(id INT)"),
            ("moz_historyvisits", "CREATE TABLE moz_historyvisits(id INT)"),
        ],
    );
    anchor_incomplete[103..105].copy_from_slice(&1u16.to_be_bytes());
    anchor_incomplete[112..114].copy_from_slice(&4000u16.to_be_bytes());
    anchor_incomplete[4000..4004].copy_from_slice(&999u32.to_be_bytes());
    let (cts, meta_anchor) = resolve_slice_with_metadata(&anchor_incomplete);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(
        meta_anchor.get("subformat").map(String::as_str),
        Some("Mozilla Firefox Places database (places.sqlite)")
    );

    // Deterministic truncation & mutation sweep over SQLite leaf, UTF-16, interior, and
    // overflow Tier-3 seeds: guarantees zero panics and ContentType parity with/without
    // metadata.
    let sqlite_seeds: Vec<Vec<u8>> = vec![
        overflow_db,
        build_sqlite_leaf_db(
            512,
            2,
            &[("ItemTable", "CREATE TABLE ItemTable (key TEXT, value BLOB)")],
        ),
        build_sqlite_interior_db(
            512,
            3,
            2,
            1,
            &[
                ("cookies", "CREATE TABLE cookies(k TEXT)"),
                ("meta", "CREATE TABLE meta(k TEXT, v TEXT)"),
            ],
        ),
        overflow_cols,
    ];
    for seed in &sqlite_seeds {
        for trunc in (0..=seed.len()).step_by(7) {
            let slice = &seed[..trunc];
            let plain = resolve_slice(slice);
            let (with_meta, meta) = resolve_slice_with_metadata(slice);
            assert_eq!(plain, with_meta);
            if plain.is_empty() {
                assert!(meta.is_empty());
            }
        }
    }
    let mut rng = 0xD1B5_4A32_D192_ED03u64;
    for (i, seed) in sqlite_seeds.iter().cycle().take(5_000).enumerate() {
        let mut buf = seed.clone();
        for _ in 0..=(i % 5) {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            // Mutate inside the B-tree pages (keeping the 100-byte SQLite header intact most
            // of the time so the mutation actually exercises `sqlite_schema_subformat`).
            let idx = if (rng & 7) == 0 {
                (rng as usize) % buf.len()
            } else {
                100 + ((rng as usize) % (buf.len() - 100))
            };
            buf[idx] ^= (rng >> 32) as u8;
        }
        let plain = resolve_slice(&buf);
        let (with_meta, meta) = resolve_slice_with_metadata(&buf);
        assert_eq!(plain, with_meta);
        if plain.is_empty() {
            assert!(meta.is_empty());
        }
    }
}

#[test]
fn resolvers_sqlite_btree_boundary_regressions() {
    // 1. Out-of-page cell pointer array on a 512-byte page: `cell_count = 256` exceeds page 1's
    //    202-pointer capacity, so page 2's bytes must NOT be read as page-1 cell pointers.
    let mut cross_page_ptrs = vec![0u8; 1024];
    init_sqlite_header(&mut cross_page_ptrs, 512, 1);
    cross_page_ptrs[100] = 0x0D;
    cross_page_ptrs[103..105].copy_from_slice(&256u16.to_be_bytes());
    // Place a valid `moz_cookies` cell at offset 460 of page 1, and put its pointer ONLY on page 2
    // (at byte offset 512, which is pointer index 202 if page-1 pointer reading didn't clamp!).
    let moz_rec = build_sqlite_schema_record("moz_cookies", "CREATE TABLE moz_cookies(id INT)", 1);
    let mut moz_cell = Vec::new();
    encode_sqlite_varint(moz_rec.len() as u64, &mut moz_cell);
    encode_sqlite_varint(1, &mut moz_cell);
    moz_cell.extend_from_slice(&moz_rec);
    let cell_off = 512 - moz_cell.len();
    cross_page_ptrs[cell_off..512].copy_from_slice(&moz_cell);
    cross_page_ptrs[512..514].copy_from_slice(&(cell_off as u16).to_be_bytes());
    let (cts, meta) = resolve_slice_with_metadata(&cross_page_ptrs);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat"), None);

    // 2. Non-table (`index`) row whose name spills past `min_local` (39 B on a 512 B page) must
    //    NOT taint `schema_complete`, so an exact-only Tier 2A S1 schema still matches.
    let long_idx_name = "idx_".to_string() + &"a".repeat(60);
    let mut idx_pad_len = 350usize;
    let idx_rec = loop {
        let r = build_sqlite_schema_entry(
            "index",
            &long_idx_name,
            "opm_data",
            &format!(
                "CREATE INDEX {long_idx_name} ON opm_data(k) /* {} */",
                " ".repeat(idx_pad_len)
            ),
            1,
        );
        if r.len() > 477 && (39 + ((r.len() - 39) % 508)) > 477 {
            break r;
        }
        idx_pad_len += 1;
    };
    let db_with_long_idx = build_512b_db_with_records(
        1,
        &[
            build_sqlite_schema_record("opm_data", "CREATE TABLE opm_data(k)", 1),
            build_sqlite_schema_record("opm_data_v2", "CREATE TABLE opm_data_v2(k)", 1),
            build_sqlite_schema_record("opm_meta", "CREATE TABLE opm_meta(k)", 1),
            idx_rec,
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&db_with_long_idx);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Adobe Creative Cloud OOBE policy database")
    );

    // 3. Valid `table` row on a 512-byte page where `local_payload == min_local (39 B)` causes the
    //    table name itself to spill into an overflow page must still be assembled and matched.
    let tbl_name = "browser_context_sites_to_clear"; // 30 bytes: hdr(~8) + "table"(5) + 30 > 39!
    let mut pad_len = 350usize;
    let big_tbl_rec = loop {
        let sql = format!("CREATE TABLE {tbl_name}(site TEXT) /* {} */", "x".repeat(pad_len));
        let r = build_sqlite_schema_record(tbl_name, &sql, 1);
        if r.len() > 477 && (39 + ((r.len() - 39) % 508)) > 477 {
            break r;
        }
        pad_len += 1;
    };
    let db_spilled_name = build_512b_db_with_records(
        1,
        &[
            build_sqlite_schema_record(
                "browser_context_sets_version",
                "CREATE TABLE browser_context_sets_version(v INT)",
                1,
            ),
            big_tbl_rec,
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&db_spilled_name);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Chromium First-Party Sets database")
    );

    // 4. Hitting `MAX_BTREE_DEPTH` on a deep left branch must skip that branch rather than
    //    aborting the walk before visiting valid shallow siblings on the right.
    let pg = 512usize;
    let total_pages = 20usize; // page 1 root, pages 2..=18 deep chain (depth 1..17), page 19 leaf
    let mut deep_branch_db = vec![0u8; pg * total_pages];
    init_sqlite_header(&mut deep_branch_db, pg, 1);
    // Page 1: interior page with 1 left cell -> page 2, and right_child -> page 19 (valid leaf).
    deep_branch_db[100] = 0x05;
    deep_branch_db[103..105].copy_from_slice(&1u16.to_be_bytes());
    deep_branch_db[108..112].copy_from_slice(&19u32.to_be_bytes()); // right_child = 19
    deep_branch_db[112..114].copy_from_slice(&400u16.to_be_bytes()); // cell 0 offset = 400
    deep_branch_db[400..404].copy_from_slice(&2u32.to_be_bytes()); // left_child = 2
    for p in 2..=18u32 {
        let off = (p as usize - 1) * pg;
        deep_branch_db[off] = 0x05;
        let next = if p < 18 { p + 1 } else { 20 };
        deep_branch_db[off + 8..off + 12].copy_from_slice(&next.to_be_bytes());
    }
    let leaf_off = (19 - 1) * pg;
    write_leaf_schema_page(
        &mut deep_branch_db[leaf_off..leaf_off + pg],
        0,
        1,
        &[
            ("moz_places", "CREATE TABLE moz_places(id INT)"),
            ("moz_historyvisits", "CREATE TABLE moz_historyvisits(id INT)"),
        ],
    );
    let (_, meta) = resolve_slice_with_metadata(&deep_branch_db);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Mozilla Firefox Places database (places.sqlite)")
    );

    // 5. Fragmented 64 KiB interior page with cell pointers scattered across non-monotonic 4 KiB
    //    slices resolves all child leaf pages cleanly while preserving `schema_complete`.
    let pg64 = 65536usize;
    let mut frag_db = vec![0u8; pg64 * 4];
    init_sqlite_header(&mut frag_db, pg64, 1);
    frag_db[100] = 0x05;
    frag_db[103..105].copy_from_slice(&2u16.to_be_bytes());
    frag_db[108..112].copy_from_slice(&4u32.to_be_bytes()); // right_child = page 4
    // Cell 0 near end of 64 KiB page (offset 60000 -> page 2), cell 1 earlier (offset 8200 -> page 3).
    frag_db[112..114].copy_from_slice(&60000u16.to_be_bytes());
    frag_db[114..116].copy_from_slice(&8200u16.to_be_bytes());
    frag_db[60000..60004].copy_from_slice(&2u32.to_be_bytes());
    frag_db[8200..8204].copy_from_slice(&3u32.to_be_bytes());
    write_leaf_schema_page(
        &mut frag_db[pg64..pg64 * 2],
        0,
        1,
        &[("opm_data", "CREATE TABLE opm_data(k)")],
    );
    write_leaf_schema_page(
        &mut frag_db[pg64 * 2..pg64 * 3],
        0,
        1,
        &[("opm_data_v2", "CREATE TABLE opm_data_v2(k)")],
    );
    write_leaf_schema_page(
        &mut frag_db[pg64 * 3..pg64 * 4],
        0,
        1,
        &[("opm_meta", "CREATE TABLE opm_meta(k)")],
    );
    let (_, meta) = resolve_slice_with_metadata(&frag_db);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Adobe Creative Cloud OOBE policy database")
    );

    // 6. Tier-3 DDL near MAX_SQL_LEN spanning >= 7 overflow pages on a 512-byte page still
    //    resolves (verifying MAX_OVERFLOW_HOPS covers MAX_SQL_LEN even on 512-byte pages).
    let multi_ovf_sql = format!(
        "CREATE TABLE sqlar /* {} */ (name TEXT, mode INT, mtime INT, sz INT, data BLOB)",
        " ".repeat(3500)
    );
    let multi_ovf_rec = build_sqlite_schema_record("sqlar", &multi_ovf_sql, 1);
    let multi_ovf_db = build_512b_db_with_records(1, &[multi_ovf_rec]);
    assert!(multi_ovf_db.len() >= 512 * 8, "expected >= 7 overflow pages");
    let (cts, meta) = resolve_slice_with_metadata(&multi_ovf_db);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(meta.get("subformat").map(String::as_str), Some("SQLite Archive (.sqlar)"));

    // 7. Large schema whose normalized table names exceed 4 KiB still fits in the 16 KiB arena
    //    and resolves anchor tables at the end of the B-tree.
    let long_tables: Vec<(String, String)> = (0..120)
        .map(|i| {
            let name = format!("pl_verbose_telemetry_metric_bucket_table_{i:04}");
            let sql = format!("CREATE TABLE {name}(id INT)");
            (name, sql)
        })
        .chain([
            ("moz_places".to_string(), "CREATE TABLE moz_places(id INT)".to_string()),
            ("moz_historyvisits".to_string(), "CREATE TABLE moz_historyvisits(id INT)".to_string()),
        ])
        .collect();
    let long_refs: Vec<(&str, &str)> =
        long_tables.iter().map(|(n, s)| (n.as_str(), s.as_str())).collect();
    let big_arena_db = build_sqlite_leaf_db(32768, 1, &long_refs);
    let (cts, meta) = resolve_slice_with_metadata(&big_arena_db);
    assert_eq!(cts, vec![ContentType::Sqlite]);
    assert_eq!(
        meta.get("subformat").map(String::as_str),
        Some("Mozilla Firefox Places database (places.sqlite)")
    );
}
