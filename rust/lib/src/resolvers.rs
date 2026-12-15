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

mod magic;
mod metadata;

use std::collections::HashMap;

use anyhow::Result;

use crate::{ContentType, Input};

const PREFIX_LIMIT: usize = 4096;

/// Returns the content types and metadata of a file without false positives.
pub(crate) fn identify_with_metadata(
    file: &mut Input,
) -> Result<(Vec<ContentType>, HashMap<String, String>)> {
    let content_types = identify(file)?;
    let mut metadata = HashMap::new();
    if let Some(&content_type) = content_types.first() {
        let mut subformat = magic::take_subformat(content_type);
        if content_type == ContentType::Sqlite && subformat.is_none() {
            subformat = magic::sqlite_schema_subformat(file);
        }
        metadata::populate(content_type, subformat, &mut metadata);
    }
    Ok((content_types, metadata))
}

/// Returns the content types of a file without false positives.
///
/// The returned list may have false negatives (the file should have a content type that's not
/// returned). In particular, the list may be empty, in which case the model will also try to
/// identify the file.
pub(crate) fn identify(file: &mut Input) -> Result<Vec<ContentType>> {
    magic::clear_subformat();
    let size = file.length();
    if size == 0 {
        return Ok(Vec::new());
    }
    let mut prefix_len = file.ensure_prefix(PREFIX_LIMIT)?;
    if size > prefix_len as u64 {
        let p = file.prefix(prefix_len);
        if p.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1")
            || (p.starts_with(b"{") && !p.starts_with(b"{\\rt"))
            || (size >= 0x8006 && p.starts_with(b"\0\0\0\0"))
            || (p.len() >= 10
                && p[2] <= 1
                && p[3] == 0
                && p[4..8] == [0x00, 0x80, 0x00, 0x00]
                && p[8] == 0x78
                && u16::from_be_bytes([p[8], p[9]]).is_multiple_of(31))
        {
            prefix_len = file.ensure_prefix(65536)?;
        }
    }
    let mut tail_len = if (magic::wants_tail(file.prefix(prefix_len))
        || file.prefix(prefix_len).starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1")
        || file.prefix(prefix_len).starts_with(b"MZ")
        || file.prefix(prefix_len).starts_with(b"ZM")
        || file.prefix(prefix_len).starts_with(b"ORC")
        || file.prefix(prefix_len).starts_with(b"#!"))
        && size > prefix_len as u64
    {
        file.ensure_suffix(size.min(magic::ZIP_TAIL_BYTES as u64) as usize)?
    } else if (file.prefix(prefix_len).starts_with(b"PATCH")
        || file.prefix(prefix_len).starts_with(b"IPS32"))
        && size > prefix_len as u64
    {
        file.ensure_suffix(size.min(2048) as usize)?
    } else {
        0
    };
    if tail_len > 0
        && let Some(start) = magic::directory_start(file.suffix(tail_len), size)
    {
        tail_len = file.ensure_suffix((size - start) as usize)?;
    }
    let prefix = file.prefix(prefix_len);
    let tail = if tail_len > 0 {
        Some(file.suffix(tail_len))
    } else if size <= prefix_len as u64 {
        Some(prefix)
    } else {
        None
    };
    let ctx = magic::Ctx { prefix, size, tail, path: file.path() };
    if let Some(content_type) = magic::identify(&ctx) {
        return Ok(vec![content_type]);
    }
    if size > prefix_len as u64 && size >= 0x8006 {
        prefix_len = file.ensure_prefix(65536)?;
        let prefix = file.prefix(prefix_len);
        if let Some(ct) = magic::iso(prefix, size) {
            return Ok(vec![ct]);
        }
    }
    if tail_len == 0 && size > prefix_len as u64 {
        let footer_len = file.ensure_suffix(size.min(512) as usize)?;
        let prefix = file.prefix(prefix_len);
        let tail = Some(file.suffix(footer_len));
        if let Some(ct) = magic::dmg_koly(size, tail)
            .or_else(|| magic::leveldb(prefix, size, tail))
            .or_else(|| magic::rocksdb(prefix, size, tail))
            .or_else(|| magic::tga(prefix, size, tail))
        {
            return Ok(vec![ct]);
        }
    }
    Ok(Vec::new())
}

/// List of content types for which the resolvers have no false negatives.
///
/// If the resolvers don't return a match for a given file, and the model returns a content type
/// from this list, then that content type will be vetoed and "txt" or "unknown" will be used (based
/// on "is_text" from the content type that was vetoed).
#[cfg_attr(not(test), allow(dead_code))] // cannot use cfg(test) because of sync_kb.py
pub(crate) const VETOS: &[ContentType] = &[
    ContentType::_3dsm,
    ContentType::_3dsx,
    ContentType::_3gp,
    ContentType::Ace,
    ContentType::Ani,
    ContentType::Applebplist,
    ContentType::Appledouble,
    ContentType::Applesingle,
    ContentType::Arrow,
    ContentType::Au,
    ContentType::Avi,
    ContentType::Avif,
    ContentType::Avro,
    ContentType::Bam,
    ContentType::Beam,
    ContentType::Blend,
    ContentType::Bpg,
    ContentType::Bzip,
    ContentType::Collada,
    ContentType::Cram,
    ContentType::Cubin,
    ContentType::Dex,
    ContentType::Dicom,
    ContentType::Dsstore,
    ContentType::Duckdb,
    ContentType::Dwg,
    ContentType::Ese,
    ContentType::Fbx,
    ContentType::Fits,
    ContentType::Flv,
    ContentType::Geopackage,
    ContentType::Gguf,
    ContentType::Gltf,
    ContentType::Gpx,
    ContentType::Grib,
    ContentType::Gzip,
    ContentType::Hdf4,
    ContentType::Heif,
    ContentType::Hve,
    ContentType::Icc,
    ContentType::Icns,
    ContentType::Javabytecode,
    ContentType::Jng,
    ContentType::Keras,
    ContentType::Kml,
    ContentType::Lha,
    ContentType::LlvmBitcode,
    ContentType::Lnk,
    ContentType::Lrz,
    ContentType::Luabytecode,
    ContentType::Lz,
    ContentType::Lz4,
    ContentType::Mat,
    ContentType::Midi,
    ContentType::Minidump,
    ContentType::Mkv,
    ContentType::Mpegts,
    ContentType::Npy,
    ContentType::Nrrd,
    ContentType::One,
    ContentType::Osm,
    ContentType::Palmos,
    ContentType::Parquet,
    ContentType::Pbm,
    ContentType::Pcapng,
    ContentType::Pgp,
    ContentType::Ply,
    ContentType::Png,
    ContentType::PostgresDump,
    ContentType::Psd,
    ContentType::Qgis,
    ContentType::Qoi,
    ContentType::Rar,
    ContentType::RedisRdb,
    ContentType::Rzip,
    ContentType::Safetensors,
    ContentType::Sas,
    ContentType::Sevenzip,
    ContentType::Shapefile,
    ContentType::Sketchup,
    ContentType::Spirv,
    ContentType::Spss,
    ContentType::Squashfs,
    ContentType::Step,
    ContentType::Swf,
    ContentType::Uf2,
    ContentType::Vhd,
    ContentType::Vib,
    ContentType::Visio,
    ContentType::Wad,
    ContentType::Wasm,
    ContentType::Wav,
    ContentType::Webm,
    ContentType::Woff,
    ContentType::Woff2,
    ContentType::Xar,
    ContentType::Xcf,
    ContentType::Xcoff,
    ContentType::Zst,
];

#[cfg(test)]
mod tests {
    mod corpus;
    mod dataset;
    mod regressions;
    mod segy;
    mod sqlite;

    use std::collections::HashSet;

    use super::*;

    fn resolve_slice(bytes: &[u8]) -> Vec<ContentType> {
        let mut input = Input::from_slice(bytes);
        identify(&mut input).unwrap()
    }

    fn resolve_slice_with_metadata(bytes: &[u8]) -> (Vec<ContentType>, HashMap<String, String>) {
        let mut input = Input::from_slice(bytes);
        identify_with_metadata(&mut input).unwrap()
    }

    #[test]
    fn vetos_are_distinct_and_complete() {
        let resolvers_vetos: HashSet<ContentType> = VETOS.iter().copied().collect();
        assert_eq!(VETOS.len(), 99);
        assert_eq!(resolvers_vetos.len(), VETOS.len());
        assert!(VETOS.is_sorted_by_key(|ct| ct.info().label), "VETOS must be sorted by label");
    }

    #[test]
    fn resolvers_identify_basic_corpus() {
        let root = std::path::Path::new("../../tests_data/basic");
        let mut dirs: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        let mut matched = 0usize;
        for dir in dirs {
            let expected = dir.file_name().unwrap().to_str().unwrap();
            let mut entries: Vec<_> =
                std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
            entries.sort();
            for path in entries {
                if !path.is_file() {
                    continue;
                }
                let mut input =
                    Input::from_file(std::fs::File::open(&path).unwrap()).unwrap().with_path(&path);
                let got = identify(&mut input).unwrap();
                if let [ct] = got[..] {
                    assert_eq!(ct.info().label, expected, "mismatch on {}", path.display());
                    matched += 1;
                } else {
                    assert!(got.is_empty(), "multiple matches on {}", path.display());
                }
            }
        }
        assert_eq!(matched, 40);
    }

    #[test]
    fn resolvers_identify_fixtures() {
        let root = std::path::Path::new("../../tests_data/resolvers/fixtures");
        let mut dirs: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        let mut matched_primary = 0usize;
        let mut matched_subformats = 0usize;
        for dir in dirs {
            let mut entries: Vec<_> =
                std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
            entries.sort();
            for path in entries {
                if !path.is_file() {
                    continue;
                }
                let rel = path.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
                let expected = if let Ok(idx) =
                    SUBFORMAT_FIXTURES.binary_search_by_key(&rel.as_str(), |c| c.0)
                {
                    matched_subformats += 1;
                    SUBFORMAT_FIXTURES[idx].1.info().label
                } else {
                    matched_primary += 1;
                    let stem = path.file_stem().unwrap().to_str().unwrap();
                    stem.strip_prefix('!').unwrap_or(stem)
                };
                let mut input =
                    Input::from_file(std::fs::File::open(&path).unwrap()).unwrap().with_path(&path);
                let got = identify(&mut input).unwrap();
                assert_eq!(got.len(), 1, "expected 1 match on {}, got {got:?}", path.display());
                assert_eq!(got[0].info().label, expected, "mismatch on {}", path.display());
                let mut pathless = Input::from_file(std::fs::File::open(&path).unwrap()).unwrap();
                assert_eq!(
                    identify(&mut pathless).unwrap(),
                    got,
                    "pathless mismatch on {}",
                    path.display()
                );
            }
        }
        assert_eq!(matched_primary, 2037);
        assert_eq!(matched_subformats, SUBFORMAT_FIXTURES.len());
    }

    #[test]
    fn resolvers_populate_standard_metadata() {
        let png = std::fs::File::open("../../tests_data/resolvers/fixtures/image/png.png").unwrap();
        let mut input = Input::from_file(png).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::Png]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PNG"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/11"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000153"));

        let pdf =
            std::fs::File::open("../../tests_data/resolvers/fixtures/document/pdf.pdf").unwrap();
        let mut input = Input::from_file(pdf).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::Pdf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PDF 1.3"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/17"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000316"));

        // Non-matching inputs return empty metadata and do not leak prior subformat state.
        let (cts, meta) = resolve_slice_with_metadata(b"plain text without any file signature");
        assert!(cts.is_empty());
        assert!(meta.is_empty());
    }

    #[test]
    fn resolvers_fixtures_metadata_are_well_formed() {
        let root = std::path::Path::new("../../tests_data/resolvers/fixtures");
        let mut dirs: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        let mut with_puid = 0usize;
        let mut with_fdd = 0usize;
        let mut with_sub = 0usize;
        for dir in dirs {
            let mut entries: Vec<_> =
                std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
            entries.sort();
            for path in entries {
                if !path.is_file() {
                    continue;
                }
                let mut input = Input::from_file(std::fs::File::open(&path).unwrap()).unwrap();
                let (cts, meta) = identify_with_metadata(&mut input).unwrap();
                assert_eq!(cts.len(), 1, "expected 1 match on {}", path.display());
                for (k, v) in &meta {
                    assert!(
                        matches!(k.as_str(), "subformat" | "pronom_puid" | "loc_fdd"),
                        "unexpected metadata key {k:?} on {}",
                        path.display()
                    );
                    assert!(!v.is_empty(), "empty metadata value for {k:?} on {}", path.display());
                }
                if let Some(puid) = meta.get("pronom_puid") {
                    let rest = puid
                        .strip_prefix("fmt/")
                        .or_else(|| puid.strip_prefix("x-fmt/"))
                        .unwrap_or_else(|| panic!("invalid PUID {puid:?} on {}", path.display()));
                    assert!(
                        !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()),
                        "invalid PUID digits {puid:?} on {}",
                        path.display()
                    );
                    with_puid += 1;
                }
                if let Some(fdd) = meta.get("loc_fdd") {
                    let rest = fdd
                        .strip_prefix("fdd")
                        .unwrap_or_else(|| panic!("invalid FDD {fdd:?} on {}", path.display()));
                    assert!(
                        rest.len() == 6 && rest.bytes().all(|b| b.is_ascii_digit()),
                        "invalid FDD digits {fdd:?} on {}",
                        path.display()
                    );
                    with_fdd += 1;
                }
                if meta.contains_key("subformat") {
                    with_sub += 1;
                }
            }
        }
        assert!(with_puid >= 150, "expected broad PUID coverage, got {with_puid}");
        assert!(with_fdd >= 90, "expected broad FDD coverage, got {with_fdd}");
        assert!(with_sub >= 100, "expected broad subformat coverage, got {with_sub}");
    }

    #[test]
    fn resolvers_populate_subformat_overrides() {
        // GIF87a vs GIF89a
        let mut gif87a = *b"GIF87a\x01\x00\x01\x00\x00\x00\x00;";
        let (cts, meta) = resolve_slice_with_metadata(&gif87a);
        assert_eq!(cts, vec![ContentType::Gif]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("GIF 87a"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/3"));
        assert_eq!(meta.get("loc_fdd"), None);

        gif87a[3..6].copy_from_slice(b"89a");
        let (cts, meta) = resolve_slice_with_metadata(&gif87a);
        assert_eq!(cts, vec![ContentType::Gif]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("GIF 89a"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/4"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000133"));

        // PDF 1.4, 1.7, 2.0, and minimal header
        let (cts, meta) = resolve_slice_with_metadata(b"%PDF-1.4\n");
        assert_eq!(cts, vec![ContentType::Pdf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PDF 1.4"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/18"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000122"));

        let (cts, meta) = resolve_slice_with_metadata(b"%PDF-2.0\n");
        assert_eq!(cts, vec![ContentType::Pdf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PDF 2.0"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1129"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000474"));

        let (cts, meta) = resolve_slice_with_metadata(b"%PDF\n1 0 obj<<>>endobj\n");
        assert_eq!(cts, vec![ContentType::Pdf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PDF (non-standard header)"));
        assert_eq!(meta.get("pronom_puid"), None);
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000030"));

        // PE32 vs tiny collapsed MZPE
        let (cts, meta) = resolve_slice_with_metadata(&build_pe32(0x0102, 0x1000));
        assert_eq!(cts, vec![ContentType::Pebin]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PE32 console executable"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/899"));

        let mut mzpe = vec![0u8; 97];
        mzpe[..6].copy_from_slice(b"MZPE\0\0");
        mzpe[6..8].copy_from_slice(&0x014Cu16.to_le_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&mzpe);
        assert_eq!(cts, vec![ContentType::Pebin]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("PE (tiny, header at offset 2)")
        );
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/411"));

        // TIFF vs BigTIFF
        let mut tiff = vec![0u8; 32];
        tiff[..8].copy_from_slice(b"II\x2A\x00\x08\x00\x00\x00");
        let (cts, meta) = resolve_slice_with_metadata(&tiff);
        assert_eq!(cts, vec![ContentType::Tiff]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("TIFF (little-endian)"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/353"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000022"));

        let mut bigtiff = vec![0u8; 32];
        bigtiff[..16].copy_from_slice(&[
            b'I', b'I', 0x2B, 0x00, 0x08, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ]);
        let (cts, meta) = resolve_slice_with_metadata(&bigtiff);
        assert_eq!(cts, vec![ContentType::Tiff]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("BigTIFF (little-endian)"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1917"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000328"));

        // DOCX vs DOCM
        let docx = archive(
            &[
                stored(
                    b"[Content_Types].xml",
                    b"<Types>application/vnd.openxmlformats-officedocument.wordprocessingml.\
                      document.main+xml</Types>",
                ),
                stored(b"word/document.xml", b"<w:document/>"),
            ],
            b"",
        );
        let (cts, meta) = resolve_slice_with_metadata(&docx);
        assert_eq!(cts, vec![ContentType::Docx]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Word Open XML document (.docx)")
        );
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/412"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000397"));

        let docm = archive(
            &[
                stored(
                    b"[Content_Types].xml",
                    b"<Types>application/vnd.ms-word.document.macroEnabled.main+xml</Types>",
                ),
                stored(b"word/document.xml", b"<w:document/>"),
            ],
            b"",
        );
        let (cts, meta) = resolve_slice_with_metadata(&docm);
        assert_eq!(cts, vec![ContentType::Docx]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Word Open XML macro-enabled document (.docm)")
        );
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/523"));
        assert_eq!(meta.get("loc_fdd"), None);

        // Stata 117 vs 118
        let (cts, meta) = resolve_slice_with_metadata(
            b"<stata_dta><header><release>117</release><byteorder>LSF</byteorder>",
        );
        assert_eq!(cts, vec![ContentType::Stata]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Stata DTA 117 (little-endian)")
        );
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1036"));
        assert_eq!(meta.get("loc_fdd"), None);

        let (cts, meta) = resolve_slice_with_metadata(
            b"<stata_dta><header><release>118</release><byteorder>MSF</byteorder>",
        );
        assert_eq!(cts, vec![ContentType::Stata]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("Stata DTA 118 (big-endian)"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1037"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000471"));

        // NetCDF-3 classic vs 64-bit
        let mut nc = vec![0u8; 32];
        nc[..4].copy_from_slice(b"CDF\x01");
        let (cts, meta) = resolve_slice_with_metadata(&nc);
        assert_eq!(cts, vec![ContentType::Netcdf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("NetCDF-3 classic"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/282"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000330"));

        nc[3] = 2;
        let (cts, meta) = resolve_slice_with_metadata(&nc);
        assert_eq!(cts, vec![ContentType::Netcdf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("NetCDF-3 64-bit offset"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/283"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000330"));

        // ISO 9660 vs High Sierra
        let mut iso = vec![0u8; 0x8020];
        iso[0x8000..0x8006].copy_from_slice(b"\x01CD001");
        let (cts, meta) = resolve_slice_with_metadata(&iso);
        assert_eq!(cts, vec![ContentType::Iso]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("ISO 9660"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/468"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000348"));

        iso[0x8000..0x8006].fill(0);
        iso[0x8008..0x800E].copy_from_slice(b"\x01CDROM");
        let (cts, meta) = resolve_slice_with_metadata(&iso);
        assert_eq!(cts, vec![ContentType::Iso]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("High Sierra"));
        assert_eq!(meta.get("pronom_puid"), None);
        assert_eq!(meta.get("loc_fdd"), None);

        // GeoPackage 1.0 vs 1.2+
        let mut gpkg = vec![0u8; 100];
        gpkg[..16].copy_from_slice(b"SQLite format 3\0");
        gpkg[68..72].copy_from_slice(b"GP10");
        let (cts, meta) = resolve_slice_with_metadata(&gpkg);
        assert_eq!(cts, vec![ContentType::Geopackage]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("GeoPackage 1.0"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1700"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000419"));

        gpkg[68..72].copy_from_slice(b"GPKG");
        let (cts, meta) = resolve_slice_with_metadata(&gpkg);
        assert_eq!(cts, vec![ContentType::Geopackage]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("GeoPackage 1.2+"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1700"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000520"));

        // GGUF v1 / v2 / v3
        let mut gguf = vec![0u8; 24];
        gguf[..4].copy_from_slice(b"GGUF");
        for (ver, puid) in [(1u32, "fmt/2096"), (2, "fmt/2097"), (3, "fmt/2098")] {
            gguf[4..8].copy_from_slice(&ver.to_le_bytes());
            let (cts, meta) = resolve_slice_with_metadata(&gguf);
            assert_eq!(cts, vec![ContentType::Gguf]);
            assert_eq!(meta.get("pronom_puid").map(String::as_str), Some(puid));
            assert_eq!(meta.get("loc_fdd"), None);
        }

        // ASPRS LAS 1.2 vs 1.4
        let mut las = vec![0u8; 227];
        las[..4].copy_from_slice(b"LASF");
        las[24] = 1;
        las[25] = 2;
        let (cts, meta) = resolve_slice_with_metadata(&las);
        assert_eq!(cts, vec![ContentType::Las]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("ASPRS LAS 1.2"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/370"));
        assert_eq!(meta.get("loc_fdd"), None);

        las[25] = 4;
        let (cts, meta) = resolve_slice_with_metadata(&las);
        assert_eq!(cts, vec![ContentType::Las]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("ASPRS LAS 1.4"));
        assert_eq!(meta.get("pronom_puid"), None);
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000418"));
    }

    type SubformatFixture =
        (&'static str, ContentType, &'static str, Option<&'static str>, Option<&'static str>);

    /// Subformat fixtures stored alongside primary `<label>.<ext>` samples under
    /// `tests_data/resolvers/fixtures/` (sorted by relative path; `!` marks spec-synthesized
    /// fixtures, see `tests_data/README.md`).
    const SUBFORMAT_FIXTURES: &[SubformatFixture] = &[
        ("_ar/!ar_bsd_symdef.a", ContentType::Ar, "Unix ar (BSD/macOS symbol table)", None, None),
        (
            "_ar/!ar_gnu_longnames.a",
            ContentType::Ar,
            "Unix ar (GNU long filename table)",
            None,
            None,
        ),
        (
            "_ar/!ar_gnu_sym64.a",
            ContentType::Ar,
            "Unix ar (GNU/SVR4 64-bit symbol table)",
            None,
            None,
        ),
        ("_ar/ar_bsd_ext.a", ContentType::Ar, "Unix ar (BSD extended filename)", None, None),
        ("_ar/ar_gnu_symtab.a", ContentType::Ar, "Unix ar (GNU/SVR4 symbol table)", None, None),
        (
            "_elf/!elf32_be_rel.o",
            ContentType::Elf,
            "ELF 32-bit relocatable object (big-endian)",
            Some("fmt/689"),
            None,
        ),
        (
            "_elf/!elf32_le_exec.elf",
            ContentType::Elf,
            "ELF 32-bit executable (little-endian)",
            Some("fmt/688"),
            None,
        ),
        (
            "_elf/!elf64_be_exec.elf",
            ContentType::Elf,
            "ELF 64-bit executable (big-endian)",
            Some("fmt/691"),
            None,
        ),
        (
            "_elf/!elf64_le_core.core",
            ContentType::Elf,
            "ELF 64-bit core dump (little-endian)",
            Some("fmt/690"),
            None,
        ),
        (
            "_elf/!elf64_le_exec.elf",
            ContentType::Elf,
            "ELF 64-bit executable (little-endian)",
            Some("fmt/690"),
            None,
        ),
        (
            "_elf/elf64_le_dyn.elf",
            ContentType::Elf,
            "ELF 64-bit shared object (little-endian)",
            Some("fmt/690"),
            None,
        ),
        (
            "_elf/elf64_le_rel.o",
            ContentType::Elf,
            "ELF 64-bit relocatable object (little-endian)",
            Some("fmt/690"),
            None,
        ),
        ("_isobmff/!3gp_r6.3gp", ContentType::_3gp, "3GPP Release 6", Some("fmt/357"), None),
        (
            "_isobmff/!mp4_avc1.mp4",
            ContentType::Mp4,
            "MP4 AVC (avc1)",
            Some("fmt/199"),
            Some("fdd000137"),
        ),
        (
            "_isobmff/!mp4_dash.mp4",
            ContentType::Mp4,
            "MPEG-DASH media segment",
            Some("fmt/199"),
            Some("fdd000155"),
        ),
        (
            "_isobmff/!mp4_f4v.f4v",
            ContentType::Mp4,
            "Adobe Flash Video (.f4v)",
            Some("fmt/199"),
            Some("fdd000155"),
        ),
        (
            "_isobmff/!mp4_m4a.m4a",
            ContentType::Mp4,
            "Apple M4A audio (.m4a)",
            Some("fmt/2094"),
            None,
        ),
        (
            "_isobmff/!mp4_m4v.m4v",
            ContentType::Mp4,
            "Apple M4V video (.m4v)",
            Some("fmt/199"),
            Some("fdd000155"),
        ),
        (
            "_isobmff/!mp4_mp41.mp4",
            ContentType::Mp4,
            "MP4 v1 (mp41)",
            Some("fmt/199"),
            Some("fdd000037"),
        ),
        (
            "_isobmff/!mp4_mp42.mp4",
            ContentType::Mp4,
            "MP4 v2 (mp42)",
            Some("fmt/199"),
            Some("fdd000155"),
        ),
        ("_isobmff/3gp_r4.3gp", ContentType::_3gp, "3GPP Release 4", Some("fmt/357"), None),
        (
            "_isobmff/heif_heic.heic",
            ContentType::Heif,
            "HEIC image (heic)",
            Some("fmt/1101"),
            Some("fdd000526"),
        ),
        (
            "_isobmff/heif_hevc.heic",
            ContentType::Heif,
            "HEVC image sequence (hevc)",
            Some("fmt/1101"),
            Some("fdd000525"),
        ),
        (
            "_macho/!macho32_be_exec.macho",
            ContentType::Macho,
            "Mach-O 32-bit executable (big-endian)",
            Some("fmt/692"),
            None,
        ),
        (
            "_macho/!macho64_le_dsym.dsym",
            ContentType::Macho,
            "Mach-O 64-bit dSYM (little-endian)",
            Some("fmt/693"),
            None,
        ),
        (
            "_macho/!macho64_le_object.o",
            ContentType::Macho,
            "Mach-O 64-bit relocatable object (little-endian)",
            Some("fmt/693"),
            None,
        ),
        (
            "_macho/macho64_le_bundle.bundle",
            ContentType::Macho,
            "Mach-O 64-bit bundle (little-endian)",
            Some("fmt/693"),
            None,
        ),
        (
            "_macho/macho64_le_dylib.dylib",
            ContentType::Macho,
            "Mach-O 64-bit dynamic library (little-endian)",
            Some("fmt/693"),
            None,
        ),
        (
            "_macho/macho64_le_exec.macho",
            ContentType::Macho,
            "Mach-O 64-bit executable (little-endian)",
            Some("fmt/693"),
            None,
        ),
        ("_ogg/!ogg_dirac.ogv", ContentType::Ogg, "Ogg Dirac", Some("fmt/944"), Some("fdd000026")),
        ("_ogg/!ogg_flac.oga", ContentType::Ogg, "Ogg FLAC", Some("fmt/947"), Some("fdd000227")),
        ("_ogg/!ogg_kate.ogx", ContentType::Ogg, "Ogg Kate", Some("fmt/944"), Some("fdd000026")),
        ("_ogg/!ogg_opus.opus", ContentType::Ogg, "Ogg Opus", Some("fmt/946"), None),
        (
            "_ogg/!ogg_skeleton.ogx",
            ContentType::Ogg,
            "Ogg Skeleton",
            Some("fmt/944"),
            Some("fdd000026"),
        ),
        ("_ogg/!ogg_speex.spx", ContentType::Ogg, "Ogg Speex", Some("fmt/948"), Some("fdd000260")),
        ("_ogg/!ogg_theora.ogv", ContentType::Ogg, "Ogg Theora", Some("fmt/945"), None),
        ("_ogg/ogg_vorbis.ogg", ContentType::Ogg, "Ogg Vorbis", Some("fmt/203"), Some("fdd000117")),
        ("_pe/!pe32_native.sys", ContentType::Pebin, "PE32 native image", Some("fmt/899"), None),
        (
            "_pe/!pe32_plus_console.exe",
            ContentType::Pebin,
            "PE32+ console executable",
            Some("fmt/900"),
            None,
        ),
        (
            "_pe/!pe32_plus_efi_app.efi",
            ContentType::Pebin,
            "PE32+ EFI application",
            Some("fmt/900"),
            None,
        ),
        (
            "_pe/!pe32_plus_efi_runtime.efi",
            ContentType::Pebin,
            "PE32+ EFI runtime driver",
            Some("fmt/900"),
            None,
        ),
        (
            "_pe/!pe32_plus_native.sys",
            ContentType::Pebin,
            "PE32+ native image",
            Some("fmt/900"),
            None,
        ),
        (
            "_pe/pe32_console.exe",
            ContentType::Pebin,
            "PE32 console executable",
            Some("fmt/899"),
            None,
        ),
        ("_pe/pe32_dll.dll", ContentType::Pebin, "PE32 DLL", Some("fmt/899"), None),
        ("_pe/pe32_gui.exe", ContentType::Pebin, "PE32 GUI executable", Some("fmt/899"), None),
        ("_pe/pe32_plus_dll.dll", ContentType::Pebin, "PE32+ DLL", Some("fmt/900"), None),
        (
            "_pe/pe32_plus_gui.exe",
            ContentType::Pebin,
            "PE32+ GUI executable",
            Some("fmt/900"),
            None,
        ),
        (
            "_riff/!wav_bwf_v1.wav",
            ContentType::Wav,
            "Broadcast WAVE (BWF v1)",
            Some("fmt/2"),
            Some("fdd000356"),
        ),
        (
            "_riff/!wav_bwf_v2.wav",
            ContentType::Wav,
            "Broadcast WAVE (BWF v2)",
            Some("fmt/527"),
            Some("fdd000357"),
        ),
        (
            "_riff/!wav_extensible.wav",
            ContentType::Wav,
            "RIFF WAVE (Extensible)",
            Some("fmt/143"),
            Some("fdd000001"),
        ),
        (
            "_riff/!wav_ima_adpcm.wav",
            ContentType::Wav,
            "RIFF WAVE (IMA ADPCM)",
            Some("fmt/6"),
            Some("fdd000001"),
        ),
        (
            "_riff/!wav_mp3.wav",
            ContentType::Wav,
            "RIFF WAVE (MP3)",
            Some("fmt/6"),
            Some("fdd000001"),
        ),
        (
            "_riff/!wav_ms_adpcm.wav",
            ContentType::Wav,
            "RIFF WAVE (Microsoft ADPCM)",
            Some("fmt/6"),
            Some("fdd000001"),
        ),
        ("_riff/!wav_rifx_pcm.wav", ContentType::Wav, "RIFX WAVE (PCM, big-endian)", None, None),
        (
            "_riff/wav_alaw.wav",
            ContentType::Wav,
            "RIFF WAVE (A-Law)",
            Some("fmt/6"),
            Some("fdd000001"),
        ),
        ("_riff/wav_bwf_v0.wav", ContentType::Wav, "Broadcast WAVE (BWF v0)", Some("fmt/1"), None),
        (
            "_riff/wav_ieee_float.wav",
            ContentType::Wav,
            "RIFF WAVE (IEEE float)",
            Some("fmt/6"),
            Some("fdd000001"),
        ),
        (
            "_riff/wav_mulaw.wav",
            ContentType::Wav,
            "RIFF WAVE (mu-Law)",
            Some("fmt/6"),
            Some("fdd000001"),
        ),
        (
            "_riff/wav_pcm.wav",
            ContentType::Wav,
            "RIFF WAVE (PCM)",
            Some("fmt/141"),
            Some("fdd000002"),
        ),
        (
            "_sqlite/!android_keystore.sqlite",
            ContentType::Sqlite,
            "Android Keystore 2.0 database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!bindiff_workspace.BinDiffWorkspace",
            ContentType::Sqlite,
            "BinDiff Workspace database (.BinDiffWorkspace)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!debuginfod_db.sqlite",
            ContentType::Sqlite,
            "GNU elfutils debuginfod index",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!fossil_bundle.sqlite",
            ContentType::Sqlite,
            "Fossil SCM bundle",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!fossil_global_cfg.sqlite",
            ContentType::Sqlite,
            "Fossil SCM global configuration",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!heimdal_krb5.sqlite",
            ContentType::Sqlite,
            "Heimdal Kerberos 5 credential cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!kyua_results.sqlite",
            ContentType::Sqlite,
            "BSD Kyua test results database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!linux_perf_db.sqlite",
            ContentType::Sqlite,
            "Linux perf trace export database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!makemandb.sqlite",
            ContentType::Sqlite,
            "BSD makemandb manual page index",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!matrix_rust_sdk.sqlite",
            ContentType::Sqlite,
            "Matrix Rust SDK crypto store",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        ("_sqlite/!mbtiles_schema.mbtiles", ContentType::Mbtiles, "MBTiles (schema)", None, None),
        (
            "_sqlite/!nix_fetcher_cache.sqlite",
            ContentType::Sqlite,
            "Nix fetcher cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!nix_store.sqlite",
            ContentType::Sqlite,
            "Nix / GNU Guix store database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!python_lockfile.sqlite",
            ContentType::Sqlite,
            "Python lockfile.sqlitelockfile database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!signal_desktop.sqlite",
            ContentType::Sqlite,
            "Signal Desktop database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!sqlar.sqlar",
            ContentType::Sqlite,
            "SQLite Archive (.sqlar)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!tensorboard_db.sqlite",
            ContentType::Sqlite,
            "TensorFlow / TensorBoard summary database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/!texnicard_db.sqlite",
            ContentType::Sqlite,
            "TeXnicard card database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/acorn_image.acorn",
            ContentType::Sqlite,
            "Acorn image (.acorn)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/activepresenter.sqlite",
            ContentType::Sqlite,
            "ActivePresenter project (.approj)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_acrobat_sync.sqlite",
            ContentType::Sqlite,
            "Adobe Acrobat Cloud Synchronizer database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_cc_datatable.sqlite",
            ContentType::Sqlite,
            "Adobe Acrobat Creative Cloud cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_cc_pcd_master.sqlite",
            ContentType::Sqlite,
            "Adobe Creative Cloud PCD master database (pcd.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_cc_pim.sqlite",
            ContentType::Sqlite,
            "Adobe Creative Cloud package manager database (pim.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_crcommon.sqlite",
            ContentType::Sqlite,
            "Adobe Acrobat CRCommon cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_lightroom.sqlite",
            ContentType::Sqlite,
            "Adobe Lightroom catalog (.lrcat)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_lightroom_temp.sqlite",
            ContentType::Sqlite,
            "Adobe Lightroom temporary import catalog",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_media_db.sqlite",
            ContentType::Sqlite,
            "Adobe Creative Suite / Creative Cloud Installer Media database (Media_db.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_muse.muse",
            ContentType::Sqlite,
            "Adobe Muse project (.muse)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_opm_db.sqlite",
            ContentType::Sqlite,
            "Adobe Creative Cloud OOBE policy database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_pcd_cache.sqlite",
            ContentType::Sqlite,
            "Adobe Creative Cloud PCD licensing cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_reader_msgs.sqlite",
            ContentType::Sqlite,
            "Adobe Acrobat Reader messaging cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/adobe_shared_data_events.sqlite",
            ContentType::Sqlite,
            "Adobe Creative Cloud SharedDataEvents",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/airflow_db.sqlite",
            ContentType::Sqlite,
            "Apache Airflow metadata database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/amd_dxcache.dxcache",
            ContentType::Sqlite,
            "AMD DirectX shader cache (.dxcache)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_accounts.sqlite",
            ContentType::Sqlite,
            "Android AccountManager database (accounts.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_airguard.sqlite",
            ContentType::Sqlite,
            "AirGuard AirTag tracker detection database (attd_db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_burner.sqlite",
            ContentType::Sqlite,
            "Burner Android communication database (burners.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_calendar.sqlite",
            ContentType::Sqlite,
            "Android CalendarProvider database (calendar.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_contacts.sqlite",
            ContentType::Sqlite,
            "Android Contacts Provider database (contacts2.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_digital_wellbeing.sqlite",
            ContentType::Sqlite,
            "Android Digital Wellbeing usage database (app_usage)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_downloads.sqlite",
            ContentType::Sqlite,
            "Android DownloadProvider database (downloads.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_media.sqlite",
            ContentType::Sqlite,
            "Android MediaProvider database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_mmssms.sqlite",
            ContentType::Sqlite,
            "Android Telephony MMS/SMS database (mmssms.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_room.sqlite",
            ContentType::Sqlite,
            "Android Jetpack Room database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_settings.sqlite",
            ContentType::Sqlite,
            "Android SettingsProvider database (settings.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_simplestorage.sqlite",
            ContentType::Sqlite,
            "Android System Intelligence launch database (SimpleStorage)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_telephony.sqlite",
            ContentType::Sqlite,
            "Android Telephony Carriers database (telephony.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_turbo_battery.sqlite",
            ContentType::Sqlite,
            "Android Device Health Services battery database (turbo.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_tv.sqlite",
            ContentType::Sqlite,
            "Android TvProvider database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_twitter.sqlite",
            ContentType::Sqlite,
            "Twitter / X Android database (twitter.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_viber.sqlite",
            ContentType::Sqlite,
            "Viber Messenger Android database (viber_data)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_webview_cache.sqlite",
            ContentType::Sqlite,
            "Android WebView HTTP Cache (webviewCache.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_webview_creds.sqlite",
            ContentType::Sqlite,
            "Android WebView Credentials database (webview.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/android_workmanager.sqlite",
            ContentType::Sqlite,
            "AndroidX WorkManager database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/angr_db.adb",
            ContentType::Sqlite,
            "angr binary analysis database (.adb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/anki_1_deck.sqlite",
            ContentType::Sqlite,
            "Anki 1.x flashcard deck (.anki)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/anki_2_deck.sqlite",
            ContentType::Sqlite,
            "Anki flashcard deck (.anki2)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/antigravity_cli_session.sqlite",
            ContentType::Sqlite,
            "Google Antigravity CLI session database (session.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_accounts3.sqlite",
            ContentType::Sqlite,
            "Apple Accounts3 CoreData database (Accounts3.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_addressbook.sqlite",
            ContentType::Sqlite,
            "Apple AddressBook database (AddressBook.sqlitedb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_aps_db.sqlite",
            ContentType::Sqlite,
            "Apple Push Notification Service database (aps.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_calendar.sqlite",
            ContentType::Sqlite,
            "Apple Calendar database (Calendar.sqlitedb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_call_history.sqlite",
            ContentType::Sqlite,
            "Apple iOS Call History database (CallHistory.storedata)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_cfurlcache.sqlite",
            ContentType::Sqlite,
            "Apple CFURLCache network cache (Cache.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_coredata.sqlite",
            ContentType::Sqlite,
            "Apple CoreData persistent store",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_datausage.sqlite",
            ContentType::Sqlite,
            "Apple Data Usage CoreData database (DataUsage.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_doc_revisions.sqlite",
            ContentType::Sqlite,
            "Apple macOS Document Revisions database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_fcp_event.fcpevent",
            ContentType::Sqlite,
            "Apple Final Cut Pro / iMovie Event CoreData database (.fcpevent)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_healthkit.sqlite",
            ContentType::Sqlite,
            "Apple iOS HealthKit database (healthdb_secure.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_imessage.sqlite",
            ContentType::Sqlite,
            "Apple iMessage / SMS database (sms.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_ios_powerlog.sqlite",
            ContentType::Sqlite,
            "Apple iOS Powerlog telemetry database (CurrentPowerlog.PLSQL)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_iphoto_lib.sqlite",
            ContentType::Sqlite,
            "Apple iPhoto / Aperture library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_iphoto_rootpixels.sqlite",
            ContentType::Sqlite,
            "Apple iPhoto / Aperture RootPixels database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_itunes_extras.sqlite",
            ContentType::Sqlite,
            "Apple iTunes Library Extras CDDB database (.itdb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_knowledgec.sqlite",
            ContentType::Sqlite,
            "Apple KnowledgeC CoreData database (knowledgeC.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_mail_envelope.sqlite",
            ContentType::Sqlite,
            "Apple Mail Envelope Index database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_netusage.sqlite",
            ContentType::Sqlite,
            "Apple Network Usage CoreData database (netusage.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_notes_legacy.sqlite",
            ContentType::Sqlite,
            "Apple macOS Legacy Notes CoreData database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_notes_modern.sqlite",
            ContentType::Sqlite,
            "Apple Notes CoreData database (NoteStore.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_notif_center.sqlite",
            ContentType::Sqlite,
            "Apple macOS Notification Center database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_photos_preview.sqlite",
            ContentType::Sqlite,
            "Apple Photos preview cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_quarantine.sqlite",
            ContentType::Sqlite,
            "Apple macOS QuarantineEventsV2 database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_screentime.sqlite",
            ContentType::Sqlite,
            "Apple Screen Time CoreData database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_tcc.sqlite",
            ContentType::Sqlite,
            "Apple TCC permissions database (TCC.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apple_webkit_db.sqlite",
            ContentType::Sqlite,
            "Apple WebKit database info store (__WebKitDatabaseInfoTable__)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/apsim_db.sqlite",
            ContentType::Sqlite,
            "APSIM simulator database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/audacity_aup3.aup3",
            ContentType::Sqlite,
            "Audacity 3 project (.aup3)",
            Some("fmt/1826"),
            None,
        ),
        (
            "_sqlite/autocad_dimpts.sqlite",
            ContentType::Sqlite,
            "AutoCAD dimension points cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/autocad_fdo.sqlite",
            ContentType::Sqlite,
            "AutoCAD Map 3D FDO spatial database (.sdf)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/autopsy_tsk.sqlite",
            ContentType::Sqlite,
            "The Sleuth Kit / Autopsy forensic database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/balsamiq_bmpr.bmpr",
            ContentType::Sqlite,
            "Balsamiq Mockups project (.bmpr)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/beeref_scene.bee",
            ContentType::Sqlite,
            "BeeRef scene (.bee)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/bentley_besqlite.sqlite",
            ContentType::Sqlite,
            "Bentley BeSQLite database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/bindiff_db.BinDiff",
            ContentType::Sqlite,
            "BinDiff binary comparison database (.BinDiff)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/bitcoin_wallet.sqlite",
            ContentType::Sqlite,
            "Bitcoin Core descriptor wallet",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/bndb.bndb",
            ContentType::Sqlite,
            "Binary Ninja analysis database (.bndb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/bnsql_export.sqlite",
            ContentType::Sqlite,
            "Binary Ninja SQLite export database (BNSQL)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/calibre.sqlite",
            ContentType::Sqlite,
            "Calibre library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/cern_cms_conddb.sqlite",
            ContentType::Sqlite,
            "CERN CMS CondDB database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/cewe_photobook.mcfx",
            ContentType::Sqlite,
            "CEWE Photobook project (.mcfx)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/cherrytree_note.ctb",
            ContentType::Sqlite,
            "CherryTree note document (.ctb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromadb.sqlite",
            ContentType::Sqlite,
            "ChromaDB vector database (chroma.sqlite3)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_affiliation.sqlite",
            ContentType::Sqlite,
            "Chromium Password Affiliation database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_app_cache.sqlite",
            ContentType::Sqlite,
            "Chromium HTML5 Application Cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_attribution.sqlite",
            ContentType::Sqlite,
            "Chromium Attribution Reporting database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_cookies.sqlite",
            ContentType::Sqlite,
            "Chromium Cookies database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_dips.sqlite",
            ContentType::Sqlite,
            "Chromium Bounce Tracking Mitigations database (DIPS)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_ext_activity.sqlite",
            ContentType::Sqlite,
            "Chromium Extension Activity database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_favicons.sqlite",
            ContentType::Sqlite,
            "Chromium Favicons database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_fledge.sqlite",
            ContentType::Sqlite,
            "Chromium Protected Audience database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_fps.sqlite",
            ContentType::Sqlite,
            "Chromium First-Party Sets database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_history.sqlite",
            ContentType::Sqlite,
            "Chromium History database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_history_embeddings.sqlite",
            ContentType::Sqlite,
            "Chromium History Embeddings database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_history_index.sqlite",
            ContentType::Sqlite,
            "Chromium full-text History Index database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_indexeddb.sqlite",
            ContentType::Sqlite,
            "Chromium IndexedDB database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_localstorage.sqlite",
            ContentType::Sqlite,
            "Chromium LocalStorage (ItemTable)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_login_data.sqlite",
            ContentType::Sqlite,
            "Chromium Login Data database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_nel.sqlite",
            ContentType::Sqlite,
            "Chromium Reporting and NEL database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_net_predictor.sqlite",
            ContentType::Sqlite,
            "Chromium Network Action Predictor database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_origin_certs.sqlite",
            ContentType::Sqlite,
            "Chromium Origin Bound Certs database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_power_bookmarks.sqlite",
            ContentType::Sqlite,
            "Chromium Power Bookmarks database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_quota_manager.sqlite",
            ContentType::Sqlite,
            "Chromium QuotaManager database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_shared_storage.sqlite",
            ContentType::Sqlite,
            "Chromium Shared Storage database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_shortcuts.sqlite",
            ContentType::Sqlite,
            "Chromium Shortcuts database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_top_sites.sqlite",
            ContentType::Sqlite,
            "Chromium Top Sites database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_topics.sqlite",
            ContentType::Sqlite,
            "Chromium Browsing Topics database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_trust_tokens.sqlite",
            ContentType::Sqlite,
            "Chromium Trust Tokens database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_ukm.sqlite",
            ContentType::Sqlite,
            "Chromium URL-Keyed Metrics database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/chromium_web_data.sqlite",
            ContentType::Sqlite,
            "Chromium Web Data database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/clip_studio_paint.sqlite",
            ContentType::Sqlite,
            "Clip Studio Paint artwork (.clip)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/colmap_db.sqlite",
            ContentType::Sqlite,
            "COLMAP 3D reconstruction database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/corsair_icue.sqlite",
            ContentType::Sqlite,
            "Corsair iCUE package registry",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/darktable_data.sqlite",
            ContentType::Sqlite,
            "Darktable styles and presets database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/darktable_lib.sqlite",
            ContentType::Sqlite,
            "Darktable photo library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/daw_vst_cache.sqlite",
            ContentType::Sqlite,
            "Audio DAW VST plugin cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/denon_marantz_dmu.sqlite",
            ContentType::Sqlite,
            "Denon / Marantz media manual database (.dmu)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/dfanalyzer_zindex.sqlite",
            ContentType::Sqlite,
            "DFAnalyzer zindex compressed file index",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/diaphora_db.diaphora",
            ContentType::Sqlite,
            "Diaphora program diffing database (.diaphora)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/digikam_db.sqlite",
            ContentType::Sqlite,
            "KDE digiKam photo database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/drakon_diagram.sqlite",
            ContentType::Sqlite,
            "DRAKON flowchart diagram (.drn)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/dropbox_sync_history.sqlite",
            ContentType::Sqlite,
            "Dropbox sync history database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/embedded_media_lib.sqlite",
            ContentType::Sqlite,
            "Embedded media player library",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/embedded_recent_play.sqlite",
            ContentType::Sqlite,
            "Embedded media recent play database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/esri_st_geometry.sqlite",
            ContentType::Sqlite,
            "Esri ST_Geometry database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/fail2ban_db.sqlite",
            ContentType::Sqlite,
            "Fail2Ban ban database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/far_manager_config.sqlite",
            ContentType::Sqlite,
            "Far Manager v3 configuration database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/files_by_google.sqlite",
            ContentType::Sqlite,
            "Files by Google Android master database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firebase_app_measurement.sqlite",
            ContentType::Sqlite,
            "Google Play / Firebase App Measurement database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_addons.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Add-ons metadata database (addons.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_content_prefs.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Content Preferences database (content-prefs.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_cookies.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Cookies database (cookies.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_downloads.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Legacy Downloads database (downloads.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_extensions.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Extensions database (extensions.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_favicons.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Favicons database (favicons.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_form_history.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Form History database (formhistory.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_health_report.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Health Report database (healthreport.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_indexeddb.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox IndexedDB database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_offline_cache.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Offline Application Cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_permissions.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Site Permissions database (permissions.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_places.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Places database (places.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_remote_settings.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Remote Settings database (kinto.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_signons.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Legacy Signons database (signons.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_storage.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox Storage Manager database (storage.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_url_classifier.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox SafeBrowsing URL Classifier database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/firefox_webappsstore.sqlite",
            ContentType::Sqlite,
            "Mozilla Firefox DOM LocalStorage database (webappsstore.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/flare_shellcode_hashes.sqlite",
            ContentType::Sqlite,
            "FLARE shellcode API hashes database (sc_hashes.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/forensicstore_elem.sqlite",
            ContentType::Sqlite,
            "ForensicStore container (.forensicstore)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/fossil_checkout.sqlite",
            ContentType::Sqlite,
            "Fossil SCM checkout",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/fossil_repo.fossil",
            ContentType::Sqlite,
            "Fossil SCM repository",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/gameanalytics_cache.sqlite",
            ContentType::Sqlite,
            "GameAnalytics SDK event cache",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/geopackage_schema.sqlite",
            ContentType::Sqlite,
            "OGC GeoPackage (schema)",
            Some("fmt/1700"),
            Some("fdd000520"),
        ),
        (
            "_sqlite/ghidrasql_export.sqlite",
            ContentType::Sqlite,
            "Ghidra SQLite export database (GhidraSQL)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/gnome_tracker.sqlite",
            ContentType::Sqlite,
            "GNOME Tracker SPARQL store",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/gnome_zeitgeist.sqlite",
            ContentType::Sqlite,
            "GNOME Zeitgeist activity database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/gnupg_keybox.sqlite",
            ContentType::Sqlite,
            "GnuPG 2 Keybox keyring (pubring.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/gnupg_tofu.sqlite",
            ContentType::Sqlite,
            "GnuPG 2 TOFU policy database (tofu.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/google_analytics_v4.sqlite",
            ContentType::Sqlite,
            "Google Analytics Android SDK v4 database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/google_drive_snapshot.sqlite",
            ContentType::Sqlite,
            "Google Drive Backup and Sync snapshot database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/google_hangouts.sqlite",
            ContentType::Sqlite,
            "Google Hangouts Android conversations database (babel.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/google_safe_browsing.sqlite",
            ContentType::Sqlite,
            "Google Safe Browsing chunk database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/grafana_db.sqlite",
            ContentType::Sqlite,
            "Grafana database (grafana.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/home_assistant_db.sqlite",
            ContentType::Sqlite,
            "Home Assistant recorder database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/idarling_db.sqlite",
            ContentType::Sqlite,
            "IDArling collaborative IDA server database (idarling.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/idasql_export.sqlite",
            ContentType::Sqlite,
            "IDA Pro SQLite export database (IDASQL)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/internet_archive_meta.sqlite",
            ContentType::Sqlite,
            "Internet Archive S3 per-key metadata database (*_meta.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/ios_imo_hd.sqlite",
            ContentType::Sqlite,
            "IMO HD Messenger iOS chat database (IMODb2.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/ios_instagram_direct.sqlite",
            ContentType::Sqlite,
            "Instagram Direct iOS threads database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/ios_kik_messenger.sqlite",
            ContentType::Sqlite,
            "Kik Messenger iOS chat database (kik.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/ios_manifest.sqlite",
            ContentType::Sqlite,
            "Apple iOS Backup Manifest (Manifest.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/ios_twitter.sqlite",
            ContentType::Sqlite,
            "Twitter / X iOS database (twitter.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/ipython_history.sqlite",
            ContentType::Sqlite,
            "IPython shell history database (history.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/jellyfin_library.sqlite",
            ContentType::Sqlite,
            "Jellyfin / Emby media library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/jupyter_nbsig.sqlite",
            ContentType::Sqlite,
            "Jupyter Notebook trust signatures database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/k3s_kine_db.sqlite",
            ContentType::Sqlite,
            "K3s / Kine Kubernetes etcd-shim database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/kaspersky_kav_reports.sqlite",
            ContentType::Sqlite,
            "Kaspersky Anti-Virus reports database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/kaspersky_kvdb.sqlite",
            ContentType::Sqlite,
            "Kaspersky key-value settings database (.kvdb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/kde_kstars.kscat",
            ContentType::Sqlite,
            "KDE KStars catalog (.kscat)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/kismet_capture.kismet",
            ContentType::Sqlite,
            "Kismet wireless capture database (.kismet)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/kodi_videos.sqlite",
            ContentType::Sqlite,
            "Kodi video library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/langchain_cache.sqlite",
            ContentType::Sqlite,
            "LangChain LLM cache database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/libchewing_phrase_db.sqlite",
            ContentType::Sqlite,
            "libchewing user phrase database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/logitech_ghub.sqlite",
            ContentType::Sqlite,
            "Logitech G HUB / Logi Options+ settings database (settings.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/macos_app_usage.sqlite",
            ContentType::Sqlite,
            "Apple macOS Application Usage database (application_usage.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/mandoc_db.sqlite",
            ContentType::Sqlite,
            "BSD mandoc manual page index",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/maple.maple",
            ContentType::Sqlite,
            "Maple workbook (.maple)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        ("_sqlite/mbtiles_mpbx.mbtiles", ContentType::Mbtiles, "MBTiles (MPBX header)", None, None),
        (
            "_sqlite/mbtiles_schema.sqlite",
            ContentType::Sqlite,
            "MBTiles (schema)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/minecraft_coreprotect.sqlite",
            ContentType::Sqlite,
            "Minecraft CoreProtect database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/minecraft_lwc.sqlite",
            ContentType::Sqlite,
            "Minecraft LWC protection database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/minecraft_plotme.sqlite",
            ContentType::Sqlite,
            "Minecraft PlotMe database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/mlflow_db.sqlite",
            ContentType::Sqlite,
            "MLflow tracking database (mlflow.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/money_manager_ex.mmb",
            ContentType::Sqlite,
            "Money Manager Ex database (.mmb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/monotone_repo.mtn",
            ContentType::Sqlite,
            "Monotone SCM repository (.mtn)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/mozilla_nss_cert9.sqlite",
            ContentType::Sqlite,
            "Mozilla NSS Public Certificate store (cert9.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/mozilla_nss_key4.sqlite",
            ContentType::Sqlite,
            "Mozilla NSS Private Key store (key4.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/nix_binary_cache.sqlite",
            ContentType::Sqlite,
            "Nix binary cache metadata database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/office_c2r.sqlite",
            ContentType::Sqlite,
            "Microsoft Office Click-to-Run database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/one_c_eventlog.sqlite",
            ContentType::Sqlite,
            "1C:Enterprise 8 event log database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/opencode_session.sqlite",
            ContentType::Sqlite,
            "OpenCode AI coding agent session database (opencode.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/opera_load_stats.sqlite",
            ContentType::Sqlite,
            "Opera Load Statistics database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/opera_session.sqlite",
            ContentType::Sqlite,
            "Opera Browser Session database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/optuna_db.sqlite",
            ContentType::Sqlite,
            "Optuna study database (optuna.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/osgeo_proj.sqlite",
            ContentType::Sqlite,
            "OSGeo PROJ geodetic registry (proj.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/paessler_prtg.sqlite",
            ContentType::Sqlite,
            "Paessler PRTG Network Monitor database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/pdbsql_export.sqlite",
            ContentType::Sqlite,
            "Microsoft PDB SQLite export database (PDBSQL)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/photothumb_cache.sqlite",
            ContentType::Sqlite,
            "Photo thumbnail cache database (photothumb.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/plaso_storage.plaso",
            ContentType::Sqlite,
            "Plaso forensic event storage (.plaso)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/plaso_winevt_rc.sqlite",
            ContentType::Sqlite,
            "Plaso Windows Event Log resources database (winevt-rc.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/plex_library.sqlite",
            ContentType::Sqlite,
            "Plex Media Server library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/python_dbm_sqlite3.sqlite",
            ContentType::Sqlite,
            "Python dbm.sqlite3 database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/qt_compressed_help.qch",
            ContentType::Sqlite,
            "Qt Compressed Help documentation database (.qch)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/qt_help_collection.qhc",
            ContentType::Sqlite,
            "Qt Help Collection index database (.qhc)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/quick_macros_2.sqlite",
            ContentType::Sqlite,
            "Quick Macros 2 automation database (.qml / .qm2)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/reflet.reflet",
            ContentType::Sqlite,
            "Reflet database (.reflet)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/resonic_player.sqlite",
            ContentType::Sqlite,
            "Resonic Player media database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/rpm_repo_metadata.sqlite",
            ContentType::Sqlite,
            "RPM/YUM/DNF repository metadata database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/rti_apex_project.sqlite",
            ContentType::Sqlite,
            "RTI Integration Designer APEX project database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/safari_history.sqlite",
            ContentType::Sqlite,
            "Apple Safari History database (History.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/safari_storage_tracker.sqlite",
            ContentType::Sqlite,
            "Apple Safari LocalStorage tracker (StorageTracker.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/safari_webpage_icons.sqlite",
            ContentType::Sqlite,
            "Apple Safari WebpageIcons database (WebpageIcons.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/sdl_trados.sdltm",
            ContentType::Sqlite,
            "SDL Trados translation memory (.sdltm)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/sidechannelmarvels_tracer.sqlite",
            ContentType::Sqlite,
            "SideChannelMarvels TracerGrind / TracerPIN trace database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/sketch_doc.sketch",
            ContentType::Sqlite,
            "Sketch design document (.sketch)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/skype_config_db.sqlite",
            ContentType::Sqlite,
            "Microsoft Skype configuration database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/skype_main_db.sqlite",
            ContentType::Sqlite,
            "Microsoft Skype main database (main.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/sourcetrail_db.srctrldb",
            ContentType::Sqlite,
            "Sourcetrail source index database (.srctrldb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/spatialite.sqlite",
            ContentType::Sqlite,
            "SpatiaLite spatial database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/sqlar.sqlar",
            ContentType::Sqlite,
            "SQLite Archive (.sqlar)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/superantispyware_db.sqlite",
            ContentType::Sqlite,
            "SUPERAntiSpyware configuration database (.db3)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/svn_rep_cache.sqlite",
            ContentType::Sqlite,
            "Apache Subversion FSFS representation cache (rep-cache.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/svn_wc.sqlite",
            ContentType::Sqlite,
            "Apache Subversion working copy database (wc.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/tango_android.sqlite",
            ContentType::Sqlite,
            "Tango Messenger Android database (tc.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/thunderbird_global_msgs.sqlite",
            ContentType::Sqlite,
            "Mozilla Thunderbird Global Messages database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/topcon_survey_job.tsj",
            ContentType::Sqlite,
            "Topcon Survey Job database (.tsj)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/twinmotion_item.tmi",
            ContentType::Sqlite,
            "Twinmotion library item (.tmi)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/twinmotion_project.tm",
            ContentType::Sqlite,
            "Twinmotion project (.tm)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/unity_asset_versioning.sqlite",
            ContentType::Sqlite,
            "Unity Editor Asset Versioning database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/unity_shader_cache.sqlite",
            ContentType::Sqlite,
            "Unity Editor Shader Cache (ShaderCache.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/visual_paradigm.sqlite",
            ContentType::Sqlite,
            "Visual Paradigm UML project (.vpp)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/visual_studio_storage_ide.sqlite",
            ContentType::Sqlite,
            "Microsoft Visual Studio solution cache (storage.ide)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/vivaldi_calendar.sqlite",
            ContentType::Sqlite,
            "Vivaldi Browser Calendar database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/vs_cpp_browse.sqlite",
            ContentType::Sqlite,
            "Microsoft Visual Studio C++ browse database (.browse.VC.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/vs_slnx_index.sqlite",
            ContentType::Sqlite,
            "Microsoft Visual Studio workspace index (slnx.sqlite)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/vscode_state.sqlite",
            ContentType::Sqlite,
            "VS Code workspace state (state.vscdb)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/wazuh_inventory.sqlite",
            ContentType::Sqlite,
            "Wazuh Syscollector inventory database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/whatsapp_axolotl.sqlite",
            ContentType::Sqlite,
            "WhatsApp Signal-protocol key store (axolotl.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/whatsapp_contacts.sqlite",
            ContentType::Sqlite,
            "WhatsApp Contacts database (wa.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/whatsapp_msgstore.sqlite",
            ContentType::Sqlite,
            "WhatsApp Messages database (msgstore.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/windows_asimov.sqlite",
            ContentType::Sqlite,
            "Microsoft Windows Asimov EventStore database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/windows_eventtranscript.sqlite",
            ContentType::Sqlite,
            "Microsoft Windows EventTranscript database (EventTranscript.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/windows_staterepository.sqlite",
            ContentType::Sqlite,
            "Microsoft Windows AppX StateRepository database (.srd)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/windows_timeline.sqlite",
            ContentType::Sqlite,
            "Microsoft Windows Timeline database (ActivitiesCache.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/windows_update_store.sqlite",
            ContentType::Sqlite,
            "Microsoft Windows Update Store database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/windows_wpn.sqlite",
            ContentType::Sqlite,
            "Microsoft Windows Push Notification database (wpndatabase.db)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/wowool_nlp_model.sqlite",
            ContentType::Sqlite,
            "Wowool NLP linguistic model database (.dom / .hmm)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/xklb_media.sqlite",
            ContentType::Sqlite,
            "xklb media library database",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_sqlite/yandex_autofill.sqlite",
            ContentType::Sqlite,
            "Yandex Browser autofill database (Ya Autofill Data)",
            Some("fmt/729"),
            Some("fdd000461"),
        ),
        (
            "_tiff/!canon_cr2.cr2",
            ContentType::Tiff,
            "Canon RAW 2 (.cr2)",
            Some("fmt/592"),
            Some("fdd000241"),
        ),
        (
            "_zip/!zip_empty.zip",
            ContentType::Zip,
            "Empty ZIP archive",
            Some("x-fmt/263"),
            Some("fdd000354"),
        ),
        (
            "_zip/!zip_idml.idml",
            ContentType::Zip,
            "Adobe InDesign Markup Language (.idml)",
            Some("fmt/1184"),
            None,
        ),
        ("_zip/!zip_krita.kra", ContentType::Zip, "Krita document (.kra)", Some("fmt/999"), None),
        (
            "_zip/!zip_odb.odb",
            ContentType::Zip,
            "OpenDocument Database (.odb)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_odc.odc",
            ContentType::Zip,
            "OpenDocument Chart (.odc)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_odf.odf",
            ContentType::Zip,
            "OpenDocument Formula (.odf)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_odg.odg",
            ContentType::Zip,
            "OpenDocument Graphics (.odg)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_odi.odi",
            ContentType::Zip,
            "OpenDocument Image (.odi)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_odm.odm",
            ContentType::Zip,
            "OpenDocument Master Document (.odm)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_openraster.ora",
            ContentType::Zip,
            "OpenRaster image (.ora)",
            Some("fmt/998"),
            None,
        ),
        (
            "_zip/!zip_otg.otg",
            ContentType::Zip,
            "OpenDocument Graphics Template (.otg)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_otp.otp",
            ContentType::Zip,
            "OpenDocument Presentation Template (.otp)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_ots.ots",
            ContentType::Zip,
            "OpenDocument Spreadsheet Template (.ots)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "_zip/!zip_ott.ott",
            ContentType::Zip,
            "OpenDocument Text Template (.ott)",
            Some("x-fmt/263"),
            Some("fdd000247"),
        ),
        (
            "bytecode/!java_17.class",
            ContentType::Javabytecode,
            "Java 17 class file",
            Some("x-fmt/415"),
            Some("fdd000598"),
        ),
        (
            "bytecode/!java_21.class",
            ContentType::Javabytecode,
            "Java 21 class file",
            Some("x-fmt/415"),
            Some("fdd000598"),
        ),
        (
            "bytecode/!java_25.class",
            ContentType::Javabytecode,
            "Java 25 class file",
            Some("x-fmt/415"),
            Some("fdd000598"),
        ),
        (
            "bytecode/!java_8.class",
            ContentType::Javabytecode,
            "Java 8 class file",
            Some("x-fmt/415"),
            Some("fdd000598"),
        ),
    ];

    #[test]
    fn resolvers_identify_subformat_fixtures() {
        assert!(
            SUBFORMAT_FIXTURES.windows(2).all(|w| w[0].0 < w[1].0),
            "SUBFORMAT_FIXTURES must be sorted by relative path"
        );
        let root = std::path::Path::new("../../tests_data/resolvers/fixtures");
        for &(rel, expected_ct, expected_sub, expected_puid, expected_fdd) in SUBFORMAT_FIXTURES {
            let path = root.join(rel);
            let mut input =
                Input::from_file(std::fs::File::open(&path).unwrap()).unwrap().with_path(&path);
            let (cts, meta) = identify_with_metadata(&mut input).unwrap();
            assert_eq!(cts, vec![expected_ct], "content type mismatch on {rel}");
            assert_eq!(
                meta.get("subformat").map(String::as_str),
                Some(expected_sub),
                "subformat mismatch on {rel}"
            );
            assert!(expected_sub.is_ascii(), "non-ASCII subformat on {rel}");
            assert_eq!(
                meta.get("pronom_puid").map(String::as_str),
                expected_puid,
                "pronom_puid mismatch on {rel}"
            );
            assert_eq!(
                meta.get("loc_fdd").map(String::as_str),
                expected_fdd,
                "loc_fdd mismatch on {rel}"
            );

            let bytes = std::fs::read(&path).unwrap();
            let (slice_cts, slice_meta) = resolve_slice_with_metadata(&bytes);
            assert_eq!(slice_cts, cts, "slice content type mismatch on {rel}");
            assert_eq!(slice_meta, meta, "slice metadata mismatch on {rel}");
        }
    }

    #[test]
    fn resolvers_populate_magic32_subformats() {
        // ISOBMFF: every brand in MP4, HEIF, and 3GP allowlists produces a non-empty ASCII subformat
        let mp4_brands: &[&[u8; 4]] = &[
            b"isom", b"iso2", b"iso3", b"iso4", b"iso5", b"iso6", b"iso7", b"iso8", b"iso9",
            b"mp41", b"mp42", b"mp71", b"avc1", b"M4A ", b"M4V ", b"M4B ", b"M4P ", b"M4VH",
            b"M4VP", b"f4v ", b"f4p ", b"dash", b"msdh", b"msix", b"ndas", b"ndsc", b"ndsh",
            b"ndsm", b"ndsp", b"ndss", b"ndxc", b"ndxh", b"ndxm", b"ndxp", b"ndxs",
        ];
        for brand in mp4_brands {
            let mut buf = [0u8; 16];
            buf[3] = 16;
            buf[4..8].copy_from_slice(b"ftyp");
            buf[8..12].copy_from_slice(*brand);
            let (cts, meta) = resolve_slice_with_metadata(&buf);
            assert_eq!(cts, vec![ContentType::Mp4], "brand {brand:?}");
            assert!(meta.get("subformat").is_some_and(|s| !s.is_empty() && s.is_ascii()));
        }
        let heif_brands: &[&[u8; 4]] =
            &[b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"hevm", b"hevs"];
        for brand in heif_brands {
            let mut buf = [0u8; 16];
            buf[3] = 16;
            buf[4..8].copy_from_slice(b"ftyp");
            buf[8..12].copy_from_slice(*brand);
            let (cts, meta) = resolve_slice_with_metadata(&buf);
            assert_eq!(cts, vec![ContentType::Heif], "brand {brand:?}");
            assert!(meta.get("subformat").is_some_and(|s| !s.is_empty() && s.is_ascii()));
        }
        let threegp_brands: &[&[u8; 4]] = &[
            b"3gp1", b"3gp2", b"3gp3", b"3gp4", b"3gp5", b"3gp6", b"3gp7", b"3gp8", b"3gp9",
            b"3gr6", b"3gr9", b"3gg6", b"3gg9", b"3gs6", b"3gs7", b"3gs9", b"3ge6", b"3ge7",
            b"3ge9", b"3gh9", b"3gm9", b"3gmA", b"3gt8", b"3gt9", b"3gtv",
        ];
        for brand in threegp_brands {
            let mut buf = [0u8; 16];
            buf[3] = 16;
            buf[4..8].copy_from_slice(b"ftyp");
            buf[8..12].copy_from_slice(*brand);
            let (cts, meta) = resolve_slice_with_metadata(&buf);
            assert_eq!(cts, vec![ContentType::_3gp], "brand {brand:?}");
            assert!(meta.get("subformat").is_some_and(|s| !s.is_empty() && s.is_ascii()));
        }

        // SQLite: unknown non-zero application_id falls back to bare Sqlite
        let mut sq = vec![0u8; 100];
        sq[..16].copy_from_slice(b"SQLite format 3\0");
        sq[16..18].copy_from_slice(&4096u16.to_be_bytes());
        sq[18..20].copy_from_slice(&[1, 1]);
        sq[21..24].copy_from_slice(&[64, 32, 32]);
        sq[44..48].copy_from_slice(&4u32.to_be_bytes());
        sq[56..60].copy_from_slice(&1u32.to_be_bytes());
        sq[68..72].copy_from_slice(&0xDEAD_BEEFu32.to_be_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&sq);
        assert_eq!(cts, vec![ContentType::Sqlite]);
        assert_eq!(meta.get("subformat"), None);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/729"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000461"));

        // ELF: OS-specific e_type >= 0xFE00 falls back to generic class/endianness subformat
        let mut elf = vec![0u8; 64];
        elf[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        elf[16..18].copy_from_slice(&0xFE00u16.to_le_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&elf);
        assert_eq!(cts, vec![ContentType::Elf]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("ELF 64-bit (little-endian)"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/690"));

        // Mach-O: unknown filetype > MH_FILESET falls back to generic width/endianness subformat
        let mut macho = vec![0u8; 32];
        macho[..4].copy_from_slice(&[0xCF, 0xFA, 0xED, 0xFE]);
        macho[12..16].copy_from_slice(&99u32.to_le_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&macho);
        assert_eq!(cts, vec![ContentType::Macho]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Mach-O 64-bit (little-endian)")
        );
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/693"));

        // PE: uncommon valid subsystem (7 = POSIX CUI) falls back to generic PE32 executable
        let mut pe_posix = build_pe32(0x0102, 0x1000);
        pe_posix[0x80 + 24 + 68..0x80 + 24 + 70].copy_from_slice(&7u16.to_le_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&pe_posix);
        assert_eq!(cts, vec![ContentType::Pebin]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PE32 executable"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/899"));

        // Java .class: major 45 -> "Java 1.0/1.1 class file", 45..=71 named, 75 bare Javabytecode
        let mut cls = vec![0u8; 16];
        cls[..4].copy_from_slice(&[0xCA, 0xFE, 0xBA, 0xBE]);
        cls[8..10].copy_from_slice(&1u16.to_be_bytes());
        for minor in [0u16, 3u16] {
            cls[4..6].copy_from_slice(&minor.to_be_bytes());
            cls[6..8].copy_from_slice(&45u16.to_be_bytes());
            let (cts, meta) = resolve_slice_with_metadata(&cls);
            assert_eq!(cts, vec![ContentType::Javabytecode]);
            assert_eq!(meta.get("subformat").map(String::as_str), Some("Java 1.0/1.1 class file"));
        }
        cls[4..6].copy_from_slice(&0u16.to_be_bytes());
        for major in 45u16..=71 {
            cls[6..8].copy_from_slice(&major.to_be_bytes());
            let (cts, meta) = resolve_slice_with_metadata(&cls);
            assert_eq!(cts, vec![ContentType::Javabytecode]);
            assert!(meta.get("subformat").is_some_and(|s| s.starts_with("Java ")));
            assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/415"));
            assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000598"));
        }
        cls[6..8].copy_from_slice(&75u16.to_be_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&cls);
        assert_eq!(cts, vec![ContentType::Javabytecode]);
        assert_eq!(meta.get("subformat"), None);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/415"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000598"));
    }

    #[test]
    fn resolvers_populate_o1_header_subformats() {
        // Ogg: page_segments = 255 past prefix length falls back to bare Ogg
        let mut ogg_short = vec![0u8; 40];
        ogg_short[..6].copy_from_slice(b"OggS\x00\x02");
        ogg_short[26] = 255;
        let (cts, meta) = resolve_slice_with_metadata(&ogg_short);
        assert_eq!(cts, vec![ContentType::Ogg]);
        assert_eq!(meta.get("subformat"), None);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/944"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000026"));

        // Ogg: multi-segment BOS (page_segments = 2 -> payload at @29) & additional codecs
        for (magic, expected_sub) in [
            (b"fLaC".as_slice(), "Ogg FLAC"),
            (b"CELT    ".as_slice(), "Ogg CELT"),
            (b"\x80daala".as_slice(), "Ogg Daala"),
            (b"OggMIDI\0".as_slice(), "Ogg MIDI"),
            (b"PCM     ".as_slice(), "Ogg PCM"),
        ] {
            let mut ogg = vec![0u8; 64];
            ogg[..6].copy_from_slice(b"OggS\x00\x02");
            ogg[26] = 2;
            ogg[29..29 + magic.len()].copy_from_slice(magic);
            let (cts, meta) = resolve_slice_with_metadata(&ogg);
            assert_eq!(cts, vec![ContentType::Ogg]);
            assert_eq!(meta.get("subformat").map(String::as_str), Some(expected_sub));
        }

        // Ogg Skeleton (fishead\0) at Page 0 peeks at Page 1 BOS media codec (3.0 = 64B, 4.0 = 80B)
        let build_ogg_two_pages = |seg0_len: u8, pay0: &[u8], ht1: u8, seq1: u32, pay1: &[u8]| {
            let mut buf = vec![0u8; 28 + usize::from(seg0_len) + 28 + pay1.len()];
            buf[..6].copy_from_slice(b"OggS\x00\x02");
            buf[26] = 1;
            buf[27] = seg0_len;
            buf[28..28 + pay0.len()].copy_from_slice(pay0);
            let p1 = 28 + usize::from(seg0_len);
            buf[p1..p1 + 5].copy_from_slice(b"OggS\x00");
            buf[p1 + 5] = ht1;
            buf[p1 + 18..p1 + 22].copy_from_slice(&seq1.to_le_bytes());
            buf[p1 + 26] = 1;
            buf[p1 + 27] = pay1.len() as u8;
            buf[p1 + 28..p1 + 28 + pay1.len()].copy_from_slice(pay1);
            buf
        };
        for (seg0_len, ht1, pay1, expected_sub, expected_puid, expected_fdd) in [
            (64u8, 0x02u8, b"\x80theora".as_slice(), "Ogg Theora", "fmt/945", None),
            (80u8, 0x02u8, b"\x01vorbis".as_slice(), "Ogg Vorbis", "fmt/203", Some("fdd000117")),
            (80u8, 0x06u8, b"OpusHead".as_slice(), "Ogg Opus", "fmt/946", None),
        ] {
            let mux = build_ogg_two_pages(seg0_len, b"fishead\0", ht1, 0, pay1);
            let (cts, meta) = resolve_slice_with_metadata(&mux);
            assert_eq!(cts, vec![ContentType::Ogg]);
            assert_eq!(meta.get("subformat").map(String::as_str), Some(expected_sub));
            assert_eq!(meta.get("pronom_puid").map(String::as_str), Some(expected_puid));
            assert_eq!(meta.get("loc_fdd").map(String::as_str), expected_fdd);
        }
        // Skeleton-only (non-BOS fisbone\0, seq_no != 0, duplicate fishead\0, or truncated) stays Ogg Skeleton
        for fallback_ogg in [
            build_ogg_two_pages(64, b"fishead\0", 0x00, 1, b"fisbone\0"),
            build_ogg_two_pages(64, b"fishead\0", 0x02, 1, b"\x80theora"),
            build_ogg_two_pages(64, b"fishead\0", 0x02, 0, b"fishead\0"),
            build_ogg_two_pages(64, b"fishead\0", 0x02, 0, b"\x80theora")[..92].to_vec(),
        ] {
            let (cts, meta) = resolve_slice_with_metadata(&fallback_ogg);
            assert_eq!(cts, vec![ContentType::Ogg]);
            assert_eq!(meta.get("subformat").map(String::as_str), Some("Ogg Skeleton"));
            assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/944"));
        }

        // Unix ar: regular member falls back to bare Ar; inline & #1/<len> __.SYMDEF match BSD symtab
        let mut ar_plain = vec![0u8; 68];
        ar_plain[..24].copy_from_slice(b"!<arch>\nfoo.o           ");
        ar_plain[66..68].copy_from_slice(b"`\n");
        let (cts, meta) = resolve_slice_with_metadata(&ar_plain);
        assert_eq!(cts, vec![ContentType::Ar]);
        assert_eq!(meta.get("subformat"), None);

        ar_plain[8..24].copy_from_slice(b"__.SYMDEF SORTED");
        let (cts, meta) = resolve_slice_with_metadata(&ar_plain);
        assert_eq!(cts, vec![ContentType::Ar]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Unix ar (BSD/macOS symbol table)")
        );

        for (hdr_name, payload_name) in [
            (b"#1/9            ", b"__.SYMDEF".as_slice()),
            (b"#1/12           ", b"__.SYMDEF\0\0\0".as_slice()),
            (b"#1/16           ", b"__.SYMDEF_64\0\0\0\0".as_slice()),
            (b"#1/20           ", b"__.SYMDEF SORTED\0\0\0\0".as_slice()),
        ] {
            let mut ar_bsd = vec![0u8; 68 + payload_name.len()];
            ar_bsd[..8].copy_from_slice(b"!<arch>\n");
            ar_bsd[8..24].copy_from_slice(hdr_name);
            ar_bsd[66..68].copy_from_slice(b"`\n");
            ar_bsd[68..68 + payload_name.len()].copy_from_slice(payload_name);
            let (cts, meta) = resolve_slice_with_metadata(&ar_bsd);
            assert_eq!(cts, vec![ContentType::Ar]);
            assert_eq!(
                meta.get("subformat").map(String::as_str),
                Some("Unix ar (BSD/macOS symbol table)")
            );
        }
        // Short #1/05 (< 9 name bytes) or truncated 68B #1/20 reports BSD extended filename, not symtab
        let mut ar_short_ext = vec![0u8; 80];
        ar_short_ext[..24].copy_from_slice(b"!<arch>\n#1/05           ");
        ar_short_ext[66..77].copy_from_slice(b"`\n__.SYMDEF");
        let (cts, meta) = resolve_slice_with_metadata(&ar_short_ext);
        assert_eq!(cts, vec![ContentType::Ar]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Unix ar (BSD extended filename)")
        );
        ar_short_ext[8..24].copy_from_slice(b"#1/20           ");
        let (cts, meta) = resolve_slice_with_metadata(&ar_short_ext[..68]);
        assert_eq!(cts, vec![ContentType::Ar]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Unix ar (BSD extended filename)")
        );
        // Malformed #1/ without positive decimal length falls back to bare Ar
        for bad_hdr in [b"#1/0            ", b"#1/             ", b"#1/abc          "] {
            ar_short_ext[8..24].copy_from_slice(bad_hdr);
            let (cts, meta) = resolve_slice_with_metadata(&ar_short_ext);
            assert_eq!(cts, vec![ContentType::Ar]);
            assert_eq!(meta.get("subformat"), None);
        }

        // WAV: leading JUNK chunk, short fmt chunk, and unknown wFormatTag fall back to RIFF WAVE
        let mut wav_junk = vec![0u8; 44];
        wav_junk[..16].copy_from_slice(b"RIFF\x24\x00\x00\x00WAVEJUNK");
        let (cts, meta) = resolve_slice_with_metadata(&wav_junk);
        assert_eq!(cts, vec![ContentType::Wav]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("RIFF WAVE"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/6"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000001"));

        let mut wav_short_fmt = vec![0u8; 44];
        wav_short_fmt[..16].copy_from_slice(b"RIFF\x24\x00\x00\x00WAVEfmt ");
        wav_short_fmt[16..20].copy_from_slice(&12u32.to_le_bytes());
        wav_short_fmt[20..22].copy_from_slice(&1u16.to_le_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&wav_short_fmt);
        assert_eq!(cts, vec![ContentType::Wav]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("RIFF WAVE"));

        // WAV: truncated bext (< 368B) falls back to generic Broadcast WAVE (BWF)
        let mut wav_short_bwf = vec![0u8; 64];
        wav_short_bwf[..16].copy_from_slice(b"RIFF\x38\x00\x00\x00WAVEbext");
        wav_short_bwf[16..20].copy_from_slice(&602u32.to_le_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&wav_short_bwf);
        assert_eq!(cts, vec![ContentType::Wav]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("Broadcast WAVE (BWF)"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/6"));

        // WAV: big-endian RIFX unknown tag falls back to RIFX WAVE (big-endian)
        let mut rifx = vec![0u8; 44];
        rifx[..16].copy_from_slice(b"RIFX\x00\x00\x00\x24WAVEfmt ");
        rifx[16..20].copy_from_slice(&16u32.to_be_bytes());
        rifx[20..22].copy_from_slice(&0x1234u16.to_be_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&rifx);
        assert_eq!(cts, vec![ContentType::Wav]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("RIFX WAVE (big-endian)"));

        // TIFF: IFD0 at offset 8 whose bytes spell "CR\x02\x00" must NOT be classified as CR2
        let mut tiff_off8 = vec![0u8; 32];
        tiff_off8[..12].copy_from_slice(b"II*\x00\x08\x00\x00\x00CR\x02\x00");
        let (cts, meta) = resolve_slice_with_metadata(&tiff_off8);
        assert_eq!(cts, vec![ContentType::Tiff]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("TIFF (little-endian)"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/353"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000022"));

        // ZIP: unknown stored mimetype falls back to bare Zip; legacy ODB aliases resolve
        let unknown_zip = archive(&[stored(b"mimetype", b"application/octet-stream")], b"");
        let (cts, meta) = resolve_slice_with_metadata(&unknown_zip);
        assert_eq!(cts, vec![ContentType::Zip]);
        assert_eq!(meta.get("subformat"), None);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/263"));

        for odb_mime in [
            b"application/vnd.oasis.opendocument.database".as_slice(),
            b"application/vnd.sun.xml.base".as_slice(),
        ] {
            let odb = archive(&[stored(b"mimetype", odb_mime)], b"");
            let (cts, meta) = resolve_slice_with_metadata(&odb);
            assert_eq!(cts, vec![ContentType::Zip]);
            assert_eq!(
                meta.get("subformat").map(String::as_str),
                Some("OpenDocument Database (.odb)")
            );
            assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/263"));
            assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000247"));
        }

        // ZIP: empty archive with or without comment reports "Empty ZIP archive";
        // 22-byte empty EOCD followed by trailing bytes stays bare Zip
        for empty_zip in [archive(&[], b""), archive(&[], b"created by test")] {
            let (cts, meta) = resolve_slice_with_metadata(&empty_zip);
            assert_eq!(cts, vec![ContentType::Zip]);
            assert_eq!(meta.get("subformat").map(String::as_str), Some("Empty ZIP archive"));
            assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/263"));
        }
        let mut empty_plus_trailing = archive(&[], b"");
        empty_plus_trailing.extend_from_slice(b"trailing");
        let (cts, meta) = resolve_slice_with_metadata(&empty_plus_trailing);
        assert_eq!(cts, vec![ContentType::Zip]);
        assert_eq!(meta.get("subformat"), None);

        // Deterministic mutation & truncation sweep across ar, Ogg, ZIP, and 0xCAFEBABE seeds:
        // guarantees zero panics and 100% ContentType parity with/without metadata.
        let seeds: Vec<Vec<u8>> = vec![
            build_ogg_two_pages(64, b"fishead\0", 0x02, 0, b"\x80theora"),
            build_ogg_two_pages(80, b"fishead\0", 0x06, 0, b"OpusHead"),
            b"!<arch>\n#1/20           0           0     0     644     20        `\n__.SYMDEF SORTED\0\0\0\0"
                .to_vec(),
            archive(&[], b"comment"),
            b"\xCA\xFE\xBA\xBE\x00\x03\x00\x2D\x00\x01".to_vec(),
        ];
        for seed in &seeds {
            for trunc in 0..=seed.len() {
                let slice = &seed[..trunc];
                let plain = resolve_slice(slice);
                let (with_meta, meta) = resolve_slice_with_metadata(slice);
                assert_eq!(plain, with_meta);
                if plain.is_empty() {
                    assert!(meta.is_empty());
                }
            }
        }
        let mut rng = 0x9E37_79B9_7F4A_7C15u64;
        for (i, seed) in seeds.iter().cycle().take(10_000).enumerate() {
            let mut buf = seed.clone();
            for _ in 0..=(i % 4) {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let idx = (rng as usize) % buf.len();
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

    fn stored<'a>(name: &'a [u8], data: &'a [u8]) -> (&'a [u8], &'a [u8]) {
        (name, data)
    }

    fn archive(entries: &[(&[u8], &[u8])], comment: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut offsets = Vec::new();
        for &(name, data) in entries {
            offsets.push(out.len() as u32);
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0]);
            out.extend_from_slice(&[0; 8]);
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(&[0, 0]);
            out.extend_from_slice(name);
            out.extend_from_slice(data);
        }
        let cd_offset = out.len() as u32;
        for (&(name, data), offset) in entries.iter().zip(&offsets) {
            out.extend_from_slice(b"PK\x01\x02");
            out.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0]);
            out.extend_from_slice(&[0; 8]);
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(&[0; 12]);
            out.extend_from_slice(&offset.to_le_bytes());
            out.extend_from_slice(name);
        }
        let cd_size = out.len() as u32 - cd_offset;
        out.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&(comment.len() as u16).to_le_bytes());
        out.extend_from_slice(comment);
        out
    }

    fn build_pe32(characteristics: u16, entry_point: u32) -> Vec<u8> {
        let mut out = vec![0u8; 0x80];
        out[..2].copy_from_slice(b"MZ");
        out[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        out.extend_from_slice(b"PE\0\0");
        out.extend_from_slice(&0x014cu16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&[0; 12]);
        out.extend_from_slice(&0xe0u16.to_le_bytes());
        out.extend_from_slice(&characteristics.to_le_bytes());
        let mut opt = vec![0u8; 0xe0];
        opt[..2].copy_from_slice(&0x010bu16.to_le_bytes());
        opt[16..20].copy_from_slice(&entry_point.to_le_bytes());
        opt[68..70].copy_from_slice(&3u16.to_le_bytes());
        opt[92..96].copy_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&opt);
        let mut section = [0u8; 40];
        section[16..20].copy_from_slice(&0x200u32.to_le_bytes());
        section[20..24].copy_from_slice(&0x200u32.to_le_bytes());
        out.extend_from_slice(&section);
        out.resize(0x400, 0);
        out
    }

    #[test]
    fn resolvers_identify_archives_and_executables() {
        let docx = archive(
            &[
                stored(
                    b"[Content_Types].xml",
                    b"<Types>application/vnd.openxmlformats-officedocument.wordprocessingml.\
                      document.main+xml</Types>",
                ),
                stored(b"word/document.xml", b"<w:document/>"),
            ],
            b"",
        );
        assert_eq!(resolve_slice(&docx), vec![ContentType::Docx]);
        let jar = archive(
            &[stored(b"META-INF/MANIFEST.MF", &[b' '; 8192]), stored(b"A.class", b"")],
            b"",
        );
        assert_eq!(resolve_slice(&jar), vec![ContentType::Jar]);
        assert_eq!(resolve_slice(&build_pe32(0x0102, 0x1000)), vec![ContentType::Pebin]);
        assert_eq!(resolve_slice(&build_pe32(0x2102, 0)), Vec::<ContentType>::new());
    }

    #[test]
    fn a_tail_extends_back_to_a_large_central_directory() {
        let names: Vec<_> = (0..400).map(|i| format!("{i:0>60}")).collect();
        let entries: Vec<_> = names.iter().map(|name| stored(name.as_bytes(), b"")).collect();
        let bytes = archive(&entries, b"");
        let (prefix, size) = (&bytes[..PREFIX_LIMIT], bytes.len() as u64);
        let tail = &bytes[bytes.len() - magic::ZIP_TAIL_BYTES..];
        let start = magic::directory_start(tail, size).unwrap();
        assert!(start < size - tail.len() as u64);
        let valid = |tail| {
            magic::identify(&magic::Ctx { prefix, size, tail: Some(tail), path: None }).is_some()
        };
        assert!(!valid(tail));
        assert!(valid(&bytes[start as usize..]));
    }

    #[test]
    fn magic32_shortcuts_and_expanded_magics() {
        // 1. Collapsed 4-byte MZ+PE overlap ("MZPE\0\0")
        let mut mzpe = vec![0u8; 97];
        mzpe[..6].copy_from_slice(b"MZPE\0\0");
        mzpe[6..8].copy_from_slice(&0x014Cu16.to_le_bytes());
        assert_eq!(resolve_slice(&mzpe), vec![ContentType::Pebin]);

        // 2. Reflective DLL stub ("MZAR") with PE header at e_lfanew = 0x80
        let mut mzar = build_pe32(0x2102, 0x1000);
        mzar[2..4].copy_from_slice(b"AR");
        assert_eq!(resolve_slice(&mzar), vec![ContentType::Pebin]);

        // 3. MS-DOS .COM executables via magic32 and magic16
        let mut com_reloc = vec![0u8; 64];
        com_reloc[..4].copy_from_slice(&[0x9C, 0x55, 0x56, 0x8C]);
        assert_eq!(resolve_slice(&com_reloc), vec![ContentType::Pebin]);

        let mut com_tpack = vec![0u8; 64];
        com_tpack[..8].copy_from_slice(&[0x68, 0x00, 0x01, 0xFD, 0x60, 0xBE, 0x00, 0x02]);
        assert_eq!(resolve_slice(&com_tpack), vec![ContentType::Pebin]);

        // 4. FreeBSD boot0 MBR prologue (FC 31 C0 8E) with 55 AA signature at @510
        let mut mbr = vec![0u8; 512];
        mbr[..4].copy_from_slice(&[0xFC, 0x31, 0xC0, 0x8E]);
        mbr[0x1BE] = 0x80;
        mbr[0x1BE + 4] = 0xA5; // FreeBSD slice type
        mbr[0x1BE + 8..0x1BE + 12].copy_from_slice(&63u32.to_le_bytes());
        mbr[0x1BE + 12..0x1BE + 16].copy_from_slice(&1000u32.to_le_bytes());
        mbr[510..512].copy_from_slice(&[0x55, 0xAA]);
        assert_eq!(resolve_slice(&mbr), vec![ContentType::Dosmbr]);

        // 5. El Torito IsoHybrid (ISOLINUX 33 ED 90 90 MBR at @0 + ISO 9660 PVD at @0x8000)
        // resolves to Iso via boot_or_isohybrid
        let mut isohybrid = vec![0u8; 0x8800];
        isohybrid[..512].copy_from_slice(&mbr);
        isohybrid[..4].copy_from_slice(&[0x33, 0xED, 0x90, 0x90]);
        isohybrid[0x8000..0x8007].copy_from_slice(b"\x01CD001\x01");
        isohybrid[0x8050..0x8054].copy_from_slice(&100u32.to_le_bytes());
        isohybrid[0x8054..0x8058].copy_from_slice(&100u32.to_be_bytes());
        isohybrid[0x8080..0x8082].copy_from_slice(&2048u16.to_le_bytes());
        isohybrid[0x8082..0x8084].copy_from_slice(&2048u16.to_be_bytes());
        assert_eq!(resolve_slice(&isohybrid), vec![ContentType::Iso]);

        // 6. ISO 9660 with non-zero sector-0 fill (AD AD AD AD)
        let mut iso_ad = isohybrid.clone();
        iso_ad[..512].fill(0xAD);
        assert_eq!(resolve_slice(&iso_ad), vec![ContentType::Iso]);

        // 7. `MZ` stub that is not a valid PE but carries the AutoIt v3 `AU3!EA0` marker
        let mut mz_au3 = vec![0u8; 64];
        mz_au3[..2].copy_from_slice(b"MZ");
        mz_au3[32..40].copy_from_slice(b"AU3!EA06");
        assert_eq!(resolve_slice(&mz_au3), vec![ContentType::Pebin]);
    }

    #[test]
    fn mid_file_bytes_not_mistaken_for_eof_footer_without_tail() {
        // leveldb footer: 48 bytes ending with 0xDB4775248B80FB57 LE
        let mut leveldb_prefix = vec![0u8; 48];
        leveldb_prefix[40..48].copy_from_slice(&[0x57, 0xFB, 0x80, 0x8B, 0x24, 0x75, 0x47, 0xDB]);
        assert_eq!(magic::leveldb(&leveldb_prefix, 100, None), None);
        assert_eq!(
            magic::leveldb(&leveldb_prefix, 48, Some(&leveldb_prefix)),
            Some(ContentType::Leveldb)
        );

        // rocksdb footer: 53 bytes ending with ROCKSDB_BLOCK_MAGIC_LE
        let mut rocksdb_prefix = vec![0u8; 53];
        rocksdb_prefix[45..53].copy_from_slice(&[0x75, 0x3F, 0x6B, 0x98, 0xF7, 0x85, 0xB2, 0x88]);
        assert_eq!(magic::rocksdb(&rocksdb_prefix, 100, None), None);
        assert_eq!(
            magic::rocksdb(&rocksdb_prefix, 53, Some(&rocksdb_prefix)),
            Some(ContentType::Rocksdb)
        );

        // orc: starts with b"ORC\x82", postscript at the end of prefix
        let mut orc_prefix = vec![0u8; 64];
        orc_prefix[..4].copy_from_slice(b"ORC\x82");
        orc_prefix[55..58].copy_from_slice(b"ORC");
        orc_prefix[63] = 4;
        assert_eq!(magic::orc(&orc_prefix, 1000, None), None);
        assert_eq!(magic::orc(&orc_prefix, 64, Some(&orc_prefix)), Some(ContentType::Orc));

        // pythonpar: shebang without local ZIP header, but EOCD in prefix
        let mut pypar_prefix = vec![0u8; 64];
        pypar_prefix[..22].copy_from_slice(b"#!/usr/bin/env python\n");
        pypar_prefix[30..34].copy_from_slice(b"PK\x05\x06");
        assert_eq!(magic::pythonpar(&pypar_prefix, 1000, None), None);
        assert_eq!(
            magic::pythonpar(&pypar_prefix, 64, Some(&pypar_prefix)),
            Some(ContentType::Pythonpar)
        );
    }

    #[test]
    fn joda_tz_kdm_and_clarion_mem_verifiers() {
        // Joda-Time PrecalculatedZone ('P') and CachedDateTimeZone ('C' with DSTZone tail).
        let mut joda_p = Vec::new();
        joda_p.extend_from_slice(&[b'P', 0x00, 0x02]); // tag 'P', pool_size = 2
        joda_p.extend_from_slice(b"\x00\x03UTC\x00\x03LMT");
        joda_p.extend_from_slice(&1u32.to_be_bytes()); // 1 transition
        joda_p.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // millis, wall, std, nameIdx=0
        joda_p.push(0x00); // has_tail = 0
        assert_eq!(resolve_slice(&joda_p), vec![ContentType::JodaTz]);

        let mut joda_c = joda_p.clone();
        joda_c[0] = b'C';
        *joda_c.last_mut().unwrap() = 0x01; // has_tail = 1 (DSTZone)
        joda_c.push(0x00); // stdOffset = 0
        // start Recurrence: mode='w', month=3, dom=-1, dow=7, advance=0, millis=1h, "CEST", save=1h
        joda_c.extend_from_slice(&[b'w', 3, 0xFF, 7, 0, 0x02]);
        joda_c.extend_from_slice(b"\x00\x04CEST");
        joda_c.push(0x02);
        // end Recurrence: mode='w', month=10, dom=-1, dow=7, advance=0, millis=1h, "CET", save=0
        joda_c.extend_from_slice(&[b'w', 10, 0xFF, 7, 0, 0x02]);
        joda_c.extend_from_slice(b"\x00\x03CET");
        joda_c.push(0x00);
        assert_eq!(resolve_slice(&joda_c), vec![ContentType::JodaTz]);

        // Trailing garbage, truncation, or FixedDateTimeZone ('F') must not match.
        let mut joda_extra = joda_p.clone();
        joda_extra.push(0x00);
        assert!(resolve_slice(&joda_extra).is_empty());
        assert!(resolve_slice(&joda_c[..joda_c.len() - 1]).is_empty());
        let mut joda_f = joda_p.clone();
        joda_f[0] = b'F';
        assert!(resolve_slice(&joda_f).is_empty());

        // Ken's Digital Music (.kdm) structural invariants.
        let kdm = std::fs::read("../../tests_data/resolvers/fixtures/audio/kens_digital_kdm.kdm")
            .unwrap();
        let nnotes = u32::from_le_bytes(kdm[4..8].try_into().unwrap()) as usize;
        let ntracks = u32::from_le_bytes(kdm[8..12].try_into().unwrap()) as usize;
        let hdr_end = 12 + 4 * ntracks;

        let mut bad_quant = kdm.clone();
        bad_quant[12 + ntracks] = 0; // trquant[0] == 0
        assert!(resolve_slice(&bad_quant).is_empty());

        let mut zero_times = kdm.clone();
        zero_times[hdr_end..hdr_end + nnotes * 4].fill(0);
        assert!(resolve_slice(&zero_times).is_empty());

        let mut bad_track = kdm.clone();
        bad_track[hdr_end + nnotes * 4] = ntracks as u8; // nttrack[0] >= ntracks
        assert!(resolve_slice(&bad_track).is_empty());

        // Clarion for DOS Memo File (.mem): 6 + 256*N layout, free-list integrity, text payload.
        let mut mem_ok = vec![0u8; 262];
        mem_ok[..2].copy_from_slice(b"M3");
        mem_ok[10..15].copy_from_slice(b"hello");
        assert_eq!(resolve_slice(&mem_ok), vec![ContentType::ClarionMem]);

        // Multi-block file with firstdel > 255 (valid 1-based block index within num_blocks).
        let mut mem_large = vec![0u8; 6 + 300 * 256];
        mem_large[..2].copy_from_slice(b"M3");
        mem_large[2..6].copy_from_slice(&300u32.to_le_bytes());
        mem_large[10..15].copy_from_slice(b"hello");
        assert_eq!(resolve_slice(&mem_large), vec![ContentType::ClarionMem]);

        // Wrong size, all-zero payload, binary control byte, out-of-range firstdel, and cycles.
        assert!(resolve_slice(&mem_ok[..48]).is_empty());

        let mut mem_zero = vec![0u8; 262];
        mem_zero[..2].copy_from_slice(b"M3");
        assert!(resolve_slice(&mem_zero).is_empty());

        let mut mem_ctrl = mem_ok.clone();
        mem_ctrl[16] = 0x01;
        assert!(resolve_slice(&mem_ctrl).is_empty());

        let mut mem_oob = mem_ok.clone();
        mem_oob[2..6].copy_from_slice(&2u32.to_le_bytes()); // firstdel=2 > num_blocks=1
        assert!(resolve_slice(&mem_oob).is_empty());

        let mut mem_self_loop = mem_ok.clone();
        mem_self_loop[2..6].copy_from_slice(&1u32.to_le_bytes());
        mem_self_loop[6..10].copy_from_slice(&1u32.to_le_bytes()); // block 1 -> 1
        assert!(resolve_slice(&mem_self_loop).is_empty());

        let mut mem_cycle = vec![0u8; 6 + 2 * 256];
        mem_cycle[..2].copy_from_slice(b"M3");
        mem_cycle[2..6].copy_from_slice(&1u32.to_le_bytes()); // firstdel = 1
        mem_cycle[6..10].copy_from_slice(&2u32.to_le_bytes()); // block 1 -> 2
        mem_cycle[10..15].copy_from_slice(b"hello");
        mem_cycle[262..266].copy_from_slice(&1u32.to_le_bytes()); // block 2 -> 1
        assert!(resolve_slice(&mem_cycle).is_empty());
    }

    #[test]
    fn high_cardinality_overlap_and_disambiguation_tests() {
        // 1. 00 00 02 00 3-way overlap: Lotus 1-2-3 vs Quattro Pro vs TGA vs invalid
        let mut wk1 = vec![0u8; 22];
        wk1[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x06, 0x04]); // BOF
        wk1[6..10].copy_from_slice(&[0x06, 0x00, 0x08, 0x00]); // RANGE (len 8)
        wk1[18..22].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]); // EOF
        let (cts, meta) = resolve_slice_with_metadata(&wk1);
        assert_eq!(cts, vec![ContentType::_123]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/114"));

        let mut wk4 = vec![0u8; 34];
        wk4[..8].copy_from_slice(&[0x00, 0x00, 0x1A, 0x00, 0x02, 0x10, 0x04, 0x00]); // 3D BOF
        wk4[30..34].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]); // EOF
        let (cts, meta) = resolve_slice_with_metadata(&wk4);
        assert_eq!(cts, vec![ContentType::_123]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/116"));

        let mut lotus97 = vec![0u8; 34];
        lotus97[..8].copy_from_slice(&[0x00, 0x00, 0x1A, 0x00, 0x03, 0x10, 0x04, 0x00]);
        lotus97[30..34].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]);
        let (cts, meta) = resolve_slice_with_metadata(&lotus97);
        assert_eq!(cts, vec![ContentType::_123]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1452"));

        let mut wq1 = vec![0u8; 22];
        wq1[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x20, 0x51]); // BOF
        wq1[6..10].copy_from_slice(&[0x06, 0x00, 0x08, 0x00]); // RANGE (len 8)
        wq1[18..22].copy_from_slice(&[0x01, 0x00, 0x00, 0x00]); // EOF
        let (cts, meta) = resolve_slice_with_metadata(&wq1);
        assert_eq!(cts, vec![ContentType::Quattropro]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/121"));

        let mut wb2 = wq1.clone();
        wb2[4..6].copy_from_slice(&[0x02, 0x10]); // WB2
        let (cts, meta) = resolve_slice_with_metadata(&wb2);
        assert_eq!(cts, vec![ContentType::Quattropro]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("Quattro Pro (WB2)"));
        assert!(!meta.contains_key("pronom_puid"));

        // Zero-padded 6-byte prefixes (including `(0u16, 2u16, 4096u16)` LE) must be rejected.
        let mut bare_wk1 = vec![0u8; 32];
        bare_wk1[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x06, 0x04]);
        assert!(resolve_slice(&bare_wk1).is_empty());

        let mut bare_wq1 = vec![0u8; 32];
        bare_wq1[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x00, 0x10]);
        assert!(resolve_slice(&bare_wq1).is_empty());

        let mut bare_wk4 = vec![0u8; 40];
        bare_wk4[..8].copy_from_slice(&[0x00, 0x00, 0x1A, 0x00, 0x02, 0x10, 0x04, 0x00]);
        assert!(resolve_slice(&bare_wk4).is_empty());

        // Small (<= PREFIX_LIMIT) BIFF files with valid records but no EOF record must be rejected.
        let mut unterminated_wk1 = vec![0u8; 30];
        unterminated_wk1[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x06, 0x04]); // BOF
        unterminated_wk1[6..10].copy_from_slice(&[0x06, 0x00, 0x08, 0x00]); // RANGE (len 8 -> 18)
        unterminated_wk1[18..22].copy_from_slice(&[0x02, 0x00, 0x08, 0x00]); // rec 2 (len 8 -> 30)
        assert!(resolve_slice(&unterminated_wk1).is_empty());

        // Large (> PREFIX_LIMIT) BIFF file with only 2 records before jumping past PREFIX_LIMIT
        // is rejected (guards against binary headers starting with `(0u16, 2u16, 4096u16)`).
        let mut two_rec_large = vec![0u8; PREFIX_LIMIT + 64];
        two_rec_large[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x00, 0x10]); // Quattro BOF
        two_rec_large[6..10].copy_from_slice(&[0x06, 0x00, 0x08, 0x00]); // rec 1 (len 8 -> 18)
        two_rec_large[18..22].copy_from_slice(&[0x02, 0x00, 0x00, 0x10]); // rec 2 (len 4096 -> 4118)
        assert!(resolve_slice(&two_rec_large).is_empty());

        // Large (> PREFIX_LIMIT) BIFF file with >= 4 records extending past PREFIX_LIMIT (and
        // leaving room for the trailing 4-byte EOF record) is accepted.
        let mut large_wk1 = vec![0u8; PREFIX_LIMIT + 64];
        large_wk1[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x06, 0x04]); // BOF
        large_wk1[6..10].copy_from_slice(&[0x06, 0x00, 0x08, 0x00]); // RANGE (len 8 -> 18)
        large_wk1[18..22].copy_from_slice(&[0x02, 0x00, 0x01, 0x00]); // CALCMODE (len 1 -> 23)
        large_wk1[23..27].copy_from_slice(&[0x03, 0x00, 0x01, 0x00]); // CALCORDER (len 1 -> 28)
        large_wk1[28..32].copy_from_slice(&[0x04, 0x00, 0x00, 0x10]); // rec 4 (len 4096 -> 4128)
        assert_eq!(resolve_slice(&large_wk1), vec![ContentType::_123]);

        // If the record chain leaves fewer than 4 bytes for the trailing EOF record, reject.
        assert!(resolve_slice(&large_wk1[..4131]).is_empty());

        let mut tga_truecolor = vec![0u8; 18 + 4 * 4 * 3];
        tga_truecolor[2] = 2; // uncompressed true-color -> 00 00 02 00
        tga_truecolor[12..14].copy_from_slice(&4u16.to_le_bytes());
        tga_truecolor[14..16].copy_from_slice(&4u16.to_le_bytes());
        tga_truecolor[16] = 24;
        assert_eq!(resolve_slice(&tga_truecolor), vec![ContentType::Tga]);

        let mut bad_bof = vec![0u8; 32];
        bad_bof[..6].copy_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x99, 0x99]);
        assert!(resolve_slice(&bad_bof).is_empty());

        // 2. 04 00 00 00 overlap: Electron ASAR vs Chromium PAK v4 (and v5)
        let json_hdr = br#"{"files":{}}"#;
        let mut asar = Vec::new();
        asar.extend_from_slice(&4u32.to_le_bytes());
        asar.extend_from_slice(&20u32.to_le_bytes());
        asar.extend_from_slice(&16u32.to_le_bytes());
        asar.extend_from_slice(&(json_hdr.len() as u32).to_le_bytes());
        asar.extend_from_slice(json_hdr);
        asar.resize(32, 0);
        assert_eq!(resolve_slice(&asar), vec![ContentType::Asar]);

        let mut pak4 = vec![0u8; 64];
        pak4[0..4].copy_from_slice(&4u32.to_le_bytes()); // version 4
        pak4[4..8].copy_from_slice(&1u32.to_le_bytes()); // resource_count = 1
        pak4[8] = 1; // encoding = UTF-8
        pak4[9..11].copy_from_slice(&100u16.to_le_bytes()); // id
        pak4[11..15].copy_from_slice(&21u32.to_le_bytes()); // offset = 9 + 2*6 = 21
        pak4[15..17].copy_from_slice(&0u16.to_le_bytes()); // sentinel id
        pak4[17..21].copy_from_slice(&64u32.to_le_bytes()); // end offset == size
        assert_eq!(resolve_slice(&pak4), vec![ContentType::ChromiumPak]);

        let mut pak5 = vec![0u8; 64];
        pak5[0..4].copy_from_slice(&5u32.to_le_bytes()); // version 5
        pak5[4] = 1; // encoding = UTF-8
        pak5[8..10].copy_from_slice(&1u16.to_le_bytes()); // resource_count = 1
        pak5[10..12].copy_from_slice(&0u16.to_le_bytes()); // alias_count = 0
        pak5[12..14].copy_from_slice(&100u16.to_le_bytes());
        pak5[14..18].copy_from_slice(&24u32.to_le_bytes()); // offset = 12 + 2*6 = 24
        pak5[18..20].copy_from_slice(&0u16.to_le_bytes());
        pak5[20..24].copy_from_slice(&64u32.to_le_bytes());
        assert_eq!(resolve_slice(&pak5), vec![ContentType::ChromiumPak]);

        // 3. DirectX shader container (DXBC / DXIL subformat disambiguation)
        let make_dxbc = |tag: &[u8; 4]| {
            let mut buf = vec![0u8; 64];
            buf[0..4].copy_from_slice(b"DXBC");
            buf[20..24].copy_from_slice(&1u32.to_le_bytes()); // version = 1.0
            buf[24..28].copy_from_slice(&64u32.to_le_bytes()); // total_size = 64
            buf[28..32].copy_from_slice(&1u32.to_le_bytes()); // chunk_count = 1
            buf[32..36].copy_from_slice(&36u32.to_le_bytes()); // chunk[0] offset = 36
            buf[36..40].copy_from_slice(tag);
            buf
        };
        for tag in [b"SHEX", b"RDEF"] {
            let (cts, meta) = resolve_slice_with_metadata(&make_dxbc(tag));
            assert_eq!(cts, vec![ContentType::Dxbc]);
            assert_eq!(meta.get("subformat").map(String::as_str), Some("DirectX Bytecode (DXBC)"));
        }
        for tag in [b"DXIL", b"ILDB", b"ILDN", b"PSV0", b"RDAT", b"HASH"] {
            let (cts, meta) = resolve_slice_with_metadata(&make_dxbc(tag));
            assert_eq!(cts, vec![ContentType::Dxbc]);
            assert_eq!(
                meta.get("subformat").map(String::as_str),
                Some("DirectX Intermediate Language (DXIL)"),
            );
        }
        assert!(resolve_slice(&make_dxbc(b"XXXX")).is_empty());

        // Non-zero minor version is rejected.
        let mut bad_dxbc_ver = make_dxbc(b"SHEX");
        bad_dxbc_ver[22..24].copy_from_slice(&1u16.to_le_bytes());
        assert!(resolve_slice(&bad_dxbc_ver).is_empty());

        // An early DXIL chunk must not bypass bounds checks on later parts.
        let mut bad_dxil_part = vec![0u8; 64];
        bad_dxil_part[0..4].copy_from_slice(b"DXBC");
        bad_dxil_part[20..24].copy_from_slice(&1u32.to_le_bytes());
        bad_dxil_part[24..28].copy_from_slice(&64u32.to_le_bytes());
        bad_dxil_part[28..32].copy_from_slice(&2u32.to_le_bytes());
        bad_dxil_part[32..36].copy_from_slice(&40u32.to_le_bytes()); // part 0: DXIL
        bad_dxil_part[36..40].copy_from_slice(&999u32.to_le_bytes()); // part 1: out of bounds
        bad_dxil_part[40..44].copy_from_slice(b"DXIL");
        assert!(resolve_slice(&bad_dxil_part).is_empty());

        // Large DXIL shader whose DXIL chunk lies past PREFIX_LIMIT resolves as `dxbc` without
        // falsely attaching the SM4/SM5 DXBC subformat.
        let mut large_dxil = vec![0u8; 6000];
        large_dxil[0..4].copy_from_slice(b"DXBC");
        large_dxil[20..24].copy_from_slice(&1u32.to_le_bytes());
        large_dxil[24..28].copy_from_slice(&6000u32.to_le_bytes());
        large_dxil[28..32].copy_from_slice(&2u32.to_le_bytes());
        large_dxil[32..36].copy_from_slice(&40u32.to_le_bytes()); // part 0: shared RDEF
        large_dxil[36..40].copy_from_slice(&4148u32.to_le_bytes()); // part 1: DXIL (> 4096 B)
        large_dxil[40..44].copy_from_slice(b"RDEF");
        large_dxil[44..48].copy_from_slice(&4100u32.to_le_bytes());
        large_dxil[4148..4152].copy_from_slice(b"DXIL");
        let (cts, meta) = resolve_slice_with_metadata(&large_dxil);
        assert_eq!(cts, vec![ContentType::Dxbc]);
        assert!(!meta.contains_key("subformat"));

        // 4. "MIME" overlap: freedesktop_mime_magic vs MHTML/EML
        let mime_magic = b"MIME-Magic\x00\n[50:application/pdf]\n>0=\x00\x04%PDF\n";
        assert_eq!(resolve_slice(mime_magic), vec![ContentType::FreedesktopMimeMagic]);
        let mht_doc =
            b"MIME-Version: 1.0\r\nContent-Type: multipart/related; boundary=\"b\"\r\n\r\n--b\r\n";
        assert_eq!(resolve_slice(mht_doc), vec![ContentType::Mht]);

        // 5. FF 0A overlap: Delphi 1 16-bit DFM resource vs JXL, plus TPF0 flags & UTF-8 guard
        let mut dfm16 = Vec::new();
        dfm16.extend_from_slice(&[0xFF, 0x0A, 0x00]);
        dfm16.extend_from_slice(b"TMAINFORM\0");
        dfm16.extend_from_slice(&[0x10, 0x30, 0x20, 0x00, 0x00, 0x00]);
        dfm16.extend_from_slice(b"TPF0\x09TMainForm\x08MainForm");
        assert_eq!(resolve_slice(&dfm16), vec![ContentType::Dfm]);

        // Plain UTF-8 text starting with "TPF0\nIdentifier..." must be rejected.
        assert!(resolve_slice("TPF0\nIdentifier\t— notes\n".as_bytes()).is_empty());

        // TFilerFlags with ffInherited (0xF1), and ffChildPos (0xF2) with vaInt8/16/32.
        let dfm_inherited = b"TPF0\xF1\x09TMainForm\x08MainForm\x00\x00";
        assert_eq!(resolve_slice(dfm_inherited), vec![ContentType::Dfm]);
        let mut dfm_childpos = b"TPF0\xF2\x02\x01\x09TMainForm\x08MainForm\x00\x00".to_vec();
        assert_eq!(resolve_slice(&dfm_childpos), vec![ContentType::Dfm]);
        let dfm_childpos16 = b"TPF0\xF3\x03\x01\x00\x09TMainForm\x08MainForm\x00\x00";
        assert_eq!(resolve_slice(dfm_childpos16), vec![ContentType::Dfm]);
        let dfm_childpos32 = b"TPF0\xF6\x04\x01\x00\x00\x00\x09TMainForm\x08MainForm\x00\x00";
        assert_eq!(resolve_slice(dfm_childpos32), vec![ContentType::Dfm]);
        dfm_childpos[5] = 0x09; // invalid TValueType tag for ChildPos
        assert!(resolve_slice(&dfm_childpos).is_empty());

        // 6. Android Boot Image: v0-v2 (including legacy Qualcomm dt_size), v3-v4, and VNDRBOOT
        let mut boot_v2 = vec![0u8; 2048];
        boot_v2[0..8].copy_from_slice(b"ANDROID!");
        boot_v2[36..40].copy_from_slice(&2048u32.to_le_bytes());
        boot_v2[40..44].copy_from_slice(&2u32.to_le_bytes());
        assert_eq!(resolve_slice(&boot_v2), vec![ContentType::AndroidBoot]);

        let mut boot_qcom_v0 = vec![0u8; 4096];
        boot_qcom_v0[0..8].copy_from_slice(b"ANDROID!");
        boot_qcom_v0[36..40].copy_from_slice(&2048u32.to_le_bytes());
        boot_qcom_v0[40..44].copy_from_slice(&1024u32.to_le_bytes()); // dt_size < size
        assert_eq!(resolve_slice(&boot_qcom_v0), vec![ContentType::AndroidBoot]);
        boot_qcom_v0[40..44].copy_from_slice(&8192u32.to_le_bytes()); // dt_size > size
        assert!(resolve_slice(&boot_qcom_v0).is_empty());

        let mut boot_v4 = vec![0u8; 2048];
        boot_v4[0..8].copy_from_slice(b"ANDROID!");
        boot_v4[20..24].copy_from_slice(&1584u32.to_le_bytes());
        boot_v4[24..28].copy_from_slice(&0u32.to_le_bytes());
        boot_v4[40..44].copy_from_slice(&4u32.to_le_bytes());
        assert_eq!(resolve_slice(&boot_v4), vec![ContentType::AndroidBoot]);

        let mut vndr = vec![0u8; 2048];
        vndr[0..8].copy_from_slice(b"VNDRBOOT");
        vndr[8..12].copy_from_slice(&3u32.to_le_bytes());
        vndr[12..16].copy_from_slice(&4096u32.to_le_bytes());
        assert_eq!(resolve_slice(&vndr), vec![ContentType::AndroidBoot]);

        // 7. StuffIt classic, v5 banner, and StuffIt X (plus per-variant PRONOM metadata)
        let sit_classic = b"SIT!\x00\x01\x00\x00\x00\x16rLau\x01\x00";
        let (cts, meta) = resolve_slice_with_metadata(sit_classic);
        assert_eq!(cts, vec![ContentType::Sit]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("StuffIt (classic)"));
        assert!(!meta.contains_key("pronom_puid"));

        let mut sit_v5 = vec![0u8; 100];
        sit_v5[0..16].copy_from_slice(b"StuffIt (c)1997-");
        sit_v5[80] = 0x1A;
        sit_v5[82] = 5;
        let (cts, meta) = resolve_slice_with_metadata(&sit_v5);
        assert_eq!(cts, vec![ContentType::Sit]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/639"));

        let sitx = b"StuffIt!\x01\x00\x00\x00\x00\x00\x00\x00";
        let (cts, meta) = resolve_slice_with_metadata(sitx);
        assert_eq!(cts, vec![ContentType::Sitx]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/399"));
        let sitx_alt = b"StuffIt?\x00\x00\x05\x00\x00\x00\x00\x00";
        assert_eq!(resolve_slice(sitx_alt), vec![ContentType::Sitx]);

        // Plain ASCII / UTF-8 / Latin-1 text starting with "StuffIt!" or "StuffIt?", and bare
        // "SIT5\x05" headers must be rejected.
        assert!(resolve_slice("StuffIt? — What is it?".as_bytes()).is_empty());
        assert!(resolve_slice("StuffIt! — What is it?".as_bytes()).is_empty());
        assert!(resolve_slice("StuffIt? 123456—foo".as_bytes()).is_empty());
        assert!(resolve_slice(b"StuffIt!\nPlain ASCII text.").is_empty());
        assert!(resolve_slice(b"StuffIt?\tPlain ASCII text.").is_empty());
        assert!(resolve_slice(b"StuffIt? caf\xe9 au lait and prose").is_empty());
        assert!(resolve_slice(b"SIT5\x05\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00").is_empty());

        // 8. IPS & IPS32 large-file tail validation (> PREFIX_LIMIT) and EBP JSON trailer
        let mut big_ips = vec![0u8; 12_000];
        big_ips[0..5].copy_from_slice(b"PATCH");
        big_ips[5..8].copy_from_slice(&[0x00, 0x00, 0x10]); // hunk 1 offset
        big_ips[8..10].copy_from_slice(&11_987u16.to_be_bytes()); // -> pos = 11_997 (> 4096 B)
        let len = big_ips.len();
        big_ips[len - 3..].copy_from_slice(b"EOF");
        assert_eq!(resolve_slice(&big_ips), vec![ContentType::IpsPatch]);
        // Without a tail window on a > PREFIX_LIMIT input, ips_patch must not accept.
        assert_eq!(
            magic::ips_patch(
                &big_ips[..PREFIX_LIMIT],
                &magic::Ctx {
                    prefix: &big_ips[..PREFIX_LIMIT],
                    size: len as u64,
                    tail: None,
                    path: None,
                },
            ),
            None
        );

        big_ips[len - 3..].copy_from_slice(b"BAD");
        assert!(resolve_slice(&big_ips).is_empty());

        // A hunk that swallows the final 3 bytes leaves no room for an EOF sentinel.
        let mut swallowed_eof_ips = vec![0u8; 12_000];
        swallowed_eof_ips[0..5].copy_from_slice(b"PATCH");
        swallowed_eof_ips[5..8].copy_from_slice(&[0x00, 0x00, 0x10]);
        swallowed_eof_ips[8..10].copy_from_slice(&11_990u16.to_be_bytes()); // 10 + 11_990 == 12_000
        swallowed_eof_ips[11_997..].copy_from_slice(b"EOF");
        assert!(resolve_slice(&swallowed_eof_ips).is_empty());

        let mut ips32 = vec![0u8; 20];
        ips32[0..5].copy_from_slice(b"IPS32");
        ips32[5..9].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        ips32[9..11].copy_from_slice(&5u16.to_be_bytes());
        ips32[16..20].copy_from_slice(b"EEOF");
        assert_eq!(resolve_slice(&ips32), vec![ContentType::IpsPatch]);

        let mut ebp = vec![0u8; 64];
        ebp[0..5].copy_from_slice(b"PATCH");
        ebp[5..8].copy_from_slice(&[0x00, 0x00, 0x01]);
        ebp[8..10].copy_from_slice(&4u16.to_be_bytes());
        let trailer = br#"EOF{"title":"demo"}"#;
        ebp[14..14 + trailer.len()].copy_from_slice(trailer);
        ebp.truncate(14 + trailer.len());
        assert_eq!(resolve_slice(&ebp), vec![ContentType::IpsPatch]);

        // Unclosed EBP JSON trailer (missing '}') must be rejected.
        let unclosed_ebp = &ebp[..ebp.len() - 1];
        assert!(resolve_slice(unclosed_ebp).is_empty());

        // In-prefix EBP JSON also works when `ctx.tail` is None and `size == prefix.len()`.
        assert_eq!(
            magic::ips_patch(
                &ebp,
                &magic::Ctx { prefix: &ebp, size: ebp.len() as u64, tail: None, path: None },
            ),
            Some(ContentType::IpsPatch),
        );

        // Oversized (> 2048 B) or binary EBP JSON trailers must be rejected.
        let mut huge_ebp = vec![0u8; 3000];
        huge_ebp[0..5].copy_from_slice(b"PATCH");
        huge_ebp[5..8].copy_from_slice(&[0x00, 0x00, 0x01]);
        huge_ebp[8..10].copy_from_slice(&4u16.to_be_bytes());
        huge_ebp[14..18].copy_from_slice(b"EOF{");
        *huge_ebp.last_mut().unwrap() = b'}';
        assert!(resolve_slice(&huge_ebp).is_empty());

        let mut bin_ebp = ebp.clone();
        bin_ebp[18] = 0xFF; // invalid UTF-8 inside EBP trailer
        assert!(resolve_slice(&bin_ebp).is_empty());

        // EBP whose "EOF" lands right at PREFIX_LIMIT (4093..4096) with '{' at 4096.
        let mut boundary_ebp = vec![0u8; PREFIX_LIMIT + 16];
        boundary_ebp[0..5].copy_from_slice(b"PATCH");
        boundary_ebp[5..8].copy_from_slice(&[0x00, 0x00, 0x01]);
        boundary_ebp[8..10].copy_from_slice(&(4083u16).to_be_bytes()); // 10 + 4083 = 4093
        boundary_ebp[4093..4096].copy_from_slice(b"EOF");
        boundary_ebp[4096..4112].copy_from_slice(br#"{"title":"demo"}"#);
        assert_eq!(resolve_slice(&boundary_ebp), vec![ContentType::IpsPatch]);

        // Non-'{' at 4096 with a later "EOF12}" in tail must not satisfy the boundary EBP check.
        let mut bad_boundary_ebp = boundary_ebp.clone();
        bad_boundary_ebp[4096..4112].copy_from_slice(b"XXXXXXXXXXEOF12}");
        assert!(resolve_slice(&bad_boundary_ebp).is_empty());

        // 9. Java Pack200 UNSIGNED5 versions (150.7, 160.1, 170.0/170.1, 171.0)
        for (major, minor) in [(150u8, 7u8), (160, 1), (170, 0), (170, 1), (171, 0)] {
            let mut p200 = vec![0u8; 32];
            p200[0..6].copy_from_slice(&[0xCA, 0xFE, 0xD0, 0x0D, minor, major]);
            assert_eq!(resolve_slice(&p200), vec![ContentType::JavaPack200]);
        }
        for (major, minor) in [(100u8, 7u8), (170, 7), (150, 1)] {
            let mut p200 = vec![0u8; 32];
            p200[0..6].copy_from_slice(&[0xCA, 0xFE, 0xD0, 0x0D, minor, major]);
            assert!(resolve_slice(&p200).is_empty());
        }

        // 9b. Atari TOS odd TEXT length & relocation room, Amiga Hunk first block ID, and AMR
        let mut odd_tos = vec![0u8; 36];
        odd_tos[0..2].copy_from_slice(&[0x60, 0x1A]);
        odd_tos[2..6].copy_from_slice(&1u32.to_be_bytes());
        assert!(resolve_slice(&odd_tos).is_empty());

        // Atari TOS with absflag == 0 requires room for the 4-byte relocation terminator.
        let mut tight_tos = vec![0u8; 32];
        tight_tos[0..2].copy_from_slice(&[0x60, 0x1A]);
        tight_tos[2..6].copy_from_slice(&4u32.to_be_bytes()); // payload == 32, no reloc room
        assert!(resolve_slice(&tight_tos).is_empty());
        tight_tos[26..28].copy_from_slice(&1u16.to_be_bytes()); // absflag == 1 (no relocs)
        assert_eq!(resolve_slice(&tight_tos), vec![ContentType::AtariTos]);

        // Amiga Hunk requires a valid first hunk ID after the hunk size table.
        let mut bad_hunk = vec![0u8; 64];
        bad_hunk[0..4].copy_from_slice(&[0x00, 0x00, 0x03, 0xF3]);
        bad_hunk[8..12].copy_from_slice(&1u32.to_be_bytes());
        assert!(resolve_slice(&bad_hunk).is_empty()); // @24..28 == 0x00000000
        bad_hunk[24..28].copy_from_slice(&0x0000_03E9u32.to_be_bytes()); // HUNK_CODE
        assert_eq!(resolve_slice(&bad_hunk), vec![ContentType::AmigaHunk]);

        // Novell NetWare NLM accepts compressed flag (0x84) and rejects "Packed File " & bad headers.
        assert!(resolve_slice(b"Packed File notes.txt   \x1a").is_empty());
        let mut packed_nlm = vec![0u8; 130];
        packed_nlm[0..12].copy_from_slice(b"Packed File ");
        packed_nlm[24] = 0x1A;
        assert!(resolve_slice(&packed_nlm).is_empty());

        let mut comp_nlm = vec![0u8; 130];
        comp_nlm[0..24].copy_from_slice(b"NetWare Loadable Module\x1A");
        comp_nlm[24..28].copy_from_slice(&0x84u32.to_le_bytes());
        comp_nlm[28] = 8;
        assert_eq!(resolve_slice(&comp_nlm), vec![ContentType::NetwareNlm]);
        comp_nlm[24..28].copy_from_slice(&0u32.to_le_bytes()); // invalid version 0
        assert!(resolve_slice(&comp_nlm).is_empty());
        comp_nlm[24..28].copy_from_slice(&4u32.to_le_bytes());
        comp_nlm[28] = 13; // moduleName length > 12
        assert!(resolve_slice(&comp_nlm).is_empty());

        let amr_wb_mc_hdr_only = b"#!AMR-WB_MC1.0\n";
        assert!(resolve_slice(amr_wb_mc_hdr_only).is_empty());
        let mut amr_wb_mc = b"#!AMR-WB_MC1.0\n".to_vec();
        amr_wb_mc.extend_from_slice(&[b'|'; 25]); // ASCII bytes in @15..40
        amr_wb_mc.push(0x00); // binary frame byte at @40 (within hdr_len + 32)
        let (cts, meta) = resolve_slice_with_metadata(&amr_wb_mc);
        assert_eq!(cts, vec![ContentType::Amr]);
        assert!(!meta.contains_key("pronom_puid"));

        let amr_wb = b"#!AMR-WB\n\x00\x00\x00\x00";
        let (cts, meta) = resolve_slice_with_metadata(amr_wb);
        assert_eq!(cts, vec![ContentType::Amr]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/954"));

        // 10. Windows Prefetch (MAM compressed & SCCA uncompressed, including Windows 11 v31)
        let mut pf_mam = vec![0u8; 32];
        pf_mam[0..4].copy_from_slice(b"MAM\x04");
        pf_mam[4..8].copy_from_slice(&4096u32.to_le_bytes());
        assert_eq!(resolve_slice(&pf_mam), vec![ContentType::Prefetch]);

        for ver in [17u32, 23, 26, 30, 31] {
            let mut pf_scca = vec![0u8; 84];
            pf_scca[0..4].copy_from_slice(&ver.to_le_bytes());
            pf_scca[4..8].copy_from_slice(b"SCCA");
            pf_scca[12..16].copy_from_slice(&84u32.to_le_bytes());
            assert_eq!(resolve_slice(&pf_scca), vec![ContentType::Prefetch]);
        }

        // Uncompressed SCCA with mismatched file size or < 84 bytes is rejected.
        let mut pf_scca = vec![0u8; 84];
        pf_scca[0..4].copy_from_slice(&26u32.to_le_bytes());
        pf_scca[4..8].copy_from_slice(b"SCCA");
        pf_scca[12..16].copy_from_slice(&84u32.to_le_bytes());
        let mut pf_bad_sz = pf_scca.clone();
        pf_bad_sz[12..16].copy_from_slice(&4096u32.to_le_bytes());
        assert!(resolve_slice(&pf_bad_sz).is_empty());
        assert!(resolve_slice(&pf_scca[..48]).is_empty());

        // 11. MPEG-PS pack headers (MPEG-1, MPEG-2), sequence header, and PSMF
        let mut mpeg1 = vec![0u8; 32];
        mpeg1[0..12].copy_from_slice(&[
            0x00, 0x00, 0x01, 0xBA, 0x21, 0x00, 0x01, 0x00, 0x01, 0x80, 0x00, 0x01,
        ]);
        mpeg1[12..16].copy_from_slice(&[0x00, 0x00, 0x01, 0xBB]);
        let (cts, meta) = resolve_slice_with_metadata(&mpeg1);
        assert_eq!(cts, vec![ContentType::Mpegps]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/385"));
        assert!(!meta.contains_key("loc_fdd"));

        // Zeroed marker bits after 00 00 01 BA must be rejected.
        let mut bad_mpeg = vec![0u8; 32];
        bad_mpeg[0..4].copy_from_slice(&[0x00, 0x00, 0x01, 0xBA]);
        bad_mpeg[16..20].copy_from_slice(&[0x00, 0x00, 0x01, 0xBB]);
        assert!(resolve_slice(&bad_mpeg).is_empty());

        let mut mpeg_seq = vec![0u8; 32];
        mpeg_seq[0..12].copy_from_slice(&[
            0x00, 0x00, 0x01, 0xB3, 0x2D, 0x01, 0xE0, 0x24, 0x00, 0x10, 0x20, 0x00,
        ]); // 720x480, aspect=2, fps=4, marker_bit=1
        mpeg_seq[12..16].copy_from_slice(&[0x00, 0x00, 0x01, 0xB8]); // GOP start code
        let (cts, meta) = resolve_slice_with_metadata(&mpeg_seq);
        assert_eq!(cts, vec![ContentType::Mpegps]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("MPEG Video Elementary Stream"));
        assert!(!meta.contains_key("pronom_puid"));
        mpeg_seq[10] = 0x00; // missing bitrate marker bit
        assert!(resolve_slice(&mpeg_seq).is_empty());

        let mut psmf = vec![0u8; 256];
        psmf[0..8].copy_from_slice(b"PSMF0015");
        psmf[8..12].copy_from_slice(&0x80u32.to_be_bytes());
        psmf[12..16].copy_from_slice(&0x80u32.to_be_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&psmf);
        assert_eq!(cts, vec![ContentType::Mpegps]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("PlayStation Portable PSMF"));
        assert!(!meta.contains_key("pronom_puid"));
        psmf[8..12].copy_from_slice(&0x1000u32.to_be_bytes()); // stream_off > size
        assert!(resolve_slice(&psmf).is_empty());

        // 12. Android binary XML (axml), ARSC, Roblox empty model, WordPro, and Blu-ray INDX
        let mut axml_ok = vec![0u8; 64];
        axml_ok[0..4].copy_from_slice(&[0x03, 0x00, 0x08, 0x00]); // RES_XML_TYPE, hdr=8
        axml_ok[4..8].copy_from_slice(&64u32.to_le_bytes()); // chunk_size == size
        axml_ok[8..10].copy_from_slice(&0x0001u16.to_le_bytes()); // RES_STRING_POOL_TYPE
        axml_ok[10..12].copy_from_slice(&28u16.to_le_bytes()); // sizeof(ResStringPool_header)
        axml_ok[12..16].copy_from_slice(&36u32.to_le_bytes()); // child size
        assert_eq!(resolve_slice(&axml_ok), vec![ContentType::Axml]);

        // Up to 3 bytes of trailing alignment padding is tolerated; more slack is rejected.
        let mut axml_pad = axml_ok.clone();
        axml_pad.extend_from_slice(&[0, 0, 0]);
        assert_eq!(resolve_slice(&axml_pad), vec![ContentType::Axml]);
        axml_pad.push(0);
        assert!(resolve_slice(&axml_pad).is_empty());

        // Wrong child headerSize (e.g. 16 instead of 28 for RES_STRING_POOL_TYPE) is rejected.
        let mut axml_bad_hdr = axml_ok.clone();
        axml_bad_hdr[10..12].copy_from_slice(&16u16.to_le_bytes());
        assert!(resolve_slice(&axml_bad_hdr).is_empty());

        // ARSC rejects wrong child headerSize (e.g. 16 instead of 28 for RES_STRING_POOL_TYPE).
        let mut arsc_bad = vec![0u8; 64];
        arsc_bad[0..4].copy_from_slice(&[0x02, 0x00, 0x0C, 0x00]);
        arsc_bad[4..8].copy_from_slice(&64u32.to_le_bytes());
        arsc_bad[8..12].copy_from_slice(&1u32.to_le_bytes());
        arsc_bad[12..14].copy_from_slice(&0x0001u16.to_le_bytes());
        arsc_bad[14..16].copy_from_slice(&16u16.to_le_bytes());
        arsc_bad[16..20].copy_from_slice(&36u32.to_le_bytes());
        assert!(resolve_slice(&arsc_bad).is_empty());

        // Empty Roblox RBXM model is accepted; non-zero reserved bytes are rejected.
        let mut empty_rbxm = vec![0u8; 32];
        empty_rbxm[0..16].copy_from_slice(b"<roblox!\x89\xff\r\n\x1a\n\x00\x00");
        assert_eq!(resolve_slice(&empty_rbxm), vec![ContentType::RobloxRbxm]);
        empty_rbxm[24] = 1;
        assert!(resolve_slice(&empty_rbxm).is_empty());

        // Negative checks for UnityFS, VCDIFF, PBZX, PFF2, DDS, and Jump List.
        let mut bad_unity = vec![0u8; 32];
        bad_unity[0..8].copy_from_slice(b"UnityFS\0");
        bad_unity[8..12].copy_from_slice(&10u32.to_be_bytes()); // out-of-range version
        bad_unity[12..16].copy_from_slice(b"5.x\0");
        assert!(resolve_slice(&bad_unity).is_empty());

        let mut bad_vcdiff = vec![0u8; 16];
        bad_vcdiff[0..4].copy_from_slice(&[0xD6, 0xC3, 0xC4, 0x00]);
        bad_vcdiff[4] = 0x08; // reserved flag bit set
        assert!(resolve_slice(&bad_vcdiff).is_empty());
        bad_vcdiff[4] = 0x01; // VCD_DECOMPRESS
        bad_vcdiff[5] = 99; // unknown secondary compressor ID
        assert!(resolve_slice(&bad_vcdiff).is_empty());

        let mut pbzx_buf = vec![0u8; 64];
        pbzx_buf[0..4].copy_from_slice(b"pbzx");
        pbzx_buf[4..12].copy_from_slice(&0x0100_0000u64.to_be_bytes());
        pbzx_buf[12..20].copy_from_slice(&32u64.to_be_bytes()); // uncomp_sz
        pbzx_buf[20..28].copy_from_slice(&16u64.to_be_bytes()); // comp_sz < uncomp_sz
        assert!(resolve_slice(&pbzx_buf).is_empty()); // missing XZ magic at @28
        pbzx_buf[20..28].copy_from_slice(&32u64.to_be_bytes()); // stored uncompressed chunk
        assert_eq!(resolve_slice(&pbzx_buf), vec![ContentType::Pbzx]);

        let mut bad_pff2 = vec![0u8; 32];
        bad_pff2[0..12].copy_from_slice(b"FILE\x00\x00\x00\x04PFF2");
        bad_pff2[12..16].copy_from_slice(b"name"); // lowercase section tag rejected
        assert!(resolve_slice(&bad_pff2).is_empty());

        let mut bad_dds = vec![0u8; 128];
        bad_dds[0..4].copy_from_slice(b"DDS ");
        bad_dds[4..8].copy_from_slice(&124u32.to_le_bytes());
        bad_dds[76..80].copy_from_slice(&16u32.to_le_bytes()); // wrong DDS_PIXELFORMAT.dwSize
        assert!(resolve_slice(&bad_dds).is_empty());

        let mut jl = vec![0u8; 64];
        jl[0..4].copy_from_slice(&2u32.to_le_bytes());
        jl[4..8].copy_from_slice(&1u32.to_le_bytes());
        jl[12..16].copy_from_slice(&1u32.to_le_bytes());
        assert!(resolve_slice(&jl).is_empty()); // missing LNK or footer sentinel
        jl[20..24].copy_from_slice(&[0xAB, 0xFB, 0xBF, 0xBA]); // footer sentinel
        let (cts, meta) = resolve_slice_with_metadata(&jl);
        assert_eq!(cts, vec![ContentType::Jumplist]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Windows Jump List (Custom Destinations)"),
        );

        // WordPro 96 vs 97/Millennium subformat PUIDs (and < 20 B rejection).
        assert!(resolve_slice(b"WordPro\r\xFB").is_empty());
        let mut lwp97 = vec![0u8; 32];
        lwp97[0..20].copy_from_slice(b"WordPro\0\0\0\0\0\0\0\0\0LWP7");
        let (cts, meta) = resolve_slice_with_metadata(&lwp97);
        assert_eq!(cts, vec![ContentType::Wordpro]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/340"));

        // Blu-ray INDX0100 (AVCHD fmt/1076) vs INDX0200 (no AVCHD PUID).
        let mut avchd = vec![0u8; 64];
        avchd[0..8].copy_from_slice(b"INDX0100");
        avchd[8..12].copy_from_slice(&40u32.to_be_bytes());
        let (cts, meta) = resolve_slice_with_metadata(&avchd);
        assert_eq!(cts, vec![ContentType::BlurayIndx]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1076"));

        // 13. Registry metadata on fixtures (PRONOM PUID / LoC FDD)
        let dds = std::fs::File::open("../../tests_data/resolvers/fixtures/image/dds.dds").unwrap();
        let mut input = Input::from_file(dds).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::Dds]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1040"));

        let mpg =
            std::fs::File::open("../../tests_data/resolvers/fixtures/video/mpegps.mpg").unwrap();
        let mut input = Input::from_file(mpg).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::Mpegps]);
        assert_eq!(meta.get("subformat").map(String::as_str), Some("MPEG-2 Program Stream"));
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/386"));
        assert_eq!(meta.get("loc_fdd").map(String::as_str), Some("fdd000637"));

        let lwp = std::fs::File::open("../../tests_data/resolvers/fixtures/document/!wordpro.lwp")
            .unwrap();
        let mut input = Input::from_file(lwp).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::Wordpro]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("x-fmt/340"));

        let bdmv =
            std::fs::File::open("../../tests_data/resolvers/fixtures/video/bluray_indx.bdmv")
                .unwrap();
        let mut input = Input::from_file(bdmv).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::BlurayIndx]);
        assert_eq!(
            meta.get("subformat").map(String::as_str),
            Some("Blu-ray Disc Index (INDX0200)")
        );
        assert!(!meta.contains_key("pronom_puid"));

        let nlm =
            std::fs::File::open("../../tests_data/resolvers/fixtures/executable/!netware_nlm.nlm")
                .unwrap();
        let mut input = Input::from_file(nlm).unwrap();
        let (cts, meta) = identify_with_metadata(&mut input).unwrap();
        assert_eq!(cts, vec![ContentType::NetwareNlm]);
        assert_eq!(meta.get("pronom_puid").map(String::as_str), Some("fmt/1551"));
    }

    #[test]
    fn extension_fast_path_and_masqueraded_extensions() {
        use std::path::Path;

        let resolve_with_path = |bytes: &[u8], path: &str| {
            let mut input = Input::from_slice(bytes).with_path(Path::new(path));
            identify(&mut input).unwrap()
        };

        let srt = b"1\n00:00:01,000 --> 00:00:02,000\nHello\n";
        assert_eq!(resolve_with_path(srt, "subtitles.srt"), vec![ContentType::Srt]);
        assert_eq!(resolve_with_path(srt, "wrong.json"), vec![ContentType::Srt]);
        assert_eq!(resolve_with_path(srt, "wrong.dbf"), vec![ContentType::Srt]);

        let json = br#"{"hello": "world"}"#;
        assert_eq!(resolve_with_path(json, "data.json"), vec![ContentType::Json]);
        assert_eq!(resolve_with_path(json, "wrong.xml"), vec![ContentType::Json]);
        assert_eq!(resolve_with_path(json, "wrong.srt"), vec![ContentType::Json]);
        assert_eq!(resolve_with_path(json, "unknown.unknown_ext"), vec![ContentType::Json]);

        // Text heuristics still enforce prefix pre-guards even when the extension matches.
        let nul_bat = b"@echo off\n\0echo hi\n";
        assert_eq!(resolve_with_path(nul_bat, "nul.bat"), resolve_slice(nul_bat));

        // Magic formats ignore misleading heuristic extensions.
        let pe = build_pe32(0x0102, 0x1000);
        assert_eq!(resolve_with_path(&pe, "masqueraded.xml"), vec![ContentType::Pebin]);
        assert_eq!(resolve_with_path(&pe, "masqueraded.tga"), vec![ContentType::Pebin]);
    }
}
