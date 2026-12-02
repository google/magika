// Copyright 2024 Google LLC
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

// DO NOT EDIT, see link below for more information:
// https://github.com/google/magika/blob/main/scripts/sync_kb.py

use crate::file::TypeInfo;

/// Model name (only comparable with equality).
pub const MODEL_NAME: &str = "standard_v3_3";

/// Model major version.
pub const MODEL_MAJOR_VERSION: u32 = 3;

pub(crate) static _123: TypeInfo = TypeInfo {
    label: "123",
    mime_type: "application/vnd.lotus-1-2-3",
    group: "document",
    description: "Lotus 1-2-3 worksheet",
    extensions: &["123", "wk1", "wk3", "wk4", "wks", "wrk"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static _3DS: TypeInfo = TypeInfo {
    label: "3ds",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Nintendo 3DS ROM",
    extensions: &["3ds"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static _3DSM: TypeInfo = TypeInfo {
    label: "3dsm",
    mime_type: "application/x-3ds",
    group: "image",
    description: "3D studio Max",
    extensions: &["3ds"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static _3DSX: TypeInfo = TypeInfo {
    label: "3dsx",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Nintendo 3DS homebrew",
    extensions: &["3dsx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static _3GP: TypeInfo = TypeInfo {
    label: "3gp",
    mime_type: "video/3gpp",
    group: "video",
    description: "3GPP multimedia file",
    extensions: &["3gp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static _3MF: TypeInfo = TypeInfo {
    label: "3mf",
    mime_type: "application/vnd.ms-package.3dmanufacturing-3dmodel+xml",
    group: "image",
    description: "3D Manufacturing Format",
    extensions: &["3mf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ACCESS: TypeInfo = TypeInfo {
    label: "access",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Microsoft Access database",
    extensions: &["accdb", "mdb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ACE: TypeInfo = TypeInfo {
    label: "ace",
    mime_type: "application/x-ace-compressed",
    group: "archive",
    description: "ACE archive",
    extensions: &["ace"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static AFF: TypeInfo = TypeInfo {
    label: "aff",
    mime_type: "text/plain",
    group: "text",
    description: "Hunspell Affix",
    extensions: &["aff"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static AI: TypeInfo = TypeInfo {
    label: "ai",
    mime_type: "application/pdf",
    group: "document",
    description: "Adobe Illustrator Artwork",
    extensions: &["ai"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static AIDL: TypeInfo = TypeInfo {
    label: "aidl",
    mime_type: "text/plain",
    group: "code",
    description: "Android Interface Definition Language",
    extensions: &["aidl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ALEMBIC: TypeInfo = TypeInfo {
    label: "alembic",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Alembic geometry cache",
    extensions: &["abc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static AMIGA_HUNK: TypeInfo = TypeInfo {
    label: "amiga_hunk",
    mime_type: "application/x-amiga-executable",
    group: "executable",
    description: "AmigaOS Hunk executable",
    extensions: &["hunk", "library", "device"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static AMR: TypeInfo = TypeInfo {
    label: "amr",
    mime_type: "audio/amr",
    group: "audio",
    description: "Adaptive Multi-Rate audio",
    extensions: &["amr", "awb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ANDROID_BOOT: TypeInfo = TypeInfo {
    label: "android_boot",
    mime_type: "application/x-android-bootimg",
    group: "application",
    description: "Android boot image",
    extensions: &["img"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ANI: TypeInfo = TypeInfo {
    label: "ani",
    mime_type: "application/x-navi-animation",
    group: "image",
    description: "Animated cursor",
    extensions: &["ani"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static AOUT: TypeInfo = TypeInfo {
    label: "aout",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "a.out object / executable",
    extensions: &["out"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static APK: TypeInfo = TypeInfo {
    label: "apk",
    mime_type: "application/vnd.android.package-archive",
    group: "executable",
    description: "Android package",
    extensions: &["apk"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static APPLEBPLIST: TypeInfo = TypeInfo {
    label: "applebplist",
    mime_type: "application/x-bplist",
    group: "application",
    description: "Apple binary property list",
    extensions: &["bplist", "plist"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static APPLEDOUBLE: TypeInfo = TypeInfo {
    label: "appledouble",
    mime_type: "multipart/appledouble",
    group: "application",
    description: "AppleDouble",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static APPLEPLIST: TypeInfo = TypeInfo {
    label: "appleplist",
    mime_type: "application/x-plist",
    group: "application",
    description: "Apple property list",
    extensions: &["plist"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static APPLESINGLE: TypeInfo = TypeInfo {
    label: "applesingle",
    mime_type: "application/applefile",
    group: "application",
    description: "AppleSingle",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static AR: TypeInfo = TypeInfo {
    label: "ar",
    mime_type: "application/x-archive",
    group: "archive",
    description: "AR Archive",
    extensions: &["a", "ar"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ARC: TypeInfo = TypeInfo {
    label: "arc",
    mime_type: "application/x-arc",
    group: "archive",
    description: "ARC archive",
    extensions: &["arc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ARCGRID: TypeInfo = TypeInfo {
    label: "arcgrid",
    mime_type: "text/plain",
    group: "application",
    description: "ESRI ASCII Grid",
    extensions: &["asc", "grd"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ARJ: TypeInfo = TypeInfo {
    label: "arj",
    mime_type: "application/arj",
    group: "archive",
    description: "ARJ archive",
    extensions: &["arj"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ARROW: TypeInfo = TypeInfo {
    label: "arrow",
    mime_type: "application/vnd.apache.arrow.file",
    group: "application",
    description: "Apache Arrow",
    extensions: &["arrow", "feather"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static ARSC: TypeInfo = TypeInfo {
    label: "arsc",
    mime_type: "application/x-android-resource-table",
    group: "application",
    description: "Android compiled resource table",
    extensions: &["arsc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ASAR: TypeInfo = TypeInfo {
    label: "asar",
    mime_type: "application/x-asar",
    group: "archive",
    description: "Electron ASAR archive",
    extensions: &["asar"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ASD: TypeInfo = TypeInfo {
    label: "asd",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "ASD archive",
    extensions: &["asd"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ASF: TypeInfo = TypeInfo {
    label: "asf",
    mime_type: "video/x-ms-asf",
    group: "application",
    description: "Microsoft Advanced Systems Format",
    extensions: &["asf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ASM: TypeInfo = TypeInfo {
    label: "asm",
    mime_type: "text/x-asm",
    group: "code",
    description: "Assembly",
    extensions: &["s", "S", "asm"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ASP: TypeInfo = TypeInfo {
    label: "asp",
    mime_type: "text/html",
    group: "code",
    description: "ASP source",
    extensions: &["aspx", "asp"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ATARI_TOS: TypeInfo = TypeInfo {
    label: "atari_tos",
    mime_type: "application/x-atari-tos-executable",
    group: "executable",
    description: "Atari TOS executable",
    extensions: &["prg", "tos", "ttp", "app", "acc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static AU: TypeInfo = TypeInfo {
    label: "au",
    mime_type: "audio/basic",
    group: "audio",
    description: "NeXT/Sun AU",
    extensions: &["au"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static AUTOHOTKEY: TypeInfo = TypeInfo {
    label: "autohotkey",
    mime_type: "text/plain",
    group: "code",
    description: "AutoHotKey script",
    extensions: &["ahk"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static AUTOIT: TypeInfo = TypeInfo {
    label: "autoit",
    mime_type: "text/plain",
    group: "code",
    description: "AutoIt script",
    extensions: &["au3"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static AVI: TypeInfo = TypeInfo {
    label: "avi",
    mime_type: "video/x-msvideo",
    group: "video",
    description: "Audio Video Interleave",
    extensions: &["avi"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static AVIF: TypeInfo = TypeInfo {
    label: "avif",
    mime_type: "image/avif",
    group: "image",
    description: "AV1 Image File Format",
    extensions: &["avif", "avifs"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static AVRO: TypeInfo = TypeInfo {
    label: "avro",
    mime_type: "application/x-avro-binary",
    group: "application",
    description: "Apache Avro binary",
    extensions: &["avro"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static AWK: TypeInfo = TypeInfo {
    label: "awk",
    mime_type: "text/plain",
    group: "code",
    description: "Awk",
    extensions: &["awk"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static AXML: TypeInfo = TypeInfo {
    label: "axml",
    mime_type: "application/x-android-binary-xml",
    group: "application",
    description: "Android binary XML",
    extensions: &["xml", "axml"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static BAM: TypeInfo = TypeInfo {
    label: "bam",
    mime_type: "application/octet-stream",
    group: "application",
    description: "BAM alignment",
    extensions: &["bam"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static BATCH: TypeInfo = TypeInfo {
    label: "batch",
    mime_type: "text/x-msdos-batch",
    group: "code",
    description: "DOS batch file",
    extensions: &["bat"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static BAZEL: TypeInfo = TypeInfo {
    label: "bazel",
    mime_type: "text/plain",
    group: "code",
    description: "Bazel build file",
    extensions: &["bzl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static BEAM: TypeInfo = TypeInfo {
    label: "beam",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Erlang BEAM",
    extensions: &["beam"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static BERKELEYDB: TypeInfo = TypeInfo {
    label: "berkeleydb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Berkeley DB",
    extensions: &["db"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static BIB: TypeInfo = TypeInfo {
    label: "bib",
    mime_type: "text/x-bibtex",
    group: "text",
    description: "BibTeX",
    extensions: &["bib"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static BLEND: TypeInfo = TypeInfo {
    label: "blend",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Blender scene",
    extensions: &["blend"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static BLURAY_INDX: TypeInfo = TypeInfo {
    label: "bluray_indx",
    mime_type: "application/x-bluray-index",
    group: "video",
    description: "Blu-ray Disc index table",
    extensions: &["bdmv", "bdm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static BMP: TypeInfo = TypeInfo {
    label: "bmp",
    mime_type: "image/bmp",
    group: "image",
    description: "BMP image data",
    extensions: &["bmp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static BPG: TypeInfo = TypeInfo {
    label: "bpg",
    mime_type: "image/bpg",
    group: "image",
    description: "BPG",
    extensions: &["bpg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static BPL: TypeInfo = TypeInfo {
    label: "bpl",
    mime_type: "text/plain",
    group: "code",
    description: "BCPL source",
    extensions: &["bpl", "bcpl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static BSON: TypeInfo = TypeInfo {
    label: "bson",
    mime_type: "application/bson",
    group: "application",
    description: "BSON",
    extensions: &["bson"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static BZIP: TypeInfo = TypeInfo {
    label: "bzip",
    mime_type: "application/x-bzip2",
    group: "archive",
    description: "bzip2 compressed data",
    extensions: &["bz2", "tbz2", "tar.bz2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static BZIP3: TypeInfo = TypeInfo {
    label: "bzip3",
    mime_type: "application/x-bzip3",
    group: "archive",
    description: "bzip3 compressed data",
    extensions: &["bz3"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static C: TypeInfo = TypeInfo {
    label: "c",
    mime_type: "text/x-c",
    group: "code",
    description: "C source",
    extensions: &["c"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CAB: TypeInfo = TypeInfo {
    label: "cab",
    mime_type: "application/vnd.ms-cab-compressed",
    group: "archive",
    description: "Microsoft Cabinet archive data",
    extensions: &["cab"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CASTLEDB: TypeInfo = TypeInfo {
    label: "castledb",
    mime_type: "text/plain",
    group: "application",
    description: "CastleDB",
    extensions: &["cdb"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static CAT: TypeInfo = TypeInfo {
    label: "cat",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Windows Catalog file",
    extensions: &["cat"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CATBOOST: TypeInfo = TypeInfo {
    label: "catboost",
    mime_type: "application/octet-stream",
    group: "application",
    description: "CatBoost model",
    extensions: &["cbm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static CBOR: TypeInfo = TypeInfo {
    label: "cbor",
    mime_type: "application/cbor",
    group: "application",
    description: "CBOR",
    extensions: &["cbor"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static CDF: TypeInfo = TypeInfo {
    label: "cdf",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Common Data Format",
    extensions: &["cdf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static CHM: TypeInfo = TypeInfo {
    label: "chm",
    mime_type: "application/chm",
    group: "application",
    description: "MS Windows HtmlHelp Data",
    extensions: &["chm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CHROMIUM_PAK: TypeInfo = TypeInfo {
    label: "chromium_pak",
    mime_type: "application/x-chromium-pak",
    group: "application",
    description: "Chromium resource pack",
    extensions: &["pak"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static CINEMA4D: TypeInfo = TypeInfo {
    label: "cinema4d",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Cinema 4D scene",
    extensions: &["c4d"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static CLOJURE: TypeInfo = TypeInfo {
    label: "clojure",
    mime_type: "text/x-clojure",
    group: "code",
    description: "Clojure",
    extensions: &["clj", "cljs", "cljc", "cljr"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CMAKE: TypeInfo = TypeInfo {
    label: "cmake",
    mime_type: "text/x-cmake",
    group: "code",
    description: "CMake build file",
    extensions: &["cmake"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static COBOL: TypeInfo = TypeInfo {
    label: "cobol",
    mime_type: "text/x-cobol",
    group: "code",
    description: "Cobol",
    extensions: &["cbl", "cob", "cpy", "CBL", "COB", "CPY"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static COFF: TypeInfo = TypeInfo {
    label: "coff",
    mime_type: "application/x-coff",
    group: "executable",
    description: "Intel 80386 COFF",
    extensions: &["obj", "o"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static COFFEESCRIPT: TypeInfo = TypeInfo {
    label: "coffeescript",
    mime_type: "text/coffeescript",
    group: "code",
    description: "CoffeeScript",
    extensions: &["coffee"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static COLLADA: TypeInfo = TypeInfo {
    label: "collada",
    mime_type: "model/vnd.collada+xml",
    group: "image",
    description: "COLLADA digital asset",
    extensions: &["dae"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static CPP: TypeInfo = TypeInfo {
    label: "cpp",
    mime_type: "text/x-c",
    group: "code",
    description: "C++ source",
    extensions: &["cc", "cpp", "cxx", "c++", "cppm", "ixx"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CRAM: TypeInfo = TypeInfo {
    label: "cram",
    mime_type: "application/octet-stream",
    group: "application",
    description: "CRAM alignment",
    extensions: &["cram"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static CRT: TypeInfo = TypeInfo {
    label: "crt",
    mime_type: "application/x-x509-ca-cert",
    group: "application",
    description: "Certificates (binary format)",
    extensions: &["der", "cer", "crt"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CRX: TypeInfo = TypeInfo {
    label: "crx",
    mime_type: "application/x-chrome-extension",
    group: "executable",
    description: "Google Chrome extension",
    extensions: &["crx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CS: TypeInfo = TypeInfo {
    label: "cs",
    mime_type: "text/plain",
    group: "code",
    description: "C# source",
    extensions: &["cs", "csx"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CSPROJ: TypeInfo = TypeInfo {
    label: "csproj",
    mime_type: "text/plain",
    group: "code",
    description: ".NET project config",
    extensions: &["csproj"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CSS: TypeInfo = TypeInfo {
    label: "css",
    mime_type: "text/css",
    group: "code",
    description: "CSS source",
    extensions: &["css"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CSV: TypeInfo = TypeInfo {
    label: "csv",
    mime_type: "text/csv",
    group: "code",
    description: "CSV document",
    extensions: &["csv"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static CUBIN: TypeInfo = TypeInfo {
    label: "cubin",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "NVIDIA CUDA binary",
    extensions: &["cubin"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static CUSTOM_DESTINATIONS: TypeInfo = TypeInfo {
    label: "custom_destinations",
    mime_type: "application/x-windows-jump-list",
    group: "application",
    description: "Windows Jump List custom destinations",
    extensions: &["customDestinations-ms"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DART: TypeInfo = TypeInfo {
    label: "dart",
    mime_type: "text/plain",
    group: "code",
    description: "Dart source",
    extensions: &["dart"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DB2: TypeInfo = TypeInfo {
    label: "db2",
    mime_type: "application/octet-stream",
    group: "application",
    description: "IBM DB2 database / backup",
    extensions: &["db2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DBASE: TypeInfo = TypeInfo {
    label: "dbase",
    mime_type: "application/octet-stream",
    group: "application",
    description: "dBASE / FoxPro table",
    extensions: &["dbf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DDS: TypeInfo = TypeInfo {
    label: "dds",
    mime_type: "image/vnd.ms-dds",
    group: "image",
    description: "DirectDraw Surface texture",
    extensions: &["dds"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DEB: TypeInfo = TypeInfo {
    label: "deb",
    mime_type: "application/vnd.debian.binary-package",
    group: "archive",
    description: "Debian binary package",
    extensions: &["deb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DEGAS: TypeInfo = TypeInfo {
    label: "degas",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Atari ST DEGAS image",
    extensions: &["pi1", "pi2", "pi3", "pc1", "pc2", "pc3"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DEX: TypeInfo = TypeInfo {
    label: "dex",
    mime_type: "application/x-android-dex",
    group: "executable",
    description: "Dalvik dex file",
    extensions: &["dex"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static DFM: TypeInfo = TypeInfo {
    label: "dfm",
    mime_type: "application/x-delphi-form",
    group: "application",
    description: "Delphi binary form resource",
    extensions: &["dfm", "fmx", "xfm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DICOM: TypeInfo = TypeInfo {
    label: "dicom",
    mime_type: "application/dicom",
    group: "image",
    description: "DICOM",
    extensions: &["dcm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static DIFF: TypeInfo = TypeInfo {
    label: "diff",
    mime_type: "text/plain",
    group: "text",
    description: "Diff file",
    extensions: &["diff", "patch"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DIRECTORY: TypeInfo = TypeInfo {
    label: "directory",
    mime_type: "inode/directory",
    group: "inode",
    description: "A directory",
    extensions: &[],
    is_text: false,
    in_heuristics: true,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DM: TypeInfo = TypeInfo {
    label: "dm",
    mime_type: "text/plain",
    group: "code",
    description: "Dream Maker",
    extensions: &["dm"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DMG: TypeInfo = TypeInfo {
    label: "dmg",
    mime_type: "application/x-apple-diskimage",
    group: "archive",
    description: "Apple disk image",
    extensions: &["dmg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DOC: TypeInfo = TypeInfo {
    label: "doc",
    mime_type: "application/msword",
    group: "document",
    description: "Microsoft Word CDF document",
    extensions: &["doc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DOCKERFILE: TypeInfo = TypeInfo {
    label: "dockerfile",
    mime_type: "text/x-dockerfile",
    group: "code",
    description: "Dockerfile",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DOCX: TypeInfo = TypeInfo {
    label: "docx",
    mime_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    group: "document",
    description: "Microsoft Word 2007+ document",
    extensions: &["docx", "docm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DOSMBR: TypeInfo = TypeInfo {
    label: "dosmbr",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Master boot record",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DOTX: TypeInfo = TypeInfo {
    label: "dotx",
    mime_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.template",
    group: "document",
    description: "Office Word 2007 template",
    extensions: &["dotx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DSSTORE: TypeInfo = TypeInfo {
    label: "dsstore",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Application Desktop Services Store",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static DUCKDB: TypeInfo = TypeInfo {
    label: "duckdb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "DuckDB database",
    extensions: &["duckdb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static DWG: TypeInfo = TypeInfo {
    label: "dwg",
    mime_type: "image/x-dwg",
    group: "image",
    description: "Autocad Drawing",
    extensions: &["dwg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static DXBC: TypeInfo = TypeInfo {
    label: "dxbc",
    mime_type: "application/x-dxbc",
    group: "executable",
    description: "DirectX bytecode shader container",
    extensions: &["dxbc", "cso", "fxc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static DXF: TypeInfo = TypeInfo {
    label: "dxf",
    mime_type: "image/vnd.dxf",
    group: "image",
    description: "Autocad Drawing Exchange Format",
    extensions: &["dxf"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static DXIL: TypeInfo = TypeInfo {
    label: "dxil",
    mime_type: "application/x-dxil",
    group: "executable",
    description: "DirectX Intermediate Language shader",
    extensions: &["dxil", "cso", "dxbc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ELF: TypeInfo = TypeInfo {
    label: "elf",
    mime_type: "application/x-executable-elf",
    group: "executable",
    description: "ELF executable",
    extensions: &["elf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ELIXIR: TypeInfo = TypeInfo {
    label: "elixir",
    mime_type: "text/plain",
    group: "code",
    description: "Elixir script",
    extensions: &["ex", "exs"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static EMF: TypeInfo = TypeInfo {
    label: "emf",
    mime_type: "image/emf",
    group: "image",
    description: "Windows Enhanced Metafile image data",
    extensions: &["emf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static EML: TypeInfo = TypeInfo {
    label: "eml",
    mime_type: "message/rfc822",
    group: "text",
    description: "RFC 822 mail",
    extensions: &["eml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static EMPTY: TypeInfo = TypeInfo {
    label: "empty",
    mime_type: "inode/x-empty",
    group: "inode",
    description: "Empty file",
    extensions: &[],
    is_text: false,
    in_heuristics: true,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static EPUB: TypeInfo = TypeInfo {
    label: "epub",
    mime_type: "application/epub+zip",
    group: "document",
    description: "EPUB document",
    extensions: &["epub"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ERB: TypeInfo = TypeInfo {
    label: "erb",
    mime_type: "text/x-ruby",
    group: "code",
    description: "Embedded Ruby source",
    extensions: &["erb"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ERDAS: TypeInfo = TypeInfo {
    label: "erdas",
    mime_type: "application/octet-stream",
    group: "image",
    description: "ERDAS Imagine",
    extensions: &["img"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ERLANG: TypeInfo = TypeInfo {
    label: "erlang",
    mime_type: "text/x-erlang",
    group: "code",
    description: "Erlang source",
    extensions: &["erl", "hrl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ESE: TypeInfo = TypeInfo {
    label: "ese",
    mime_type: "application/x-ms-ese",
    group: "application",
    description: "Microsoft ESE database",
    extensions: &["dat"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static FASTA: TypeInfo = TypeInfo {
    label: "fasta",
    mime_type: "text/plain",
    group: "application",
    description: "FASTA sequence data",
    extensions: &["fa", "fasta"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static FASTQ: TypeInfo = TypeInfo {
    label: "fastq",
    mime_type: "text/plain",
    group: "application",
    description: "FASTQ sequence data",
    extensions: &["fastq", "fq"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static FBX: TypeInfo = TypeInfo {
    label: "fbx",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Autodesk FBX",
    extensions: &["fbx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static FILEMAKER: TypeInfo = TypeInfo {
    label: "filemaker",
    mime_type: "application/octet-stream",
    group: "application",
    description: "FileMaker database",
    extensions: &["fmp12", "fp7"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static FIREBIRD: TypeInfo = TypeInfo {
    label: "firebird",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Firebird / InterBase database",
    extensions: &["fdb", "gdb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static FITS: TypeInfo = TypeInfo {
    label: "fits",
    mime_type: "application/fits",
    group: "application",
    description: "FITS astronomy data",
    extensions: &["fit", "fits", "fts"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static FLAC: TypeInfo = TypeInfo {
    label: "flac",
    mime_type: "audio/flac",
    group: "audio",
    description: "FLAC audio bitstream data",
    extensions: &["flac"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static FLATGEOBUF: TypeInfo = TypeInfo {
    label: "flatgeobuf",
    mime_type: "application/octet-stream",
    group: "application",
    description: "FlatGeobuf",
    extensions: &["fgb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static FLV: TypeInfo = TypeInfo {
    label: "flv",
    mime_type: "video/x-flv",
    group: "video",
    description: "Flash Video",
    extensions: &["flv"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static FORTRAN: TypeInfo = TypeInfo {
    label: "fortran",
    mime_type: "text/x-fortran",
    group: "code",
    description: "Fortran",
    extensions: &["f90", "f95", "f03", "F90"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static FPX: TypeInfo = TypeInfo {
    label: "fpx",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Flashpix",
    extensions: &["fpx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static FREEDESKTOP_MIME_MAGIC: TypeInfo = TypeInfo {
    label: "freedesktop_mime_magic",
    mime_type: "application/x-freedesktop-mime-magic",
    group: "application",
    description: "Freedesktop shared MIME magic rules",
    extensions: &["magic"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static GEMFILE: TypeInfo = TypeInfo {
    label: "gemfile",
    mime_type: "text/plain",
    group: "code",
    description: "Gemfile file",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GEMSPEC: TypeInfo = TypeInfo {
    label: "gemspec",
    mime_type: "text/plain",
    group: "code",
    description: "Gemspec file",
    extensions: &["gemspec"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GEOJSON: TypeInfo = TypeInfo {
    label: "geojson",
    mime_type: "application/geo+json",
    group: "application",
    description: "GeoJSON",
    extensions: &["geojson"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static GEOPACKAGE: TypeInfo = TypeInfo {
    label: "geopackage",
    mime_type: "application/geopackage+sqlite3",
    group: "application",
    description: "OGC GeoPackage",
    extensions: &["gpkg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static GGML: TypeInfo = TypeInfo {
    label: "ggml",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Legacy GGML model",
    extensions: &["ggml"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static GGUF: TypeInfo = TypeInfo {
    label: "gguf",
    mime_type: "application/octet-stream",
    group: "application",
    description: "GGUF",
    extensions: &["gguf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static GIF: TypeInfo = TypeInfo {
    label: "gif",
    mime_type: "image/gif",
    group: "image",
    description: "GIF image data",
    extensions: &["gif"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GITATTRIBUTES: TypeInfo = TypeInfo {
    label: "gitattributes",
    mime_type: "text/plain",
    group: "code",
    description: "Gitattributes file",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GITMODULES: TypeInfo = TypeInfo {
    label: "gitmodules",
    mime_type: "text/plain",
    group: "code",
    description: "Gitmodules file",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GLTF: TypeInfo = TypeInfo {
    label: "gltf",
    mime_type: "application/octet-stream",
    group: "image",
    description: "glTF",
    extensions: &["glb", "gltf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static GML: TypeInfo = TypeInfo {
    label: "gml",
    mime_type: "application/gml+xml",
    group: "application",
    description: "Geography Markup Language",
    extensions: &["gml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static GO: TypeInfo = TypeInfo {
    label: "go",
    mime_type: "text/x-golang",
    group: "code",
    description: "Golang source",
    extensions: &["go"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GPX: TypeInfo = TypeInfo {
    label: "gpx",
    mime_type: "application/gpx+xml",
    group: "application",
    description: "GPS Exchange Format",
    extensions: &["gpx"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static GRADLE: TypeInfo = TypeInfo {
    label: "gradle",
    mime_type: "text/x-groovy",
    group: "code",
    description: "Gradle source",
    extensions: &["gradle"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GRIB: TypeInfo = TypeInfo {
    label: "grib",
    mime_type: "application/octet-stream",
    group: "application",
    description: "GRIB meteorological data",
    extensions: &["grb", "grb2", "grib", "grib2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static GROOVY: TypeInfo = TypeInfo {
    label: "groovy",
    mime_type: "text/x-groovy",
    group: "code",
    description: "Groovy source",
    extensions: &["groovy"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static GZIP: TypeInfo = TypeInfo {
    label: "gzip",
    mime_type: "application/gzip",
    group: "archive",
    description: "gzip compressed data",
    extensions: &["gz", "gzip", "tgz", "tar.gz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static H2: TypeInfo = TypeInfo {
    label: "h2",
    mime_type: "application/octet-stream",
    group: "application",
    description: "H2 database",
    extensions: &["h2.db", "mv.db"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static H5: TypeInfo = TypeInfo {
    label: "h5",
    mime_type: "application/x-hdf5",
    group: "application",
    description: "Hierarchical Data Format v5",
    extensions: &["h5", "hdf5"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HANDLEBARS: TypeInfo = TypeInfo {
    label: "handlebars",
    mime_type: "text/x-handlebars-template",
    group: "code",
    description: "Handlebars source",
    extensions: &["hbs", "handlebars"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HASKELL: TypeInfo = TypeInfo {
    label: "haskell",
    mime_type: "text/plain",
    group: "code",
    description: "Haskell source",
    extensions: &["hs", "lhs"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HCL: TypeInfo = TypeInfo {
    label: "hcl",
    mime_type: "text/x-hcl",
    group: "code",
    description: "HashiCorp configuration language",
    extensions: &["hcl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HDF4: TypeInfo = TypeInfo {
    label: "hdf4",
    mime_type: "application/octet-stream",
    group: "application",
    description: "HDF4",
    extensions: &["h4", "hdf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static HEIF: TypeInfo = TypeInfo {
    label: "heif",
    mime_type: "image/heic",
    group: "image",
    description: "High Efficiency Image File",
    extensions: &["heif", "heifs", "heic", "heics"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static HFS: TypeInfo = TypeInfo {
    label: "hfs",
    mime_type: "application/x-hfs",
    group: "archive",
    description: "Apple HFS filesystem image",
    extensions: &["hfs"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static HLP: TypeInfo = TypeInfo {
    label: "hlp",
    mime_type: "application/winhlp",
    group: "application",
    description: "MS Windows help",
    extensions: &["hlp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HTA: TypeInfo = TypeInfo {
    label: "hta",
    mime_type: "application/hta",
    group: "code",
    description: "HTML Application",
    extensions: &["hta"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static HTACCESS: TypeInfo = TypeInfo {
    label: "htaccess",
    mime_type: "text/x-apache-conf",
    group: "code",
    description: "Apache access configuration",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HTML: TypeInfo = TypeInfo {
    label: "html",
    mime_type: "text/html",
    group: "code",
    description: "HTML document",
    extensions: &["html", "htm", "xhtml", "xht"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static HVE: TypeInfo = TypeInfo {
    label: "hve",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Windows Registry hive",
    extensions: &["hve"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static HWP: TypeInfo = TypeInfo {
    label: "hwp",
    mime_type: "application/x-hwp",
    group: "document",
    description: "Hangul Word Processor",
    extensions: &["hwp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ICC: TypeInfo = TypeInfo {
    label: "icc",
    mime_type: "application/vnd.iccprofile",
    group: "application",
    description: "ICC profile",
    extensions: &["icc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static ICNS: TypeInfo = TypeInfo {
    label: "icns",
    mime_type: "image/x-icns",
    group: "image",
    description: "Mac OS X icon",
    extensions: &["icns"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static ICO: TypeInfo = TypeInfo {
    label: "ico",
    mime_type: "image/vnd.microsoft.icon",
    group: "image",
    description: "MS Windows icon resource",
    extensions: &["ico"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ICS: TypeInfo = TypeInfo {
    label: "ics",
    mime_type: "text/calendar",
    group: "application",
    description: "Internet Calendaring and Scheduling",
    extensions: &["ics"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static IGES: TypeInfo = TypeInfo {
    label: "iges",
    mime_type: "model/iges",
    group: "image",
    description: "IGES CAD exchange",
    extensions: &["iges", "igs"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static IGNOREFILE: TypeInfo = TypeInfo {
    label: "ignorefile",
    mime_type: "text/plain",
    group: "code",
    description: "Ignorefile",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ILBM: TypeInfo = TypeInfo {
    label: "ilbm",
    mime_type: "image/x-ilbm",
    group: "image",
    description: "Amiga IFF ILBM image",
    extensions: &["iff", "ilbm", "lbm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static IMG: TypeInfo = TypeInfo {
    label: "img",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "FAT disk image",
    extensions: &["img"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static INI: TypeInfo = TypeInfo {
    label: "ini",
    mime_type: "text/plain",
    group: "text",
    description: "INI configuration file",
    extensions: &["ini"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static INTELHEX: TypeInfo = TypeInfo {
    label: "intelhex",
    mime_type: "text/plain",
    group: "executable",
    description: "Intel HEX",
    extensions: &["hex", "ihex"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static INTERNETSHORTCUT: TypeInfo = TypeInfo {
    label: "internetshortcut",
    mime_type: "application/x-mswinurl",
    group: "application",
    description: "MS Windows Internet shortcut",
    extensions: &["url"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static IOSAPP: TypeInfo = TypeInfo {
    label: "iosapp",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "iOS app package",
    extensions: &["ipa"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static IPS_PATCH: TypeInfo = TypeInfo {
    label: "ips_patch",
    mime_type: "application/x-ips-patch",
    group: "application",
    description: "International Patching System binary patch",
    extensions: &["ips", "ebp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static IPYNB: TypeInfo = TypeInfo {
    label: "ipynb",
    mime_type: "application/json",
    group: "code",
    description: "Jupyter notebook",
    extensions: &["ipynb"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ISO: TypeInfo = TypeInfo {
    label: "iso",
    mime_type: "application/x-iso9660-image",
    group: "archive",
    description: "ISO 9660 CD-ROM filesystem data",
    extensions: &["iso"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JAR: TypeInfo = TypeInfo {
    label: "jar",
    mime_type: "application/java-archive",
    group: "archive",
    description: "Java archive data (JAR)",
    extensions: &["jar", "klib"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JAVA: TypeInfo = TypeInfo {
    label: "java",
    mime_type: "text/x-java",
    group: "code",
    description: "Java source",
    extensions: &["java"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JAVA_PACK200: TypeInfo = TypeInfo {
    label: "java_pack200",
    mime_type: "application/x-java-pack200",
    group: "archive",
    description: "Java Pack200 compressed JAR archive",
    extensions: &["pack"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static JAVABYTECODE: TypeInfo = TypeInfo {
    label: "javabytecode",
    mime_type: "application/x-java-applet",
    group: "executable",
    description: "Java compiled bytecode",
    extensions: &["class"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static JAVASCRIPT: TypeInfo = TypeInfo {
    label: "javascript",
    mime_type: "application/javascript",
    group: "code",
    description: "JavaScript source",
    extensions: &["js", "mjs", "cjs"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JINJA: TypeInfo = TypeInfo {
    label: "jinja",
    mime_type: "text/x-jinja2-template",
    group: "code",
    description: "Jinja template",
    extensions: &["jinja", "jinja2", "j2"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JNG: TypeInfo = TypeInfo {
    label: "jng",
    mime_type: "image/jng",
    group: "image",
    description: "JPEG network graphics",
    extensions: &["jng"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static JNLP: TypeInfo = TypeInfo {
    label: "jnlp",
    mime_type: "application/x-java-jnlp-file",
    group: "code",
    description: "Java Network Launch Protocol",
    extensions: &["jnlp"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static JP2: TypeInfo = TypeInfo {
    label: "jp2",
    mime_type: "image/jpeg2000",
    group: "image",
    description: "JPEG 2000 image",
    extensions: &["jp2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JPEG: TypeInfo = TypeInfo {
    label: "jpeg",
    mime_type: "image/jpeg",
    group: "image",
    description: "JPEG image data",
    extensions: &["jpg", "jpeg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JSON: TypeInfo = TypeInfo {
    label: "json",
    mime_type: "application/json",
    group: "code",
    description: "JSON document",
    extensions: &["json"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JSONL: TypeInfo = TypeInfo {
    label: "jsonl",
    mime_type: "application/json",
    group: "code",
    description: "JSONL document",
    extensions: &["jsonl", "jsonld"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JULIA: TypeInfo = TypeInfo {
    label: "julia",
    mime_type: "text/x-julia",
    group: "code",
    description: "Julia source",
    extensions: &["jl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static JXL: TypeInfo = TypeInfo {
    label: "jxl",
    mime_type: "image/jxl",
    group: "image",
    description: "JPEG XL",
    extensions: &["jxl"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static KERAS: TypeInfo = TypeInfo {
    label: "keras",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Keras model archive",
    extensions: &["keras"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static KML: TypeInfo = TypeInfo {
    label: "kml",
    mime_type: "application/vnd.google-earth.kml+xml",
    group: "application",
    description: "Keyhole Markup Language",
    extensions: &["kml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static KMZ: TypeInfo = TypeInfo {
    label: "kmz",
    mime_type: "application/vnd.google-earth.kmz",
    group: "application",
    description: "Keyhole Markup Language archive",
    extensions: &["kmz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static KOALA: TypeInfo = TypeInfo {
    label: "koala",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Commodore 64 Koala Painter image",
    extensions: &["koa"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static KOTLIN: TypeInfo = TypeInfo {
    label: "kotlin",
    mime_type: "text/plain",
    group: "code",
    description: "Kotlin source",
    extensions: &["kt", "kts"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static LAS: TypeInfo = TypeInfo {
    label: "las",
    mime_type: "application/octet-stream",
    group: "application",
    description: "LAS point cloud",
    extensions: &["las"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static LATEX: TypeInfo = TypeInfo {
    label: "latex",
    mime_type: "text/x-tex",
    group: "text",
    description: "LaTeX document",
    extensions: &["tex", "sty"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static LEVELDB: TypeInfo = TypeInfo {
    label: "leveldb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "LevelDB",
    extensions: &["ldb", "log"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static LHA: TypeInfo = TypeInfo {
    label: "lha",
    mime_type: "application/x-lha",
    group: "archive",
    description: "LHarc archive",
    extensions: &["lha", "lzh"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static LIGHTWAVE: TypeInfo = TypeInfo {
    label: "lightwave",
    mime_type: "application/octet-stream",
    group: "image",
    description: "LightWave object / scene",
    extensions: &["lwo", "lws"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static LISP: TypeInfo = TypeInfo {
    label: "lisp",
    mime_type: "text/x-lisp",
    group: "code",
    description: "Lisp source",
    extensions: &["lisp", "lsp", "l", "cl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static LLVM_BITCODE: TypeInfo = TypeInfo {
    label: "llvm_bitcode",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "LLVM bitcode",
    extensions: &["bc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static LLVM_IR: TypeInfo = TypeInfo {
    label: "llvm_ir",
    mime_type: "text/plain",
    group: "code",
    description: "LLVM textual IR",
    extensions: &["ll"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static LMDB: TypeInfo = TypeInfo {
    label: "lmdb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "LMDB",
    extensions: &["mdb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static LNK: TypeInfo = TypeInfo {
    label: "lnk",
    mime_type: "application/x-ms-shortcut",
    group: "application",
    description: "MS Windows shortcut",
    extensions: &["lnk"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static LRZ: TypeInfo = TypeInfo {
    label: "lrz",
    mime_type: "application/x-lrzip",
    group: "archive",
    description: "LRZip",
    extensions: &["lrz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static LUA: TypeInfo = TypeInfo {
    label: "lua",
    mime_type: "text/plain",
    group: "code",
    description: "Lua",
    extensions: &["lua"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static LUABYTECODE: TypeInfo = TypeInfo {
    label: "luabytecode",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Lua bytecode",
    extensions: &["luac"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static LZ: TypeInfo = TypeInfo {
    label: "lz",
    mime_type: "application/x-lzip",
    group: "archive",
    description: "LZip",
    extensions: &["lz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static LZ4: TypeInfo = TypeInfo {
    label: "lz4",
    mime_type: "application/x-lz4",
    group: "archive",
    description: "LZ4",
    extensions: &["lz4"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static LZX: TypeInfo = TypeInfo {
    label: "lzx",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "LZX archive",
    extensions: &["lzx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static M3U: TypeInfo = TypeInfo {
    label: "m3u",
    mime_type: "text/plain",
    group: "application",
    description: "M3U playlist",
    extensions: &["m3u8", "m3u"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static M4: TypeInfo = TypeInfo {
    label: "m4",
    mime_type: "text/plain",
    group: "code",
    description: "GNU Macro",
    extensions: &["m4"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MACHO: TypeInfo = TypeInfo {
    label: "macho",
    mime_type: "application/x-mach-o",
    group: "executable",
    description: "Mach-O executable",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MAFF: TypeInfo = TypeInfo {
    label: "maff",
    mime_type: "application/x-maff",
    group: "archive",
    description: "Mozilla Archive Format",
    extensions: &["maff"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MAKEFILE: TypeInfo = TypeInfo {
    label: "makefile",
    mime_type: "text/x-makefile",
    group: "code",
    description: "Makefile source",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MAPINFO: TypeInfo = TypeInfo {
    label: "mapinfo",
    mime_type: "text/plain",
    group: "application",
    description: "MapInfo dataset",
    extensions: &["map", "mid", "mif", "tab"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MARKDOWN: TypeInfo = TypeInfo {
    label: "markdown",
    mime_type: "text/markdown",
    group: "text",
    description: "Markdown document",
    extensions: &["md", "markdown"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MAT: TypeInfo = TypeInfo {
    label: "mat",
    mime_type: "application/octet-stream",
    group: "application",
    description: "MATLAB MAT data",
    extensions: &["mat"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static MATLAB: TypeInfo = TypeInfo {
    label: "matlab",
    mime_type: "text/x-matlab",
    group: "code",
    description: "Matlab Source",
    extensions: &["m", "matlab"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MAX: TypeInfo = TypeInfo {
    label: "max",
    mime_type: "application/octet-stream",
    group: "image",
    description: "3ds Max scene",
    extensions: &["max"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MAYA: TypeInfo = TypeInfo {
    label: "maya",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Maya scene",
    extensions: &["ma", "mb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MBTILES: TypeInfo = TypeInfo {
    label: "mbtiles",
    mime_type: "application/octet-stream",
    group: "application",
    description: "MBTiles tile set",
    extensions: &["mbtiles"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MHT: TypeInfo = TypeInfo {
    label: "mht",
    mime_type: "application/x-mimearchive",
    group: "code",
    description: "MHTML document",
    extensions: &["mht"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MIDI: TypeInfo = TypeInfo {
    label: "midi",
    mime_type: "audio/midi",
    group: "audio",
    description: "Midi",
    extensions: &["mid"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static MINIDUMP: TypeInfo = TypeInfo {
    label: "minidump",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Windows minidump",
    extensions: &["dmp", "mdmp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static MKV: TypeInfo = TypeInfo {
    label: "mkv",
    mime_type: "video/x-matroska",
    group: "video",
    description: "Matroska",
    extensions: &["mkv"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static MP2: TypeInfo = TypeInfo {
    label: "mp2",
    mime_type: "audio/mpeg",
    group: "audio",
    description: "MP2 stream",
    extensions: &["mp2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MP3: TypeInfo = TypeInfo {
    label: "mp3",
    mime_type: "audio/mpeg",
    group: "audio",
    description: "MP3 media file",
    extensions: &["mp3"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MP4: TypeInfo = TypeInfo {
    label: "mp4",
    mime_type: "video/mp4",
    group: "video",
    description: "MP4 media file",
    extensions: &["mp4"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MPEG_PS: TypeInfo = TypeInfo {
    label: "mpeg_ps",
    mime_type: "video/mpeg",
    group: "video",
    description: "MPEG Program Stream",
    extensions: &["mpg", "mpeg", "vob", "ps", "m2p"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MPEGTS: TypeInfo = TypeInfo {
    label: "mpegts",
    mime_type: "video/MP2T",
    group: "video",
    description: "MPEG Transport stream",
    extensions: &["ts", "tsv", "tsa", "m2t"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static MSCOMPRESS: TypeInfo = TypeInfo {
    label: "mscompress",
    mime_type: "application/x-ms-compress-szdd",
    group: "archive",
    description: "MS Compress archive data",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MSGPACK: TypeInfo = TypeInfo {
    label: "msgpack",
    mime_type: "application/vnd.msgpack",
    group: "application",
    description: "MessagePack",
    extensions: &["mpk", "msgpack"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MSI: TypeInfo = TypeInfo {
    label: "msi",
    mime_type: "application/x-msi",
    group: "archive",
    description: "Microsoft Installer file",
    extensions: &["msi"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MSIX: TypeInfo = TypeInfo {
    label: "msix",
    mime_type: "application/msix",
    group: "application",
    description: "Windows app package",
    extensions: &["msix"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MST: TypeInfo = TypeInfo {
    label: "mst",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "Microsoft Installer transform",
    extensions: &["mst"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MTL: TypeInfo = TypeInfo {
    label: "mtl",
    mime_type: "model/mtl",
    group: "image",
    description: "Wavefront material library",
    extensions: &["mtl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static MUM: TypeInfo = TypeInfo {
    label: "mum",
    mime_type: "text/xml",
    group: "application",
    description: "Windows Update Package file",
    extensions: &["mum"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static MYSQL_STORAGE: TypeInfo = TypeInfo {
    label: "mysql_storage",
    mime_type: "application/octet-stream",
    group: "application",
    description: "MySQL / MariaDB storage",
    extensions: &["ibd", "myd", "myi"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static NETCDF: TypeInfo = TypeInfo {
    label: "netcdf",
    mime_type: "application/x-netcdf",
    group: "application",
    description: "NetCDF",
    extensions: &["cdf", "nc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static NETWARE_NLM: TypeInfo = TypeInfo {
    label: "netware_nlm",
    mime_type: "application/x-netware-nlm",
    group: "executable",
    description: "Novell NetWare Loadable Module",
    extensions: &["nlm", "dsk", "lan", "nam", "ham", "cdm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static NIFTI: TypeInfo = TypeInfo {
    label: "nifti",
    mime_type: "application/octet-stream",
    group: "application",
    description: "NIfTI neuroimaging data",
    extensions: &["nii"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static NPY: TypeInfo = TypeInfo {
    label: "npy",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Numpy Array",
    extensions: &["npy"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static NPZ: TypeInfo = TypeInfo {
    label: "npz",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "Numpy Arrays Archive",
    extensions: &["npz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static NRRD: TypeInfo = TypeInfo {
    label: "nrrd",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Nearly Raw Raster Data",
    extensions: &["nhdr", "nrrd"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static NUPKG: TypeInfo = TypeInfo {
    label: "nupkg",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "NuGet Package",
    extensions: &["nupkg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static OBJ: TypeInfo = TypeInfo {
    label: "obj",
    mime_type: "model/obj",
    group: "image",
    description: "Wavefront OBJ",
    extensions: &["obj"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static OBJECTIVEC: TypeInfo = TypeInfo {
    label: "objectivec",
    mime_type: "text/x-objcsrc",
    group: "code",
    description: "ObjectiveC source",
    extensions: &["m", "mm"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static OCAML: TypeInfo = TypeInfo {
    label: "ocaml",
    mime_type: "text/ocaml",
    group: "code",
    description: "OCaml",
    extensions: &["ml", "mli"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ODEX: TypeInfo = TypeInfo {
    label: "odex",
    mime_type: "application/x-android-dey",
    group: "executable",
    description: "Optimized Dalvik dex file",
    extensions: &["odex"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ODP: TypeInfo = TypeInfo {
    label: "odp",
    mime_type: "application/vnd.oasis.opendocument.presentation",
    group: "document",
    description: "OpenDocument Presentation",
    extensions: &["odp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ODS: TypeInfo = TypeInfo {
    label: "ods",
    mime_type: "application/vnd.oasis.opendocument.spreadsheet",
    group: "document",
    description: "OpenDocument Spreadsheet",
    extensions: &["ods"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ODT: TypeInfo = TypeInfo {
    label: "odt",
    mime_type: "application/vnd.oasis.opendocument.text",
    group: "document",
    description: "OpenDocument Text",
    extensions: &["odt"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static OGG: TypeInfo = TypeInfo {
    label: "ogg",
    mime_type: "audio/ogg",
    group: "audio",
    description: "Ogg data",
    extensions: &["ogg"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static OMF: TypeInfo = TypeInfo {
    label: "omf",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "OMF object",
    extensions: &["obj"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ONE: TypeInfo = TypeInfo {
    label: "one",
    mime_type: "application/msonenote",
    group: "document",
    description: "OneNote",
    extensions: &["one"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static ONNX: TypeInfo = TypeInfo {
    label: "onnx",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Open Neural Network Exchange",
    extensions: &["onnx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static OPENVINO_IR: TypeInfo = TypeInfo {
    label: "openvino_ir",
    mime_type: "text/plain",
    group: "application",
    description: "OpenVINO IR",
    extensions: &["xml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ORACLE_DB: TypeInfo = TypeInfo {
    label: "oracle_db",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Oracle database / export",
    extensions: &["dbf", "dmp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ORC: TypeInfo = TypeInfo {
    label: "orc",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Apache ORC",
    extensions: &["orc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static OSM: TypeInfo = TypeInfo {
    label: "osm",
    mime_type: "application/octet-stream",
    group: "application",
    description: "OpenStreetMap data",
    extensions: &["osm", "pbf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static OTF: TypeInfo = TypeInfo {
    label: "otf",
    mime_type: "font/otf",
    group: "font",
    description: "OpenType font",
    extensions: &["otf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static OUTLOOK: TypeInfo = TypeInfo {
    label: "outlook",
    mime_type: "application/vnd.ms-outlook",
    group: "application",
    description: "MS Outlook Message",
    extensions: &["msg", "pst", "ost"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PALMOS: TypeInfo = TypeInfo {
    label: "palmos",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Palm OS application",
    extensions: &["prc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static PARADOX: TypeInfo = TypeInfo {
    label: "paradox",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Paradox database",
    extensions: &["db"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PARQUET: TypeInfo = TypeInfo {
    label: "parquet",
    mime_type: "application/vnd.apache.parquet",
    group: "application",
    description: "Apache Parquet",
    extensions: &["pqt", "parquet"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static PASCAL: TypeInfo = TypeInfo {
    label: "pascal",
    mime_type: "text/x-pascal",
    group: "code",
    description: "Pascal source",
    extensions: &["pas", "pp"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PBM: TypeInfo = TypeInfo {
    label: "pbm",
    mime_type: "image/x-portable-anymap",
    group: "image",
    description: "Netpbm image",
    extensions: &["pbm", "pgm", "ppm", "pnm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static PBZX: TypeInfo = TypeInfo {
    label: "pbzx",
    mime_type: "application/x-pbzx",
    group: "archive",
    description: "Apple PBZX payload archive",
    extensions: &["pbzx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PCAP: TypeInfo = TypeInfo {
    label: "pcap",
    mime_type: "application/vnd.tcpdump.pcap",
    group: "application",
    description: "pcap capture file",
    extensions: &["pcap"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PCAPNG: TypeInfo = TypeInfo {
    label: "pcapng",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Packet capture PCAPNG",
    extensions: &["pcapng"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static PCD: TypeInfo = TypeInfo {
    label: "pcd",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Point Cloud Data",
    extensions: &["pcd"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PDB: TypeInfo = TypeInfo {
    label: "pdb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Windows Program Database",
    extensions: &["pdb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PDF: TypeInfo = TypeInfo {
    label: "pdf",
    mime_type: "application/pdf",
    group: "document",
    description: "PDF document",
    extensions: &["pdf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PEBIN: TypeInfo = TypeInfo {
    label: "pebin",
    mime_type: "application/x-dosexec",
    group: "executable",
    description: "PE Windows executable",
    extensions: &["exe", "dll"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PEM: TypeInfo = TypeInfo {
    label: "pem",
    mime_type: "application/x-pem-file",
    group: "application",
    description: "PEM certificate",
    extensions: &["pem"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PERL: TypeInfo = TypeInfo {
    label: "perl",
    mime_type: "text/x-perl",
    group: "code",
    description: "Perl source",
    extensions: &["pl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PFF2: TypeInfo = TypeInfo {
    label: "pff2",
    mime_type: "font/x-grub-pff2",
    group: "font",
    description: "GNU GRUB 2 PFF2 bitmap font",
    extensions: &["pf2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PGP: TypeInfo = TypeInfo {
    label: "pgp",
    mime_type: "application/pgp-keys",
    group: "application",
    description: "OpenPGP data",
    extensions: &["gpg", "pgp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static PHP: TypeInfo = TypeInfo {
    label: "php",
    mime_type: "text/x-php",
    group: "code",
    description: "PHP source",
    extensions: &["php"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PICKLE: TypeInfo = TypeInfo {
    label: "pickle",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Python pickle",
    extensions: &["pickle", "pkl"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PLY: TypeInfo = TypeInfo {
    label: "ply",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Polygon File Format",
    extensions: &["ply"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static PMTILES: TypeInfo = TypeInfo {
    label: "pmtiles",
    mime_type: "application/octet-stream",
    group: "application",
    description: "PMTiles",
    extensions: &["pmtiles"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PNG: TypeInfo = TypeInfo {
    label: "png",
    mime_type: "image/png",
    group: "image",
    description: "PNG image",
    extensions: &["png"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static PO: TypeInfo = TypeInfo {
    label: "po",
    mime_type: "text/gettext-translation",
    group: "application",
    description: "Portable Object (PO) for i18n",
    extensions: &["po"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static POSTGRES_DUMP: TypeInfo = TypeInfo {
    label: "postgres_dump",
    mime_type: "application/octet-stream",
    group: "application",
    description: "PostgreSQL dump",
    extensions: &["backup", "dump"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static POSTSCRIPT: TypeInfo = TypeInfo {
    label: "postscript",
    mime_type: "application/postscript",
    group: "document",
    description: "PostScript document",
    extensions: &["ps"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static POWERSHELL: TypeInfo = TypeInfo {
    label: "powershell",
    mime_type: "application/x-powershell",
    group: "code",
    description: "Powershell source",
    extensions: &["ps1"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PPT: TypeInfo = TypeInfo {
    label: "ppt",
    mime_type: "application/vnd.ms-powerpoint",
    group: "document",
    description: "Microsoft PowerPoint CDF document",
    extensions: &["ppt"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PPTX: TypeInfo = TypeInfo {
    label: "pptx",
    mime_type: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    group: "document",
    description: "Microsoft PowerPoint 2007+ document",
    extensions: &["pptx", "pptm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PREFETCH: TypeInfo = TypeInfo {
    label: "prefetch",
    mime_type: "application/x-windows-prefetch",
    group: "application",
    description: "Windows SuperFetch prefetch trace",
    extensions: &["pf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PRINTFOX: TypeInfo = TypeInfo {
    label: "printfox",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Commodore 64 Printfox bitmap",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PROLOG: TypeInfo = TypeInfo {
    label: "prolog",
    mime_type: "text/x-prolog",
    group: "code",
    description: "Prolog source",
    extensions: &["pl", "pro", "P"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PROTEINDB: TypeInfo = TypeInfo {
    label: "proteindb",
    mime_type: "text/plain",
    group: "application",
    description: "Protein DB",
    extensions: &["pdb"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PROTO: TypeInfo = TypeInfo {
    label: "proto",
    mime_type: "text/x-proto",
    group: "code",
    description: "Protocol buffer definition",
    extensions: &["proto"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PROTOBUF: TypeInfo = TypeInfo {
    label: "protobuf",
    mime_type: "application/protobuf",
    group: "application",
    description: "Protocol buffers",
    extensions: &["protobuf", "pb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PSD: TypeInfo = TypeInfo {
    label: "psd",
    mime_type: "image/vnd.adobe.photoshop",
    group: "image",
    description: "Adobe Photoshop",
    extensions: &["psd"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static PUB: TypeInfo = TypeInfo {
    label: "pub",
    mime_type: "application/x-mspublisher",
    group: "document",
    description: "Microsoft Publisher document",
    extensions: &["pub"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PYTHON: TypeInfo = TypeInfo {
    label: "python",
    mime_type: "text/x-python",
    group: "code",
    description: "Python source",
    extensions: &["py", "pyi"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PYTHONBYTECODE: TypeInfo = TypeInfo {
    label: "pythonbytecode",
    mime_type: "application/x-bytecode.python",
    group: "executable",
    description: "Python compiled bytecode",
    extensions: &["pyc", "pyo"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PYTHONPAR: TypeInfo = TypeInfo {
    label: "pythonpar",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "Self-executing Python archive",
    extensions: &["par", "pyz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static PYTORCH: TypeInfo = TypeInfo {
    label: "pytorch",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Pytorch storage file",
    extensions: &["pt", "pth"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static PYTORCH_EXPORT: TypeInfo = TypeInfo {
    label: "pytorch_export",
    mime_type: "application/octet-stream",
    group: "application",
    description: "PyTorch exported program",
    extensions: &["pt2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static QGIS: TypeInfo = TypeInfo {
    label: "qgis",
    mime_type: "application/octet-stream",
    group: "application",
    description: "QGIS project archive",
    extensions: &["qgz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static QOI: TypeInfo = TypeInfo {
    label: "qoi",
    mime_type: "image/x-qoi",
    group: "image",
    description: "Quite Ok Image",
    extensions: &["qoi"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static QT: TypeInfo = TypeInfo {
    label: "qt",
    mime_type: "video/quicktime",
    group: "video",
    description: "QuickTime",
    extensions: &["mov"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static R: TypeInfo = TypeInfo {
    label: "r",
    mime_type: "text/x-R",
    group: "code",
    description: "R (language)",
    extensions: &["R"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RANDOMBYTES: TypeInfo = TypeInfo {
    label: "randombytes",
    mime_type: "application/octet-stream",
    group: "unknown",
    description: "Random bytes",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static RANDOMTXT: TypeInfo = TypeInfo {
    label: "randomtxt",
    mime_type: "text/plain",
    group: "text",
    description: "Random text",
    extensions: &[],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static RAR: TypeInfo = TypeInfo {
    label: "rar",
    mime_type: "application/vnd.rar",
    group: "archive",
    description: "RAR archive data",
    extensions: &["rar"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static RDATA: TypeInfo = TypeInfo {
    label: "rdata",
    mime_type: "application/octet-stream",
    group: "application",
    description: "R serialized data",
    extensions: &["rda", "rdata", "rds"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static RDF: TypeInfo = TypeInfo {
    label: "rdf",
    mime_type: "application/rdf+xml",
    group: "text",
    description: "Resource Description Framework document (RDF)",
    extensions: &["rdf"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RDP: TypeInfo = TypeInfo {
    label: "rdp",
    mime_type: "text/plain",
    group: "application",
    description: "Remote Desktop configuration",
    extensions: &["rdp"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static REALM: TypeInfo = TypeInfo {
    label: "realm",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Realm database",
    extensions: &["realm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static REDIS_AOF: TypeInfo = TypeInfo {
    label: "redis_aof",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Redis append-only log",
    extensions: &["aof"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static REDIS_RDB: TypeInfo = TypeInfo {
    label: "redis_rdb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Redis snapshot",
    extensions: &["rdb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static RHINOCEROS: TypeInfo = TypeInfo {
    label: "rhinoceros",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Rhino 3DM",
    extensions: &["3dm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static RLIB: TypeInfo = TypeInfo {
    label: "rlib",
    mime_type: "application/x-archive",
    group: "archive",
    description: "Rust library",
    extensions: &["rlib"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ROBLOX_RBXM: TypeInfo = TypeInfo {
    label: "roblox_rbxm",
    mime_type: "application/x-roblox-model",
    group: "image",
    description: "Roblox binary model",
    extensions: &["rbxm", "rbxl"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ROCKSDB: TypeInfo = TypeInfo {
    label: "rocksdb",
    mime_type: "application/octet-stream",
    group: "application",
    description: "RocksDB",
    extensions: &["sst"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static RPM: TypeInfo = TypeInfo {
    label: "rpm",
    mime_type: "application/x-rpm",
    group: "archive",
    description: "RedHat Package Manager archive (RPM)",
    extensions: &["rpm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RST: TypeInfo = TypeInfo {
    label: "rst",
    mime_type: "text/x-rst",
    group: "text",
    description: "ReStructuredText document",
    extensions: &["rst"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RTF: TypeInfo = TypeInfo {
    label: "rtf",
    mime_type: "text/rtf",
    group: "text",
    description: "Rich Text Format document",
    extensions: &["rtf"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RUBY: TypeInfo = TypeInfo {
    label: "ruby",
    mime_type: "application/x-ruby",
    group: "code",
    description: "Ruby source",
    extensions: &["rb"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RUST: TypeInfo = TypeInfo {
    label: "rust",
    mime_type: "application/x-rust",
    group: "code",
    description: "Rust source",
    extensions: &["rs"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static RZIP: TypeInfo = TypeInfo {
    label: "rzip",
    mime_type: "application/x-rzip",
    group: "archive",
    description: "Rzip",
    extensions: &["rz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SAFETENSORS: TypeInfo = TypeInfo {
    label: "safetensors",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Safetensors",
    extensions: &["safetensors"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SAS: TypeInfo = TypeInfo {
    label: "sas",
    mime_type: "application/octet-stream",
    group: "application",
    description: "SAS dataset / transport",
    extensions: &["sas7bdat", "xpt"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SCALA: TypeInfo = TypeInfo {
    label: "scala",
    mime_type: "application/x-scala",
    group: "code",
    description: "Scala source",
    extensions: &["scala"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SCRIPTWSF: TypeInfo = TypeInfo {
    label: "scriptwsf",
    mime_type: "text/xml",
    group: "code",
    description: "Windows Script File",
    extensions: &["wsf"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SCSS: TypeInfo = TypeInfo {
    label: "scss",
    mime_type: "text/x-scss",
    group: "code",
    description: "SCSS source",
    extensions: &["scss"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SEGY: TypeInfo = TypeInfo {
    label: "segy",
    mime_type: "application/octet-stream",
    group: "application",
    description: "SEG-Y seismic data",
    extensions: &["segy", "sgy"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SEVENZIP: TypeInfo = TypeInfo {
    label: "sevenzip",
    mime_type: "application/x-7z-compressed",
    group: "archive",
    description: "7-zip archive data",
    extensions: &["7z"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static SGML: TypeInfo = TypeInfo {
    label: "sgml",
    mime_type: "application/sgml",
    group: "text",
    description: "SGML document",
    extensions: &["sgml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SH3D: TypeInfo = TypeInfo {
    label: "sh3d",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Sweet Home 3D design",
    extensions: &["sh3d"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SHAPEFILE: TypeInfo = TypeInfo {
    label: "shapefile",
    mime_type: "application/octet-stream",
    group: "application",
    description: "ESRI Shapefile",
    extensions: &["dbf", "prj", "shp", "shx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SHELL: TypeInfo = TypeInfo {
    label: "shell",
    mime_type: "text/x-shellscript",
    group: "code",
    description: "Shell script",
    extensions: &["sh"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SIT: TypeInfo = TypeInfo {
    label: "sit",
    mime_type: "application/x-stuffit",
    group: "archive",
    description: "StuffIt archive",
    extensions: &["sit"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SITX: TypeInfo = TypeInfo {
    label: "sitx",
    mime_type: "application/x-stuffitx",
    group: "archive",
    description: "StuffIt X archive",
    extensions: &["sitx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SKETCHUP: TypeInfo = TypeInfo {
    label: "sketchup",
    mime_type: "application/octet-stream",
    group: "image",
    description: "SketchUp model",
    extensions: &["skp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SKOPS: TypeInfo = TypeInfo {
    label: "skops",
    mime_type: "application/octet-stream",
    group: "application",
    description: "skops model",
    extensions: &["skops"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SMALI: TypeInfo = TypeInfo {
    label: "smali",
    mime_type: "application/x-smali",
    group: "code",
    description: "Smali source",
    extensions: &["smali"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SNAP: TypeInfo = TypeInfo {
    label: "snap",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "Snap archive",
    extensions: &["snap"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SOLIDITY: TypeInfo = TypeInfo {
    label: "solidity",
    mime_type: "text/plain",
    group: "code",
    description: "Solidity source",
    extensions: &["sol"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SPIRV: TypeInfo = TypeInfo {
    label: "spirv",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "SPIR-V",
    extensions: &["spv"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SPSS: TypeInfo = TypeInfo {
    label: "spss",
    mime_type: "application/octet-stream",
    group: "application",
    description: "SPSS dataset",
    extensions: &["por", "sav", "zsav"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static SQL: TypeInfo = TypeInfo {
    label: "sql",
    mime_type: "application/x-sql",
    group: "code",
    description: "SQL source",
    extensions: &["sql"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SQLITE: TypeInfo = TypeInfo {
    label: "sqlite",
    mime_type: "application/vnd.sqlite3",
    group: "application",
    description: "SQLite database",
    extensions: &["sqlite", "sqlite3"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SQUASHFS: TypeInfo = TypeInfo {
    label: "squashfs",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "Squash filesystem",
    extensions: &["sqfs", "squashfs"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static SRECORD: TypeInfo = TypeInfo {
    label: "srecord",
    mime_type: "text/plain",
    group: "executable",
    description: "Motorola S-record firmware",
    extensions: &["s19", "srec"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SRT: TypeInfo = TypeInfo {
    label: "srt",
    mime_type: "text/srt",
    group: "application",
    description: "SubRip Text Format",
    extensions: &["srt"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static STATA: TypeInfo = TypeInfo {
    label: "stata",
    mime_type: "application/octet-stream",
    group: "application",
    description: "Stata dataset",
    extensions: &["dta"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static STEP: TypeInfo = TypeInfo {
    label: "step",
    mime_type: "model/step",
    group: "image",
    description: "ISO 10303 STEP CAD model",
    extensions: &["step", "stp"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static STLBINARY: TypeInfo = TypeInfo {
    label: "stlbinary",
    mime_type: "application/sla",
    group: "image",
    description: "Stereolithography CAD (binary)",
    extensions: &["stl"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static STLTEXT: TypeInfo = TypeInfo {
    label: "stltext",
    mime_type: "application/sla",
    group: "image",
    description: "Stereolithography CAD (text)",
    extensions: &["stl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SUM: TypeInfo = TypeInfo {
    label: "sum",
    mime_type: "text/plain",
    group: "application",
    description: "Checksum file",
    extensions: &["sum"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SVD: TypeInfo = TypeInfo {
    label: "svd",
    mime_type: "application/xml",
    group: "code",
    description: "CMSIS System View Description",
    extensions: &["svd"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static SVG: TypeInfo = TypeInfo {
    label: "svg",
    mime_type: "image/svg+xml",
    group: "image",
    description: "SVG Scalable Vector Graphics image data",
    extensions: &["svg"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SWF: TypeInfo = TypeInfo {
    label: "swf",
    mime_type: "application/x-shockwave-flash",
    group: "executable",
    description: "Small Web Format",
    extensions: &["swf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static SWIFT: TypeInfo = TypeInfo {
    label: "swift",
    mime_type: "text/x-swift",
    group: "code",
    description: "Swift",
    extensions: &["swift"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static SYMLINK: TypeInfo = TypeInfo {
    label: "symlink",
    mime_type: "inode/symlink",
    group: "inode",
    description: "Symbolic link",
    extensions: &[],
    is_text: false,
    in_heuristics: true,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static TAR: TypeInfo = TypeInfo {
    label: "tar",
    mime_type: "application/x-tar",
    group: "archive",
    description: "POSIX tar archive",
    extensions: &["tar"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TCL: TypeInfo = TypeInfo {
    label: "tcl",
    mime_type: "application/x-tcl",
    group: "code",
    description: "Tcl",
    extensions: &["tcl"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TENSORFLOWJS: TypeInfo = TypeInfo {
    label: "tensorflowjs",
    mime_type: "text/plain",
    group: "application",
    description: "TensorFlow.js model",
    extensions: &["json"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static TEXTPROTO: TypeInfo = TypeInfo {
    label: "textproto",
    mime_type: "text/plain",
    group: "code",
    description: "Text protocol buffer",
    extensions: &["textproto", "textpb", "pbtxt"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TFLITE: TypeInfo = TypeInfo {
    label: "tflite",
    mime_type: "application/octet-stream",
    group: "application",
    description: "TensorFlow Lite / LiteRT",
    extensions: &["tflite"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static TGA: TypeInfo = TypeInfo {
    label: "tga",
    mime_type: "image/x-tga",
    group: "image",
    description: "Targa image data",
    extensions: &["tga"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static THUMBSDB: TypeInfo = TypeInfo {
    label: "thumbsdb",
    mime_type: "image/vnd.ms-thumb",
    group: "application",
    description: "Windows thumbnail cache",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TIFF: TypeInfo = TypeInfo {
    label: "tiff",
    mime_type: "image/tiff",
    group: "image",
    description: "TIFF image data",
    extensions: &["tiff", "tif"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TMDX: TypeInfo = TypeInfo {
    label: "tmdx",
    mime_type: "application/octet-stream",
    group: "document",
    description: "SoftMaker TextMaker document",
    extensions: &["tmdx", "tmvx"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static TOML: TypeInfo = TypeInfo {
    label: "toml",
    mime_type: "application/toml",
    group: "text",
    description: "Tom's obvious, minimal language",
    extensions: &["toml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TORCHSCRIPT: TypeInfo = TypeInfo {
    label: "torchscript",
    mime_type: "application/octet-stream",
    group: "application",
    description: "TorchScript archive",
    extensions: &["pt"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static TORRENT: TypeInfo = TypeInfo {
    label: "torrent",
    mime_type: "application/x-bittorrent",
    group: "application",
    description: "BitTorrent file",
    extensions: &["torrent"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TSV: TypeInfo = TypeInfo {
    label: "tsv",
    mime_type: "text/tab-separated-values",
    group: "code",
    description: "TSV document",
    extensions: &["tsv"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TTF: TypeInfo = TypeInfo {
    label: "ttf",
    mime_type: "font/sfnt",
    group: "font",
    description: "TrueType Font data",
    extensions: &["ttf", "ttc"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TWIG: TypeInfo = TypeInfo {
    label: "twig",
    mime_type: "text/x-twig",
    group: "code",
    description: "Twig template",
    extensions: &["twig"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TXT: TypeInfo = TypeInfo {
    label: "txt",
    mime_type: "text/plain",
    group: "text",
    description: "Generic text document",
    extensions: &["txt"],
    is_text: true,
    in_heuristics: true,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static TYPESCRIPT: TypeInfo = TypeInfo {
    label: "typescript",
    mime_type: "application/typescript",
    group: "code",
    description: "TypeScript source",
    extensions: &["ts", "mts", "cts"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static UDF: TypeInfo = TypeInfo {
    label: "udf",
    mime_type: "application/x-udf-image",
    group: "archive",
    description: "Universal Disc Format",
    extensions: &["udf", "iso"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static UEFI_FV: TypeInfo = TypeInfo {
    label: "uefi_fv",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "UEFI firmware volume",
    extensions: &["fd", "fv"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static UF2: TypeInfo = TypeInfo {
    label: "uf2",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "UF2 firmware",
    extensions: &["uf2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static UNDEFINED: TypeInfo = TypeInfo {
    label: "undefined",
    mime_type: "application/undefined",
    group: "undefined",
    description: "Undefined",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static UNITYFS: TypeInfo = TypeInfo {
    label: "unityfs",
    mime_type: "application/x-unity-assetbundle",
    group: "archive",
    description: "Unity AssetBundle archive",
    extensions: &["bundle", "unity3d", "assets"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static UNIXCOMPRESS: TypeInfo = TypeInfo {
    label: "unixcompress",
    mime_type: "application/x-compress",
    group: "archive",
    description: "Unix compress archive data",
    extensions: &["z"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static UNKNOWN: TypeInfo = TypeInfo {
    label: "unknown",
    mime_type: "application/octet-stream",
    group: "unknown",
    description: "Unknown binary data",
    extensions: &[],
    is_text: false,
    in_heuristics: true,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static UNSUPPORTED: TypeInfo = TypeInfo {
    label: "unsupported",
    mime_type: "inode/x-unsupported",
    group: "inode",
    description: "Unsupported file type",
    extensions: &[],
    is_text: false,
    in_heuristics: true,
    in_resolvers: false,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static USD: TypeInfo = TypeInfo {
    label: "usd",
    mime_type: "application/octet-stream",
    group: "image",
    description: "Universal Scene Description",
    extensions: &["usd", "usda", "usdc", "usdz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VBA: TypeInfo = TypeInfo {
    label: "vba",
    mime_type: "text/vbscript",
    group: "code",
    description: "MS Visual Basic source (VBA)",
    extensions: &["vbs", "vba", "vb"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static VBE: TypeInfo = TypeInfo {
    label: "vbe",
    mime_type: "application/octet-stream",
    group: "code",
    description: "Encoded VBScript",
    extensions: &["vbe", "jse"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VCARD: TypeInfo = TypeInfo {
    label: "vcard",
    mime_type: "text/vcard",
    group: "application",
    description: "vCard",
    extensions: &["vcard", "vcf"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VCDIFF: TypeInfo = TypeInfo {
    label: "vcdiff",
    mime_type: "application/x-vcdiff",
    group: "archive",
    description: "VCDIFF binary delta patch",
    extensions: &["vcdiff", "xdelta", "xdelta3"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VCF_GENOMICS: TypeInfo = TypeInfo {
    label: "vcf_genomics",
    mime_type: "text/plain",
    group: "application",
    description: "Variant Call Format",
    extensions: &["vcf"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VCS: TypeInfo = TypeInfo {
    label: "vcs",
    mime_type: "text/x-vcalendar",
    group: "application",
    description: "vCalendar",
    extensions: &["vcs"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VCXPROJ: TypeInfo = TypeInfo {
    label: "vcxproj",
    mime_type: "application/xml",
    group: "code",
    description: "Visual Studio MSBuild project",
    extensions: &["vcxproj"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static VERILOG: TypeInfo = TypeInfo {
    label: "verilog",
    mime_type: "text/x-verilog",
    group: "code",
    description: "Verilog source",
    extensions: &["v", "verilog", "vlg", "vh"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static VHD: TypeInfo = TypeInfo {
    label: "vhd",
    mime_type: "application/x-vhd",
    group: "archive",
    description: "Virtual Hard Disk",
    extensions: &["vhd"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static VHDL: TypeInfo = TypeInfo {
    label: "vhdl",
    mime_type: "text/x-vhdl",
    group: "code",
    description: "VHDL source",
    extensions: &["vhd"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static VIB: TypeInfo = TypeInfo {
    label: "vib",
    mime_type: "application/octet-stream",
    group: "archive",
    description: "VMware Installation Bundle",
    extensions: &["vib"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static VISIO: TypeInfo = TypeInfo {
    label: "visio",
    mime_type: "application/vnd.ms-visio.drawing.main+xml",
    group: "document",
    description: "Microsoft Visio",
    extensions: &["vsd", "vsdm", "vsdx", "vdw"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static VTK: TypeInfo = TypeInfo {
    label: "vtk",
    mime_type: "application/octet-stream",
    group: "image",
    description: "VTK dataset",
    extensions: &["vtk", "vtp", "vtu"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static VTT: TypeInfo = TypeInfo {
    label: "vtt",
    mime_type: "text/vtt",
    group: "text",
    description: "Web Video Text Tracks",
    extensions: &["vtt", "webvtt"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static VUE: TypeInfo = TypeInfo {
    label: "vue",
    mime_type: "application/javascript",
    group: "code",
    description: "Vue source",
    extensions: &["vue"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static WAD: TypeInfo = TypeInfo {
    label: "wad",
    mime_type: "application/wad",
    group: "archive",
    description: "WAD",
    extensions: &["wad"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static WASM: TypeInfo = TypeInfo {
    label: "wasm",
    mime_type: "application/wasm",
    group: "executable",
    description: "Web Assembly",
    extensions: &["wasm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static WAV: TypeInfo = TypeInfo {
    label: "wav",
    mime_type: "audio/x-wav",
    group: "audio",
    description: "Waveform Audio file (WAV)",
    extensions: &["wav"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static WB3: TypeInfo = TypeInfo {
    label: "wb3",
    mime_type: "application/x-quattro-pro",
    group: "document",
    description: "Quattro Pro spreadsheet",
    extensions: &["wb1", "wb2", "wb3", "wq1", "wq2", "wkq"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static WEBM: TypeInfo = TypeInfo {
    label: "webm",
    mime_type: "video/webm",
    group: "video",
    description: "WebM media file",
    extensions: &["webm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static WEBP: TypeInfo = TypeInfo {
    label: "webp",
    mime_type: "image/webp",
    group: "image",
    description: "WebP media file",
    extensions: &["webp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static WIM: TypeInfo = TypeInfo {
    label: "wim",
    mime_type: "application/x-ms-wim",
    group: "archive",
    description: "Windows Imaging Format",
    extensions: &["wim", "swm", "esd"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static WINREGISTRY: TypeInfo = TypeInfo {
    label: "winregistry",
    mime_type: "text/x-ms-regedit",
    group: "application",
    description: "Windows Registry text",
    extensions: &["reg"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static WIREDTIGER: TypeInfo = TypeInfo {
    label: "wiredtiger",
    mime_type: "application/octet-stream",
    group: "application",
    description: "WiredTiger storage",
    extensions: &["wt"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static WKT: TypeInfo = TypeInfo {
    label: "wkt",
    mime_type: "text/plain",
    group: "application",
    description: "Well-Known Text geometry",
    extensions: &["wkt"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static WMA: TypeInfo = TypeInfo {
    label: "wma",
    mime_type: "audio/x-ms-wma",
    group: "audio",
    description: "Windows Media Audio",
    extensions: &["wma"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static WMF: TypeInfo = TypeInfo {
    label: "wmf",
    mime_type: "image/wmf",
    group: "image",
    description: "Windows metafile",
    extensions: &["wmf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static WMV: TypeInfo = TypeInfo {
    label: "wmv",
    mime_type: "video/x-ms-wmv",
    group: "video",
    description: "Windows Media Video",
    extensions: &["wmv"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static WOFF: TypeInfo = TypeInfo {
    label: "woff",
    mime_type: "font/woff",
    group: "font",
    description: "Web Open Font Format",
    extensions: &["woff"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static WOFF2: TypeInfo = TypeInfo {
    label: "woff2",
    mime_type: "font/woff2",
    group: "font",
    description: "Web Open Font Format v2",
    extensions: &["woff2"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static WORDPRO: TypeInfo = TypeInfo {
    label: "wordpro",
    mime_type: "application/vnd.lotus-wordpro",
    group: "document",
    description: "Lotus Word Pro document",
    extensions: &["lwp", "mwp"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static XAR: TypeInfo = TypeInfo {
    label: "xar",
    mime_type: "application/x-xar",
    group: "archive",
    description: "XAR archive compressed data",
    extensions: &["pkg", "xar"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: true,
};

pub(crate) static XCF: TypeInfo = TypeInfo {
    label: "xcf",
    mime_type: "image/x-xcf",
    group: "image",
    description: "Gimp image",
    extensions: &["xcf"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static XCOFF: TypeInfo = TypeInfo {
    label: "xcoff",
    mime_type: "application/octet-stream",
    group: "executable",
    description: "XCOFF",
    extensions: &["o"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

pub(crate) static XLS: TypeInfo = TypeInfo {
    label: "xls",
    mime_type: "application/vnd.ms-excel",
    group: "document",
    description: "Microsoft Excel CDF document",
    extensions: &["xls"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static XLSB: TypeInfo = TypeInfo {
    label: "xlsb",
    mime_type: "application/vnd.ms-excel.sheet.binary.macroEnabled.12",
    group: "document",
    description: "Microsoft Excel 2007+ document (binary format)",
    extensions: &["xlsb"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static XLSX: TypeInfo = TypeInfo {
    label: "xlsx",
    mime_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    group: "document",
    description: "Microsoft Excel 2007+ document",
    extensions: &["xlsx", "xlsm"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static XML: TypeInfo = TypeInfo {
    label: "xml",
    mime_type: "text/xml",
    group: "code",
    description: "XML document",
    extensions: &["xml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static XPI: TypeInfo = TypeInfo {
    label: "xpi",
    mime_type: "application/zip",
    group: "archive",
    description: "Compressed installation archive (XPI)",
    extensions: &["xpi"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static XSD: TypeInfo = TypeInfo {
    label: "xsd",
    mime_type: "application/xml",
    group: "code",
    description: "XML Schema",
    extensions: &["xsd"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static XZ: TypeInfo = TypeInfo {
    label: "xz",
    mime_type: "application/x-xz",
    group: "archive",
    description: "XZ compressed data",
    extensions: &["xz"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static YAML: TypeInfo = TypeInfo {
    label: "yaml",
    mime_type: "application/x-yaml",
    group: "code",
    description: "YAML source",
    extensions: &["yml", "yaml"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static YARA: TypeInfo = TypeInfo {
    label: "yara",
    mime_type: "text/x-yara",
    group: "code",
    description: "YARA rule",
    extensions: &["yar", "yara"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ZBRUSH: TypeInfo = TypeInfo {
    label: "zbrush",
    mime_type: "application/octet-stream",
    group: "image",
    description: "ZBrush project / tool",
    extensions: &["zpr", "ztl"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: false,
};

pub(crate) static ZIG: TypeInfo = TypeInfo {
    label: "zig",
    mime_type: "text/zig",
    group: "code",
    description: "Zig source",
    extensions: &["zig"],
    is_text: true,
    in_heuristics: false,
    in_resolvers: false,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ZIP: TypeInfo = TypeInfo {
    label: "zip",
    mime_type: "application/zip",
    group: "archive",
    description: "Zip archive data",
    extensions: &["zip"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ZLIBSTREAM: TypeInfo = TypeInfo {
    label: "zlibstream",
    mime_type: "application/zlib",
    group: "archive",
    description: "zlib compressed data",
    extensions: &[],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: true,
    vetoed_by_resolvers: false,
};

pub(crate) static ZST: TypeInfo = TypeInfo {
    label: "zst",
    mime_type: "application/zstd",
    group: "archive",
    description: "Zstandard",
    extensions: &["zst"],
    is_text: false,
    in_heuristics: false,
    in_resolvers: true,
    in_ml_model: false,
    vetoed_by_resolvers: true,
};

impl TypeInfo {
    /// All file type information ordered by label.
    pub const ALL: [&'static Self; 434] = [
        &_123,
        &_3DS,
        &_3DSM,
        &_3DSX,
        &_3GP,
        &_3MF,
        &ACCESS,
        &ACE,
        &AFF,
        &AI,
        &AIDL,
        &ALEMBIC,
        &AMIGA_HUNK,
        &AMR,
        &ANDROID_BOOT,
        &ANI,
        &AOUT,
        &APK,
        &APPLEBPLIST,
        &APPLEDOUBLE,
        &APPLEPLIST,
        &APPLESINGLE,
        &AR,
        &ARC,
        &ARCGRID,
        &ARJ,
        &ARROW,
        &ARSC,
        &ASAR,
        &ASD,
        &ASF,
        &ASM,
        &ASP,
        &ATARI_TOS,
        &AU,
        &AUTOHOTKEY,
        &AUTOIT,
        &AVI,
        &AVIF,
        &AVRO,
        &AWK,
        &AXML,
        &BAM,
        &BATCH,
        &BAZEL,
        &BEAM,
        &BERKELEYDB,
        &BIB,
        &BLEND,
        &BLURAY_INDX,
        &BMP,
        &BPG,
        &BPL,
        &BSON,
        &BZIP,
        &BZIP3,
        &C,
        &CAB,
        &CASTLEDB,
        &CAT,
        &CATBOOST,
        &CBOR,
        &CDF,
        &CHM,
        &CHROMIUM_PAK,
        &CINEMA4D,
        &CLOJURE,
        &CMAKE,
        &COBOL,
        &COFF,
        &COFFEESCRIPT,
        &COLLADA,
        &CPP,
        &CRAM,
        &CRT,
        &CRX,
        &CS,
        &CSPROJ,
        &CSS,
        &CSV,
        &CUBIN,
        &CUSTOM_DESTINATIONS,
        &DART,
        &DB2,
        &DBASE,
        &DDS,
        &DEB,
        &DEGAS,
        &DEX,
        &DFM,
        &DICOM,
        &DIFF,
        &DIRECTORY,
        &DM,
        &DMG,
        &DOC,
        &DOCKERFILE,
        &DOCX,
        &DOSMBR,
        &DOTX,
        &DSSTORE,
        &DUCKDB,
        &DWG,
        &DXBC,
        &DXF,
        &DXIL,
        &ELF,
        &ELIXIR,
        &EMF,
        &EML,
        &EMPTY,
        &EPUB,
        &ERB,
        &ERDAS,
        &ERLANG,
        &ESE,
        &FASTA,
        &FASTQ,
        &FBX,
        &FILEMAKER,
        &FIREBIRD,
        &FITS,
        &FLAC,
        &FLATGEOBUF,
        &FLV,
        &FORTRAN,
        &FPX,
        &FREEDESKTOP_MIME_MAGIC,
        &GEMFILE,
        &GEMSPEC,
        &GEOJSON,
        &GEOPACKAGE,
        &GGML,
        &GGUF,
        &GIF,
        &GITATTRIBUTES,
        &GITMODULES,
        &GLTF,
        &GML,
        &GO,
        &GPX,
        &GRADLE,
        &GRIB,
        &GROOVY,
        &GZIP,
        &H2,
        &H5,
        &HANDLEBARS,
        &HASKELL,
        &HCL,
        &HDF4,
        &HEIF,
        &HFS,
        &HLP,
        &HTA,
        &HTACCESS,
        &HTML,
        &HVE,
        &HWP,
        &ICC,
        &ICNS,
        &ICO,
        &ICS,
        &IGES,
        &IGNOREFILE,
        &ILBM,
        &IMG,
        &INI,
        &INTELHEX,
        &INTERNETSHORTCUT,
        &IOSAPP,
        &IPS_PATCH,
        &IPYNB,
        &ISO,
        &JAR,
        &JAVA,
        &JAVA_PACK200,
        &JAVABYTECODE,
        &JAVASCRIPT,
        &JINJA,
        &JNG,
        &JNLP,
        &JP2,
        &JPEG,
        &JSON,
        &JSONL,
        &JULIA,
        &JXL,
        &KERAS,
        &KML,
        &KMZ,
        &KOALA,
        &KOTLIN,
        &LAS,
        &LATEX,
        &LEVELDB,
        &LHA,
        &LIGHTWAVE,
        &LISP,
        &LLVM_BITCODE,
        &LLVM_IR,
        &LMDB,
        &LNK,
        &LRZ,
        &LUA,
        &LUABYTECODE,
        &LZ,
        &LZ4,
        &LZX,
        &M3U,
        &M4,
        &MACHO,
        &MAFF,
        &MAKEFILE,
        &MAPINFO,
        &MARKDOWN,
        &MAT,
        &MATLAB,
        &MAX,
        &MAYA,
        &MBTILES,
        &MHT,
        &MIDI,
        &MINIDUMP,
        &MKV,
        &MP2,
        &MP3,
        &MP4,
        &MPEG_PS,
        &MPEGTS,
        &MSCOMPRESS,
        &MSGPACK,
        &MSI,
        &MSIX,
        &MST,
        &MTL,
        &MUM,
        &MYSQL_STORAGE,
        &NETCDF,
        &NETWARE_NLM,
        &NIFTI,
        &NPY,
        &NPZ,
        &NRRD,
        &NUPKG,
        &OBJ,
        &OBJECTIVEC,
        &OCAML,
        &ODEX,
        &ODP,
        &ODS,
        &ODT,
        &OGG,
        &OMF,
        &ONE,
        &ONNX,
        &OPENVINO_IR,
        &ORACLE_DB,
        &ORC,
        &OSM,
        &OTF,
        &OUTLOOK,
        &PALMOS,
        &PARADOX,
        &PARQUET,
        &PASCAL,
        &PBM,
        &PBZX,
        &PCAP,
        &PCAPNG,
        &PCD,
        &PDB,
        &PDF,
        &PEBIN,
        &PEM,
        &PERL,
        &PFF2,
        &PGP,
        &PHP,
        &PICKLE,
        &PLY,
        &PMTILES,
        &PNG,
        &PO,
        &POSTGRES_DUMP,
        &POSTSCRIPT,
        &POWERSHELL,
        &PPT,
        &PPTX,
        &PREFETCH,
        &PRINTFOX,
        &PROLOG,
        &PROTEINDB,
        &PROTO,
        &PROTOBUF,
        &PSD,
        &PUB,
        &PYTHON,
        &PYTHONBYTECODE,
        &PYTHONPAR,
        &PYTORCH,
        &PYTORCH_EXPORT,
        &QGIS,
        &QOI,
        &QT,
        &R,
        &RANDOMBYTES,
        &RANDOMTXT,
        &RAR,
        &RDATA,
        &RDF,
        &RDP,
        &REALM,
        &REDIS_AOF,
        &REDIS_RDB,
        &RHINOCEROS,
        &RLIB,
        &ROBLOX_RBXM,
        &ROCKSDB,
        &RPM,
        &RST,
        &RTF,
        &RUBY,
        &RUST,
        &RZIP,
        &SAFETENSORS,
        &SAS,
        &SCALA,
        &SCRIPTWSF,
        &SCSS,
        &SEGY,
        &SEVENZIP,
        &SGML,
        &SH3D,
        &SHAPEFILE,
        &SHELL,
        &SIT,
        &SITX,
        &SKETCHUP,
        &SKOPS,
        &SMALI,
        &SNAP,
        &SOLIDITY,
        &SPIRV,
        &SPSS,
        &SQL,
        &SQLITE,
        &SQUASHFS,
        &SRECORD,
        &SRT,
        &STATA,
        &STEP,
        &STLBINARY,
        &STLTEXT,
        &SUM,
        &SVD,
        &SVG,
        &SWF,
        &SWIFT,
        &SYMLINK,
        &TAR,
        &TCL,
        &TENSORFLOWJS,
        &TEXTPROTO,
        &TFLITE,
        &TGA,
        &THUMBSDB,
        &TIFF,
        &TMDX,
        &TOML,
        &TORCHSCRIPT,
        &TORRENT,
        &TSV,
        &TTF,
        &TWIG,
        &TXT,
        &TYPESCRIPT,
        &UDF,
        &UEFI_FV,
        &UF2,
        &UNDEFINED,
        &UNITYFS,
        &UNIXCOMPRESS,
        &UNKNOWN,
        &UNSUPPORTED,
        &USD,
        &VBA,
        &VBE,
        &VCARD,
        &VCDIFF,
        &VCF_GENOMICS,
        &VCS,
        &VCXPROJ,
        &VERILOG,
        &VHD,
        &VHDL,
        &VIB,
        &VISIO,
        &VTK,
        &VTT,
        &VUE,
        &WAD,
        &WASM,
        &WAV,
        &WB3,
        &WEBM,
        &WEBP,
        &WIM,
        &WINREGISTRY,
        &WIREDTIGER,
        &WKT,
        &WMA,
        &WMF,
        &WMV,
        &WOFF,
        &WOFF2,
        &WORDPRO,
        &XAR,
        &XCF,
        &XCOFF,
        &XLS,
        &XLSB,
        &XLSX,
        &XML,
        &XPI,
        &XSD,
        &XZ,
        &YAML,
        &YARA,
        &ZBRUSH,
        &ZIG,
        &ZIP,
        &ZLIBSTREAM,
        &ZST,
    ];
}

/// Content types for regular files.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContentType {
    /// Lotus 1-2-3 worksheet
    _123,
    /// Nintendo 3DS ROM
    _3ds,
    /// 3D studio Max
    _3dsm,
    /// Nintendo 3DS homebrew
    _3dsx,
    /// 3GPP multimedia file
    _3gp,
    /// 3D Manufacturing Format
    _3mf,
    /// Microsoft Access database
    Access,
    /// ACE archive
    Ace,
    /// Hunspell Affix
    Aff,
    /// Adobe Illustrator Artwork
    Ai,
    /// Android Interface Definition Language
    Aidl,
    /// Alembic geometry cache
    Alembic,
    /// AmigaOS Hunk executable
    AmigaHunk,
    /// Adaptive Multi-Rate audio
    Amr,
    /// Android boot image
    AndroidBoot,
    /// Animated cursor
    Ani,
    /// a.out object / executable
    Aout,
    /// Android package
    Apk,
    /// Apple binary property list
    Applebplist,
    /// AppleDouble
    Appledouble,
    /// Apple property list
    Appleplist,
    /// AppleSingle
    Applesingle,
    /// AR Archive
    Ar,
    /// ARC archive
    Arc,
    /// ESRI ASCII Grid
    Arcgrid,
    /// ARJ archive
    Arj,
    /// Apache Arrow
    Arrow,
    /// Android compiled resource table
    Arsc,
    /// Electron ASAR archive
    Asar,
    /// ASD archive
    Asd,
    /// Microsoft Advanced Systems Format
    Asf,
    /// Assembly
    Asm,
    /// ASP source
    Asp,
    /// Atari TOS executable
    AtariTos,
    /// NeXT/Sun AU
    Au,
    /// AutoHotKey script
    Autohotkey,
    /// AutoIt script
    Autoit,
    /// Audio Video Interleave
    Avi,
    /// AV1 Image File Format
    Avif,
    /// Apache Avro binary
    Avro,
    /// Awk
    Awk,
    /// Android binary XML
    Axml,
    /// BAM alignment
    Bam,
    /// DOS batch file
    Batch,
    /// Bazel build file
    Bazel,
    /// Erlang BEAM
    Beam,
    /// Berkeley DB
    Berkeleydb,
    /// BibTeX
    Bib,
    /// Blender scene
    Blend,
    /// Blu-ray Disc index table
    BlurayIndx,
    /// BMP image data
    Bmp,
    /// BPG
    Bpg,
    /// BCPL source
    Bpl,
    /// BSON
    Bson,
    /// bzip2 compressed data
    Bzip,
    /// bzip3 compressed data
    Bzip3,
    /// C source
    C,
    /// Microsoft Cabinet archive data
    Cab,
    /// CastleDB
    Castledb,
    /// Windows Catalog file
    Cat,
    /// CatBoost model
    Catboost,
    /// CBOR
    Cbor,
    /// Common Data Format
    Cdf,
    /// MS Windows HtmlHelp Data
    Chm,
    /// Chromium resource pack
    ChromiumPak,
    /// Cinema 4D scene
    Cinema4d,
    /// Clojure
    Clojure,
    /// CMake build file
    Cmake,
    /// Cobol
    Cobol,
    /// Intel 80386 COFF
    Coff,
    /// CoffeeScript
    Coffeescript,
    /// COLLADA digital asset
    Collada,
    /// C++ source
    Cpp,
    /// CRAM alignment
    Cram,
    /// Certificates (binary format)
    Crt,
    /// Google Chrome extension
    Crx,
    /// C# source
    Cs,
    /// .NET project config
    Csproj,
    /// CSS source
    Css,
    /// CSV document
    Csv,
    /// NVIDIA CUDA binary
    Cubin,
    /// Windows Jump List custom destinations
    CustomDestinations,
    /// Dart source
    Dart,
    /// IBM DB2 database / backup
    Db2,
    /// dBASE / FoxPro table
    Dbase,
    /// DirectDraw Surface texture
    Dds,
    /// Debian binary package
    Deb,
    /// Atari ST DEGAS image
    Degas,
    /// Dalvik dex file
    Dex,
    /// Delphi binary form resource
    Dfm,
    /// DICOM
    Dicom,
    /// Diff file
    Diff,
    /// Dream Maker
    Dm,
    /// Apple disk image
    Dmg,
    /// Microsoft Word CDF document
    Doc,
    /// Dockerfile
    Dockerfile,
    /// Microsoft Word 2007+ document
    Docx,
    /// Master boot record
    Dosmbr,
    /// Office Word 2007 template
    Dotx,
    /// Application Desktop Services Store
    Dsstore,
    /// DuckDB database
    Duckdb,
    /// Autocad Drawing
    Dwg,
    /// DirectX bytecode shader container
    Dxbc,
    /// Autocad Drawing Exchange Format
    Dxf,
    /// DirectX Intermediate Language shader
    Dxil,
    /// ELF executable
    Elf,
    /// Elixir script
    Elixir,
    /// Windows Enhanced Metafile image data
    Emf,
    /// RFC 822 mail
    Eml,
    /// Empty file
    Empty,
    /// EPUB document
    Epub,
    /// Embedded Ruby source
    Erb,
    /// ERDAS Imagine
    Erdas,
    /// Erlang source
    Erlang,
    /// Microsoft ESE database
    Ese,
    /// FASTA sequence data
    Fasta,
    /// FASTQ sequence data
    Fastq,
    /// Autodesk FBX
    Fbx,
    /// FileMaker database
    Filemaker,
    /// Firebird / InterBase database
    Firebird,
    /// FITS astronomy data
    Fits,
    /// FLAC audio bitstream data
    Flac,
    /// FlatGeobuf
    Flatgeobuf,
    /// Flash Video
    Flv,
    /// Fortran
    Fortran,
    /// Flashpix
    Fpx,
    /// Freedesktop shared MIME magic rules
    FreedesktopMimeMagic,
    /// Gemfile file
    Gemfile,
    /// Gemspec file
    Gemspec,
    /// GeoJSON
    Geojson,
    /// OGC GeoPackage
    Geopackage,
    /// Legacy GGML model
    Ggml,
    /// GGUF
    Gguf,
    /// GIF image data
    Gif,
    /// Gitattributes file
    Gitattributes,
    /// Gitmodules file
    Gitmodules,
    /// glTF
    Gltf,
    /// Geography Markup Language
    Gml,
    /// Golang source
    Go,
    /// GPS Exchange Format
    Gpx,
    /// Gradle source
    Gradle,
    /// GRIB meteorological data
    Grib,
    /// Groovy source
    Groovy,
    /// gzip compressed data
    Gzip,
    /// H2 database
    H2,
    /// Hierarchical Data Format v5
    H5,
    /// Handlebars source
    Handlebars,
    /// Haskell source
    Haskell,
    /// HashiCorp configuration language
    Hcl,
    /// HDF4
    Hdf4,
    /// High Efficiency Image File
    Heif,
    /// Apple HFS filesystem image
    Hfs,
    /// MS Windows help
    Hlp,
    /// HTML Application
    Hta,
    /// Apache access configuration
    Htaccess,
    /// HTML document
    Html,
    /// Windows Registry hive
    Hve,
    /// Hangul Word Processor
    Hwp,
    /// ICC profile
    Icc,
    /// Mac OS X icon
    Icns,
    /// MS Windows icon resource
    Ico,
    /// Internet Calendaring and Scheduling
    Ics,
    /// IGES CAD exchange
    Iges,
    /// Ignorefile
    Ignorefile,
    /// Amiga IFF ILBM image
    Ilbm,
    /// FAT disk image
    Img,
    /// INI configuration file
    Ini,
    /// Intel HEX
    Intelhex,
    /// MS Windows Internet shortcut
    Internetshortcut,
    /// iOS app package
    Iosapp,
    /// International Patching System binary patch
    IpsPatch,
    /// Jupyter notebook
    Ipynb,
    /// ISO 9660 CD-ROM filesystem data
    Iso,
    /// Java archive data (JAR)
    Jar,
    /// Java source
    Java,
    /// Java Pack200 compressed JAR archive
    JavaPack200,
    /// Java compiled bytecode
    Javabytecode,
    /// JavaScript source
    Javascript,
    /// Jinja template
    Jinja,
    /// JPEG network graphics
    Jng,
    /// Java Network Launch Protocol
    Jnlp,
    /// JPEG 2000 image
    Jp2,
    /// JPEG image data
    Jpeg,
    /// JSON document
    Json,
    /// JSONL document
    Jsonl,
    /// Julia source
    Julia,
    /// JPEG XL
    Jxl,
    /// Keras model archive
    Keras,
    /// Keyhole Markup Language
    Kml,
    /// Keyhole Markup Language archive
    Kmz,
    /// Commodore 64 Koala Painter image
    Koala,
    /// Kotlin source
    Kotlin,
    /// LAS point cloud
    Las,
    /// LaTeX document
    Latex,
    /// LevelDB
    Leveldb,
    /// LHarc archive
    Lha,
    /// LightWave object / scene
    Lightwave,
    /// Lisp source
    Lisp,
    /// LLVM bitcode
    LlvmBitcode,
    /// LLVM textual IR
    LlvmIr,
    /// LMDB
    Lmdb,
    /// MS Windows shortcut
    Lnk,
    /// LRZip
    Lrz,
    /// Lua
    Lua,
    /// Lua bytecode
    Luabytecode,
    /// LZip
    Lz,
    /// LZ4
    Lz4,
    /// LZX archive
    Lzx,
    /// M3U playlist
    M3u,
    /// GNU Macro
    M4,
    /// Mach-O executable
    Macho,
    /// Mozilla Archive Format
    Maff,
    /// Makefile source
    Makefile,
    /// MapInfo dataset
    Mapinfo,
    /// Markdown document
    Markdown,
    /// MATLAB MAT data
    Mat,
    /// Matlab Source
    Matlab,
    /// 3ds Max scene
    Max,
    /// Maya scene
    Maya,
    /// MBTiles tile set
    Mbtiles,
    /// MHTML document
    Mht,
    /// Midi
    Midi,
    /// Windows minidump
    Minidump,
    /// Matroska
    Mkv,
    /// MP2 stream
    Mp2,
    /// MP3 media file
    Mp3,
    /// MP4 media file
    Mp4,
    /// MPEG Program Stream
    MpegPs,
    /// MPEG Transport stream
    Mpegts,
    /// MS Compress archive data
    Mscompress,
    /// MessagePack
    Msgpack,
    /// Microsoft Installer file
    Msi,
    /// Windows app package
    Msix,
    /// Microsoft Installer transform
    Mst,
    /// Wavefront material library
    Mtl,
    /// Windows Update Package file
    Mum,
    /// MySQL / MariaDB storage
    MysqlStorage,
    /// NetCDF
    Netcdf,
    /// Novell NetWare Loadable Module
    NetwareNlm,
    /// NIfTI neuroimaging data
    Nifti,
    /// Numpy Array
    Npy,
    /// Numpy Arrays Archive
    Npz,
    /// Nearly Raw Raster Data
    Nrrd,
    /// NuGet Package
    Nupkg,
    /// Wavefront OBJ
    Obj,
    /// ObjectiveC source
    Objectivec,
    /// OCaml
    Ocaml,
    /// Optimized Dalvik dex file
    Odex,
    /// OpenDocument Presentation
    Odp,
    /// OpenDocument Spreadsheet
    Ods,
    /// OpenDocument Text
    Odt,
    /// Ogg data
    Ogg,
    /// OMF object
    Omf,
    /// OneNote
    One,
    /// Open Neural Network Exchange
    Onnx,
    /// OpenVINO IR
    OpenvinoIr,
    /// Oracle database / export
    OracleDb,
    /// Apache ORC
    Orc,
    /// OpenStreetMap data
    Osm,
    /// OpenType font
    Otf,
    /// MS Outlook Message
    Outlook,
    /// Palm OS application
    Palmos,
    /// Paradox database
    Paradox,
    /// Apache Parquet
    Parquet,
    /// Pascal source
    Pascal,
    /// Netpbm image
    Pbm,
    /// Apple PBZX payload archive
    Pbzx,
    /// pcap capture file
    Pcap,
    /// Packet capture PCAPNG
    Pcapng,
    /// Point Cloud Data
    Pcd,
    /// Windows Program Database
    Pdb,
    /// PDF document
    Pdf,
    /// PE Windows executable
    Pebin,
    /// PEM certificate
    Pem,
    /// Perl source
    Perl,
    /// GNU GRUB 2 PFF2 bitmap font
    Pff2,
    /// OpenPGP data
    Pgp,
    /// PHP source
    Php,
    /// Python pickle
    Pickle,
    /// Polygon File Format
    Ply,
    /// PMTiles
    Pmtiles,
    /// PNG image
    Png,
    /// Portable Object (PO) for i18n
    Po,
    /// PostgreSQL dump
    PostgresDump,
    /// PostScript document
    Postscript,
    /// Powershell source
    Powershell,
    /// Microsoft PowerPoint CDF document
    Ppt,
    /// Microsoft PowerPoint 2007+ document
    Pptx,
    /// Windows SuperFetch prefetch trace
    Prefetch,
    /// Commodore 64 Printfox bitmap
    Printfox,
    /// Prolog source
    Prolog,
    /// Protein DB
    Proteindb,
    /// Protocol buffer definition
    Proto,
    /// Protocol buffers
    Protobuf,
    /// Adobe Photoshop
    Psd,
    /// Microsoft Publisher document
    Pub,
    /// Python source
    Python,
    /// Python compiled bytecode
    Pythonbytecode,
    /// Self-executing Python archive
    Pythonpar,
    /// Pytorch storage file
    Pytorch,
    /// PyTorch exported program
    PytorchExport,
    /// QGIS project archive
    Qgis,
    /// Quite Ok Image
    Qoi,
    /// QuickTime
    Qt,
    /// R (language)
    R,
    /// Random bytes
    Randombytes,
    /// Random text
    Randomtxt,
    /// RAR archive data
    Rar,
    /// R serialized data
    Rdata,
    /// Resource Description Framework document (RDF)
    Rdf,
    /// Remote Desktop configuration
    Rdp,
    /// Realm database
    Realm,
    /// Redis append-only log
    RedisAof,
    /// Redis snapshot
    RedisRdb,
    /// Rhino 3DM
    Rhinoceros,
    /// Rust library
    Rlib,
    /// Roblox binary model
    RobloxRbxm,
    /// RocksDB
    Rocksdb,
    /// RedHat Package Manager archive (RPM)
    Rpm,
    /// ReStructuredText document
    Rst,
    /// Rich Text Format document
    Rtf,
    /// Ruby source
    Ruby,
    /// Rust source
    Rust,
    /// Rzip
    Rzip,
    /// Safetensors
    Safetensors,
    /// SAS dataset / transport
    Sas,
    /// Scala source
    Scala,
    /// Windows Script File
    Scriptwsf,
    /// SCSS source
    Scss,
    /// SEG-Y seismic data
    Segy,
    /// 7-zip archive data
    Sevenzip,
    /// SGML document
    Sgml,
    /// Sweet Home 3D design
    Sh3d,
    /// ESRI Shapefile
    Shapefile,
    /// Shell script
    Shell,
    /// StuffIt archive
    Sit,
    /// StuffIt X archive
    Sitx,
    /// SketchUp model
    Sketchup,
    /// skops model
    Skops,
    /// Smali source
    Smali,
    /// Snap archive
    Snap,
    /// Solidity source
    Solidity,
    /// SPIR-V
    Spirv,
    /// SPSS dataset
    Spss,
    /// SQL source
    Sql,
    /// SQLite database
    Sqlite,
    /// Squash filesystem
    Squashfs,
    /// Motorola S-record firmware
    Srecord,
    /// SubRip Text Format
    Srt,
    /// Stata dataset
    Stata,
    /// ISO 10303 STEP CAD model
    Step,
    /// Stereolithography CAD (binary)
    Stlbinary,
    /// Stereolithography CAD (text)
    Stltext,
    /// Checksum file
    Sum,
    /// CMSIS System View Description
    Svd,
    /// SVG Scalable Vector Graphics image data
    Svg,
    /// Small Web Format
    Swf,
    /// Swift
    Swift,
    /// POSIX tar archive
    Tar,
    /// Tcl
    Tcl,
    /// TensorFlow.js model
    Tensorflowjs,
    /// Text protocol buffer
    Textproto,
    /// TensorFlow Lite / LiteRT
    Tflite,
    /// Targa image data
    Tga,
    /// Windows thumbnail cache
    Thumbsdb,
    /// TIFF image data
    Tiff,
    /// SoftMaker TextMaker document
    Tmdx,
    /// Tom's obvious, minimal language
    Toml,
    /// TorchScript archive
    Torchscript,
    /// BitTorrent file
    Torrent,
    /// TSV document
    Tsv,
    /// TrueType Font data
    Ttf,
    /// Twig template
    Twig,
    /// Generic text document
    Txt,
    /// TypeScript source
    Typescript,
    /// Universal Disc Format
    Udf,
    /// UEFI firmware volume
    UefiFv,
    /// UF2 firmware
    Uf2,
    /// Undefined
    Undefined,
    /// Unity AssetBundle archive
    Unityfs,
    /// Unix compress archive data
    Unixcompress,
    /// Unknown binary data
    Unknown,
    /// Universal Scene Description
    Usd,
    /// MS Visual Basic source (VBA)
    Vba,
    /// Encoded VBScript
    Vbe,
    /// vCard
    Vcard,
    /// VCDIFF binary delta patch
    Vcdiff,
    /// Variant Call Format
    VcfGenomics,
    /// vCalendar
    Vcs,
    /// Visual Studio MSBuild project
    Vcxproj,
    /// Verilog source
    Verilog,
    /// Virtual Hard Disk
    Vhd,
    /// VHDL source
    Vhdl,
    /// VMware Installation Bundle
    Vib,
    /// Microsoft Visio
    Visio,
    /// VTK dataset
    Vtk,
    /// Web Video Text Tracks
    Vtt,
    /// Vue source
    Vue,
    /// WAD
    Wad,
    /// Web Assembly
    Wasm,
    /// Waveform Audio file (WAV)
    Wav,
    /// Quattro Pro spreadsheet
    Wb3,
    /// WebM media file
    Webm,
    /// WebP media file
    Webp,
    /// Windows Imaging Format
    Wim,
    /// Windows Registry text
    Winregistry,
    /// WiredTiger storage
    Wiredtiger,
    /// Well-Known Text geometry
    Wkt,
    /// Windows Media Audio
    Wma,
    /// Windows metafile
    Wmf,
    /// Windows Media Video
    Wmv,
    /// Web Open Font Format
    Woff,
    /// Web Open Font Format v2
    Woff2,
    /// Lotus Word Pro document
    Wordpro,
    /// XAR archive compressed data
    Xar,
    /// Gimp image
    Xcf,
    /// XCOFF
    Xcoff,
    /// Microsoft Excel CDF document
    Xls,
    /// Microsoft Excel 2007+ document (binary format)
    Xlsb,
    /// Microsoft Excel 2007+ document
    Xlsx,
    /// XML document
    Xml,
    /// Compressed installation archive (XPI)
    Xpi,
    /// XML Schema
    Xsd,
    /// XZ compressed data
    Xz,
    /// YAML source
    Yaml,
    /// YARA rule
    Yara,
    /// ZBrush project / tool
    Zbrush,
    /// Zig source
    Zig,
    /// Zip archive data
    Zip,
    /// zlib compressed data
    Zlibstream,
    /// Zstandard
    Zst,
}

impl ContentType {
    /// Returns a content type from its label.
    pub fn from_label(label: &str) -> Option<Self> {
        Some(match label {
            "123" => Self::_123,
            "3ds" => Self::_3ds,
            "3dsm" => Self::_3dsm,
            "3dsx" => Self::_3dsx,
            "3gp" => Self::_3gp,
            "3mf" => Self::_3mf,
            "access" => Self::Access,
            "ace" => Self::Ace,
            "aff" => Self::Aff,
            "ai" => Self::Ai,
            "aidl" => Self::Aidl,
            "alembic" => Self::Alembic,
            "amiga_hunk" => Self::AmigaHunk,
            "amr" => Self::Amr,
            "android_boot" => Self::AndroidBoot,
            "ani" => Self::Ani,
            "aout" => Self::Aout,
            "apk" => Self::Apk,
            "applebplist" => Self::Applebplist,
            "appledouble" => Self::Appledouble,
            "appleplist" => Self::Appleplist,
            "applesingle" => Self::Applesingle,
            "ar" => Self::Ar,
            "arc" => Self::Arc,
            "arcgrid" => Self::Arcgrid,
            "arj" => Self::Arj,
            "arrow" => Self::Arrow,
            "arsc" => Self::Arsc,
            "asar" => Self::Asar,
            "asd" => Self::Asd,
            "asf" => Self::Asf,
            "asm" => Self::Asm,
            "asp" => Self::Asp,
            "atari_tos" => Self::AtariTos,
            "au" => Self::Au,
            "autohotkey" => Self::Autohotkey,
            "autoit" => Self::Autoit,
            "avi" => Self::Avi,
            "avif" => Self::Avif,
            "avro" => Self::Avro,
            "awk" => Self::Awk,
            "axml" => Self::Axml,
            "bam" => Self::Bam,
            "batch" => Self::Batch,
            "bazel" => Self::Bazel,
            "beam" => Self::Beam,
            "berkeleydb" => Self::Berkeleydb,
            "bib" => Self::Bib,
            "blend" => Self::Blend,
            "bluray_indx" => Self::BlurayIndx,
            "bmp" => Self::Bmp,
            "bpg" => Self::Bpg,
            "bpl" => Self::Bpl,
            "bson" => Self::Bson,
            "bzip" => Self::Bzip,
            "bzip3" => Self::Bzip3,
            "c" => Self::C,
            "cab" => Self::Cab,
            "castledb" => Self::Castledb,
            "cat" => Self::Cat,
            "catboost" => Self::Catboost,
            "cbor" => Self::Cbor,
            "cdf" => Self::Cdf,
            "chm" => Self::Chm,
            "chromium_pak" => Self::ChromiumPak,
            "cinema4d" => Self::Cinema4d,
            "clojure" => Self::Clojure,
            "cmake" => Self::Cmake,
            "cobol" => Self::Cobol,
            "coff" => Self::Coff,
            "coffeescript" => Self::Coffeescript,
            "collada" => Self::Collada,
            "cpp" => Self::Cpp,
            "cram" => Self::Cram,
            "crt" => Self::Crt,
            "crx" => Self::Crx,
            "cs" => Self::Cs,
            "csproj" => Self::Csproj,
            "css" => Self::Css,
            "csv" => Self::Csv,
            "cubin" => Self::Cubin,
            "custom_destinations" => Self::CustomDestinations,
            "dart" => Self::Dart,
            "db2" => Self::Db2,
            "dbase" => Self::Dbase,
            "dds" => Self::Dds,
            "deb" => Self::Deb,
            "degas" => Self::Degas,
            "dex" => Self::Dex,
            "dfm" => Self::Dfm,
            "dicom" => Self::Dicom,
            "diff" => Self::Diff,
            "dm" => Self::Dm,
            "dmg" => Self::Dmg,
            "doc" => Self::Doc,
            "dockerfile" => Self::Dockerfile,
            "docx" => Self::Docx,
            "dosmbr" => Self::Dosmbr,
            "dotx" => Self::Dotx,
            "dsstore" => Self::Dsstore,
            "duckdb" => Self::Duckdb,
            "dwg" => Self::Dwg,
            "dxbc" => Self::Dxbc,
            "dxf" => Self::Dxf,
            "dxil" => Self::Dxil,
            "elf" => Self::Elf,
            "elixir" => Self::Elixir,
            "emf" => Self::Emf,
            "eml" => Self::Eml,
            "empty" => Self::Empty,
            "epub" => Self::Epub,
            "erb" => Self::Erb,
            "erdas" => Self::Erdas,
            "erlang" => Self::Erlang,
            "ese" => Self::Ese,
            "fasta" => Self::Fasta,
            "fastq" => Self::Fastq,
            "fbx" => Self::Fbx,
            "filemaker" => Self::Filemaker,
            "firebird" => Self::Firebird,
            "fits" => Self::Fits,
            "flac" => Self::Flac,
            "flatgeobuf" => Self::Flatgeobuf,
            "flv" => Self::Flv,
            "fortran" => Self::Fortran,
            "fpx" => Self::Fpx,
            "freedesktop_mime_magic" => Self::FreedesktopMimeMagic,
            "gemfile" => Self::Gemfile,
            "gemspec" => Self::Gemspec,
            "geojson" => Self::Geojson,
            "geopackage" => Self::Geopackage,
            "ggml" => Self::Ggml,
            "gguf" => Self::Gguf,
            "gif" => Self::Gif,
            "gitattributes" => Self::Gitattributes,
            "gitmodules" => Self::Gitmodules,
            "gltf" => Self::Gltf,
            "gml" => Self::Gml,
            "go" => Self::Go,
            "gpx" => Self::Gpx,
            "gradle" => Self::Gradle,
            "grib" => Self::Grib,
            "groovy" => Self::Groovy,
            "gzip" => Self::Gzip,
            "h2" => Self::H2,
            "h5" => Self::H5,
            "handlebars" => Self::Handlebars,
            "haskell" => Self::Haskell,
            "hcl" => Self::Hcl,
            "hdf4" => Self::Hdf4,
            "heif" => Self::Heif,
            "hfs" => Self::Hfs,
            "hlp" => Self::Hlp,
            "hta" => Self::Hta,
            "htaccess" => Self::Htaccess,
            "html" => Self::Html,
            "hve" => Self::Hve,
            "hwp" => Self::Hwp,
            "icc" => Self::Icc,
            "icns" => Self::Icns,
            "ico" => Self::Ico,
            "ics" => Self::Ics,
            "iges" => Self::Iges,
            "ignorefile" => Self::Ignorefile,
            "ilbm" => Self::Ilbm,
            "img" => Self::Img,
            "ini" => Self::Ini,
            "intelhex" => Self::Intelhex,
            "internetshortcut" => Self::Internetshortcut,
            "iosapp" => Self::Iosapp,
            "ips_patch" => Self::IpsPatch,
            "ipynb" => Self::Ipynb,
            "iso" => Self::Iso,
            "jar" => Self::Jar,
            "java" => Self::Java,
            "java_pack200" => Self::JavaPack200,
            "javabytecode" => Self::Javabytecode,
            "javascript" => Self::Javascript,
            "jinja" => Self::Jinja,
            "jng" => Self::Jng,
            "jnlp" => Self::Jnlp,
            "jp2" => Self::Jp2,
            "jpeg" => Self::Jpeg,
            "json" => Self::Json,
            "jsonl" => Self::Jsonl,
            "julia" => Self::Julia,
            "jxl" => Self::Jxl,
            "keras" => Self::Keras,
            "kml" => Self::Kml,
            "kmz" => Self::Kmz,
            "koala" => Self::Koala,
            "kotlin" => Self::Kotlin,
            "las" => Self::Las,
            "latex" => Self::Latex,
            "leveldb" => Self::Leveldb,
            "lha" => Self::Lha,
            "lightwave" => Self::Lightwave,
            "lisp" => Self::Lisp,
            "llvm_bitcode" => Self::LlvmBitcode,
            "llvm_ir" => Self::LlvmIr,
            "lmdb" => Self::Lmdb,
            "lnk" => Self::Lnk,
            "lrz" => Self::Lrz,
            "lua" => Self::Lua,
            "luabytecode" => Self::Luabytecode,
            "lz" => Self::Lz,
            "lz4" => Self::Lz4,
            "lzx" => Self::Lzx,
            "m3u" => Self::M3u,
            "m4" => Self::M4,
            "macho" => Self::Macho,
            "maff" => Self::Maff,
            "makefile" => Self::Makefile,
            "mapinfo" => Self::Mapinfo,
            "markdown" => Self::Markdown,
            "mat" => Self::Mat,
            "matlab" => Self::Matlab,
            "max" => Self::Max,
            "maya" => Self::Maya,
            "mbtiles" => Self::Mbtiles,
            "mht" => Self::Mht,
            "midi" => Self::Midi,
            "minidump" => Self::Minidump,
            "mkv" => Self::Mkv,
            "mp2" => Self::Mp2,
            "mp3" => Self::Mp3,
            "mp4" => Self::Mp4,
            "mpeg_ps" => Self::MpegPs,
            "mpegts" => Self::Mpegts,
            "mscompress" => Self::Mscompress,
            "msgpack" => Self::Msgpack,
            "msi" => Self::Msi,
            "msix" => Self::Msix,
            "mst" => Self::Mst,
            "mtl" => Self::Mtl,
            "mum" => Self::Mum,
            "mysql_storage" => Self::MysqlStorage,
            "netcdf" => Self::Netcdf,
            "netware_nlm" => Self::NetwareNlm,
            "nifti" => Self::Nifti,
            "npy" => Self::Npy,
            "npz" => Self::Npz,
            "nrrd" => Self::Nrrd,
            "nupkg" => Self::Nupkg,
            "obj" => Self::Obj,
            "objectivec" => Self::Objectivec,
            "ocaml" => Self::Ocaml,
            "odex" => Self::Odex,
            "odp" => Self::Odp,
            "ods" => Self::Ods,
            "odt" => Self::Odt,
            "ogg" => Self::Ogg,
            "omf" => Self::Omf,
            "one" => Self::One,
            "onnx" => Self::Onnx,
            "openvino_ir" => Self::OpenvinoIr,
            "oracle_db" => Self::OracleDb,
            "orc" => Self::Orc,
            "osm" => Self::Osm,
            "otf" => Self::Otf,
            "outlook" => Self::Outlook,
            "palmos" => Self::Palmos,
            "paradox" => Self::Paradox,
            "parquet" => Self::Parquet,
            "pascal" => Self::Pascal,
            "pbm" => Self::Pbm,
            "pbzx" => Self::Pbzx,
            "pcap" => Self::Pcap,
            "pcapng" => Self::Pcapng,
            "pcd" => Self::Pcd,
            "pdb" => Self::Pdb,
            "pdf" => Self::Pdf,
            "pebin" => Self::Pebin,
            "pem" => Self::Pem,
            "perl" => Self::Perl,
            "pff2" => Self::Pff2,
            "pgp" => Self::Pgp,
            "php" => Self::Php,
            "pickle" => Self::Pickle,
            "ply" => Self::Ply,
            "pmtiles" => Self::Pmtiles,
            "png" => Self::Png,
            "po" => Self::Po,
            "postgres_dump" => Self::PostgresDump,
            "postscript" => Self::Postscript,
            "powershell" => Self::Powershell,
            "ppt" => Self::Ppt,
            "pptx" => Self::Pptx,
            "prefetch" => Self::Prefetch,
            "printfox" => Self::Printfox,
            "prolog" => Self::Prolog,
            "proteindb" => Self::Proteindb,
            "proto" => Self::Proto,
            "protobuf" => Self::Protobuf,
            "psd" => Self::Psd,
            "pub" => Self::Pub,
            "python" => Self::Python,
            "pythonbytecode" => Self::Pythonbytecode,
            "pythonpar" => Self::Pythonpar,
            "pytorch" => Self::Pytorch,
            "pytorch_export" => Self::PytorchExport,
            "qgis" => Self::Qgis,
            "qoi" => Self::Qoi,
            "qt" => Self::Qt,
            "r" => Self::R,
            "randombytes" => Self::Randombytes,
            "randomtxt" => Self::Randomtxt,
            "rar" => Self::Rar,
            "rdata" => Self::Rdata,
            "rdf" => Self::Rdf,
            "rdp" => Self::Rdp,
            "realm" => Self::Realm,
            "redis_aof" => Self::RedisAof,
            "redis_rdb" => Self::RedisRdb,
            "rhinoceros" => Self::Rhinoceros,
            "rlib" => Self::Rlib,
            "roblox_rbxm" => Self::RobloxRbxm,
            "rocksdb" => Self::Rocksdb,
            "rpm" => Self::Rpm,
            "rst" => Self::Rst,
            "rtf" => Self::Rtf,
            "ruby" => Self::Ruby,
            "rust" => Self::Rust,
            "rzip" => Self::Rzip,
            "safetensors" => Self::Safetensors,
            "sas" => Self::Sas,
            "scala" => Self::Scala,
            "scriptwsf" => Self::Scriptwsf,
            "scss" => Self::Scss,
            "segy" => Self::Segy,
            "sevenzip" => Self::Sevenzip,
            "sgml" => Self::Sgml,
            "sh3d" => Self::Sh3d,
            "shapefile" => Self::Shapefile,
            "shell" => Self::Shell,
            "sit" => Self::Sit,
            "sitx" => Self::Sitx,
            "sketchup" => Self::Sketchup,
            "skops" => Self::Skops,
            "smali" => Self::Smali,
            "snap" => Self::Snap,
            "solidity" => Self::Solidity,
            "spirv" => Self::Spirv,
            "spss" => Self::Spss,
            "sql" => Self::Sql,
            "sqlite" => Self::Sqlite,
            "squashfs" => Self::Squashfs,
            "srecord" => Self::Srecord,
            "srt" => Self::Srt,
            "stata" => Self::Stata,
            "step" => Self::Step,
            "stlbinary" => Self::Stlbinary,
            "stltext" => Self::Stltext,
            "sum" => Self::Sum,
            "svd" => Self::Svd,
            "svg" => Self::Svg,
            "swf" => Self::Swf,
            "swift" => Self::Swift,
            "tar" => Self::Tar,
            "tcl" => Self::Tcl,
            "tensorflowjs" => Self::Tensorflowjs,
            "textproto" => Self::Textproto,
            "tflite" => Self::Tflite,
            "tga" => Self::Tga,
            "thumbsdb" => Self::Thumbsdb,
            "tiff" => Self::Tiff,
            "tmdx" => Self::Tmdx,
            "toml" => Self::Toml,
            "torchscript" => Self::Torchscript,
            "torrent" => Self::Torrent,
            "tsv" => Self::Tsv,
            "ttf" => Self::Ttf,
            "twig" => Self::Twig,
            "txt" => Self::Txt,
            "typescript" => Self::Typescript,
            "udf" => Self::Udf,
            "uefi_fv" => Self::UefiFv,
            "uf2" => Self::Uf2,
            "undefined" => Self::Undefined,
            "unityfs" => Self::Unityfs,
            "unixcompress" => Self::Unixcompress,
            "unknown" => Self::Unknown,
            "usd" => Self::Usd,
            "vba" => Self::Vba,
            "vbe" => Self::Vbe,
            "vcard" => Self::Vcard,
            "vcdiff" => Self::Vcdiff,
            "vcf_genomics" => Self::VcfGenomics,
            "vcs" => Self::Vcs,
            "vcxproj" => Self::Vcxproj,
            "verilog" => Self::Verilog,
            "vhd" => Self::Vhd,
            "vhdl" => Self::Vhdl,
            "vib" => Self::Vib,
            "visio" => Self::Visio,
            "vtk" => Self::Vtk,
            "vtt" => Self::Vtt,
            "vue" => Self::Vue,
            "wad" => Self::Wad,
            "wasm" => Self::Wasm,
            "wav" => Self::Wav,
            "wb3" => Self::Wb3,
            "webm" => Self::Webm,
            "webp" => Self::Webp,
            "wim" => Self::Wim,
            "winregistry" => Self::Winregistry,
            "wiredtiger" => Self::Wiredtiger,
            "wkt" => Self::Wkt,
            "wma" => Self::Wma,
            "wmf" => Self::Wmf,
            "wmv" => Self::Wmv,
            "woff" => Self::Woff,
            "woff2" => Self::Woff2,
            "wordpro" => Self::Wordpro,
            "xar" => Self::Xar,
            "xcf" => Self::Xcf,
            "xcoff" => Self::Xcoff,
            "xls" => Self::Xls,
            "xlsb" => Self::Xlsb,
            "xlsx" => Self::Xlsx,
            "xml" => Self::Xml,
            "xpi" => Self::Xpi,
            "xsd" => Self::Xsd,
            "xz" => Self::Xz,
            "yaml" => Self::Yaml,
            "yara" => Self::Yara,
            "zbrush" => Self::Zbrush,
            "zig" => Self::Zig,
            "zip" => Self::Zip,
            "zlibstream" => Self::Zlibstream,
            "zst" => Self::Zst,
            _ => return None,
        })
    }

    /// Returns the content type information.
    pub fn info(self) -> &'static TypeInfo {
        match self {
            ContentType::_123 => &_123,
            ContentType::_3ds => &_3DS,
            ContentType::_3dsm => &_3DSM,
            ContentType::_3dsx => &_3DSX,
            ContentType::_3gp => &_3GP,
            ContentType::_3mf => &_3MF,
            ContentType::Access => &ACCESS,
            ContentType::Ace => &ACE,
            ContentType::Aff => &AFF,
            ContentType::Ai => &AI,
            ContentType::Aidl => &AIDL,
            ContentType::Alembic => &ALEMBIC,
            ContentType::AmigaHunk => &AMIGA_HUNK,
            ContentType::Amr => &AMR,
            ContentType::AndroidBoot => &ANDROID_BOOT,
            ContentType::Ani => &ANI,
            ContentType::Aout => &AOUT,
            ContentType::Apk => &APK,
            ContentType::Applebplist => &APPLEBPLIST,
            ContentType::Appledouble => &APPLEDOUBLE,
            ContentType::Appleplist => &APPLEPLIST,
            ContentType::Applesingle => &APPLESINGLE,
            ContentType::Ar => &AR,
            ContentType::Arc => &ARC,
            ContentType::Arcgrid => &ARCGRID,
            ContentType::Arj => &ARJ,
            ContentType::Arrow => &ARROW,
            ContentType::Arsc => &ARSC,
            ContentType::Asar => &ASAR,
            ContentType::Asd => &ASD,
            ContentType::Asf => &ASF,
            ContentType::Asm => &ASM,
            ContentType::Asp => &ASP,
            ContentType::AtariTos => &ATARI_TOS,
            ContentType::Au => &AU,
            ContentType::Autohotkey => &AUTOHOTKEY,
            ContentType::Autoit => &AUTOIT,
            ContentType::Avi => &AVI,
            ContentType::Avif => &AVIF,
            ContentType::Avro => &AVRO,
            ContentType::Awk => &AWK,
            ContentType::Axml => &AXML,
            ContentType::Bam => &BAM,
            ContentType::Batch => &BATCH,
            ContentType::Bazel => &BAZEL,
            ContentType::Beam => &BEAM,
            ContentType::Berkeleydb => &BERKELEYDB,
            ContentType::Bib => &BIB,
            ContentType::Blend => &BLEND,
            ContentType::BlurayIndx => &BLURAY_INDX,
            ContentType::Bmp => &BMP,
            ContentType::Bpg => &BPG,
            ContentType::Bpl => &BPL,
            ContentType::Bson => &BSON,
            ContentType::Bzip => &BZIP,
            ContentType::Bzip3 => &BZIP3,
            ContentType::C => &C,
            ContentType::Cab => &CAB,
            ContentType::Castledb => &CASTLEDB,
            ContentType::Cat => &CAT,
            ContentType::Catboost => &CATBOOST,
            ContentType::Cbor => &CBOR,
            ContentType::Cdf => &CDF,
            ContentType::Chm => &CHM,
            ContentType::ChromiumPak => &CHROMIUM_PAK,
            ContentType::Cinema4d => &CINEMA4D,
            ContentType::Clojure => &CLOJURE,
            ContentType::Cmake => &CMAKE,
            ContentType::Cobol => &COBOL,
            ContentType::Coff => &COFF,
            ContentType::Coffeescript => &COFFEESCRIPT,
            ContentType::Collada => &COLLADA,
            ContentType::Cpp => &CPP,
            ContentType::Cram => &CRAM,
            ContentType::Crt => &CRT,
            ContentType::Crx => &CRX,
            ContentType::Cs => &CS,
            ContentType::Csproj => &CSPROJ,
            ContentType::Css => &CSS,
            ContentType::Csv => &CSV,
            ContentType::Cubin => &CUBIN,
            ContentType::CustomDestinations => &CUSTOM_DESTINATIONS,
            ContentType::Dart => &DART,
            ContentType::Db2 => &DB2,
            ContentType::Dbase => &DBASE,
            ContentType::Dds => &DDS,
            ContentType::Deb => &DEB,
            ContentType::Degas => &DEGAS,
            ContentType::Dex => &DEX,
            ContentType::Dfm => &DFM,
            ContentType::Dicom => &DICOM,
            ContentType::Diff => &DIFF,
            ContentType::Dm => &DM,
            ContentType::Dmg => &DMG,
            ContentType::Doc => &DOC,
            ContentType::Dockerfile => &DOCKERFILE,
            ContentType::Docx => &DOCX,
            ContentType::Dosmbr => &DOSMBR,
            ContentType::Dotx => &DOTX,
            ContentType::Dsstore => &DSSTORE,
            ContentType::Duckdb => &DUCKDB,
            ContentType::Dwg => &DWG,
            ContentType::Dxbc => &DXBC,
            ContentType::Dxf => &DXF,
            ContentType::Dxil => &DXIL,
            ContentType::Elf => &ELF,
            ContentType::Elixir => &ELIXIR,
            ContentType::Emf => &EMF,
            ContentType::Eml => &EML,
            ContentType::Empty => &EMPTY,
            ContentType::Epub => &EPUB,
            ContentType::Erb => &ERB,
            ContentType::Erdas => &ERDAS,
            ContentType::Erlang => &ERLANG,
            ContentType::Ese => &ESE,
            ContentType::Fasta => &FASTA,
            ContentType::Fastq => &FASTQ,
            ContentType::Fbx => &FBX,
            ContentType::Filemaker => &FILEMAKER,
            ContentType::Firebird => &FIREBIRD,
            ContentType::Fits => &FITS,
            ContentType::Flac => &FLAC,
            ContentType::Flatgeobuf => &FLATGEOBUF,
            ContentType::Flv => &FLV,
            ContentType::Fortran => &FORTRAN,
            ContentType::Fpx => &FPX,
            ContentType::FreedesktopMimeMagic => &FREEDESKTOP_MIME_MAGIC,
            ContentType::Gemfile => &GEMFILE,
            ContentType::Gemspec => &GEMSPEC,
            ContentType::Geojson => &GEOJSON,
            ContentType::Geopackage => &GEOPACKAGE,
            ContentType::Ggml => &GGML,
            ContentType::Gguf => &GGUF,
            ContentType::Gif => &GIF,
            ContentType::Gitattributes => &GITATTRIBUTES,
            ContentType::Gitmodules => &GITMODULES,
            ContentType::Gltf => &GLTF,
            ContentType::Gml => &GML,
            ContentType::Go => &GO,
            ContentType::Gpx => &GPX,
            ContentType::Gradle => &GRADLE,
            ContentType::Grib => &GRIB,
            ContentType::Groovy => &GROOVY,
            ContentType::Gzip => &GZIP,
            ContentType::H2 => &H2,
            ContentType::H5 => &H5,
            ContentType::Handlebars => &HANDLEBARS,
            ContentType::Haskell => &HASKELL,
            ContentType::Hcl => &HCL,
            ContentType::Hdf4 => &HDF4,
            ContentType::Heif => &HEIF,
            ContentType::Hfs => &HFS,
            ContentType::Hlp => &HLP,
            ContentType::Hta => &HTA,
            ContentType::Htaccess => &HTACCESS,
            ContentType::Html => &HTML,
            ContentType::Hve => &HVE,
            ContentType::Hwp => &HWP,
            ContentType::Icc => &ICC,
            ContentType::Icns => &ICNS,
            ContentType::Ico => &ICO,
            ContentType::Ics => &ICS,
            ContentType::Iges => &IGES,
            ContentType::Ignorefile => &IGNOREFILE,
            ContentType::Ilbm => &ILBM,
            ContentType::Img => &IMG,
            ContentType::Ini => &INI,
            ContentType::Intelhex => &INTELHEX,
            ContentType::Internetshortcut => &INTERNETSHORTCUT,
            ContentType::Iosapp => &IOSAPP,
            ContentType::IpsPatch => &IPS_PATCH,
            ContentType::Ipynb => &IPYNB,
            ContentType::Iso => &ISO,
            ContentType::Jar => &JAR,
            ContentType::Java => &JAVA,
            ContentType::JavaPack200 => &JAVA_PACK200,
            ContentType::Javabytecode => &JAVABYTECODE,
            ContentType::Javascript => &JAVASCRIPT,
            ContentType::Jinja => &JINJA,
            ContentType::Jng => &JNG,
            ContentType::Jnlp => &JNLP,
            ContentType::Jp2 => &JP2,
            ContentType::Jpeg => &JPEG,
            ContentType::Json => &JSON,
            ContentType::Jsonl => &JSONL,
            ContentType::Julia => &JULIA,
            ContentType::Jxl => &JXL,
            ContentType::Keras => &KERAS,
            ContentType::Kml => &KML,
            ContentType::Kmz => &KMZ,
            ContentType::Koala => &KOALA,
            ContentType::Kotlin => &KOTLIN,
            ContentType::Las => &LAS,
            ContentType::Latex => &LATEX,
            ContentType::Leveldb => &LEVELDB,
            ContentType::Lha => &LHA,
            ContentType::Lightwave => &LIGHTWAVE,
            ContentType::Lisp => &LISP,
            ContentType::LlvmBitcode => &LLVM_BITCODE,
            ContentType::LlvmIr => &LLVM_IR,
            ContentType::Lmdb => &LMDB,
            ContentType::Lnk => &LNK,
            ContentType::Lrz => &LRZ,
            ContentType::Lua => &LUA,
            ContentType::Luabytecode => &LUABYTECODE,
            ContentType::Lz => &LZ,
            ContentType::Lz4 => &LZ4,
            ContentType::Lzx => &LZX,
            ContentType::M3u => &M3U,
            ContentType::M4 => &M4,
            ContentType::Macho => &MACHO,
            ContentType::Maff => &MAFF,
            ContentType::Makefile => &MAKEFILE,
            ContentType::Mapinfo => &MAPINFO,
            ContentType::Markdown => &MARKDOWN,
            ContentType::Mat => &MAT,
            ContentType::Matlab => &MATLAB,
            ContentType::Max => &MAX,
            ContentType::Maya => &MAYA,
            ContentType::Mbtiles => &MBTILES,
            ContentType::Mht => &MHT,
            ContentType::Midi => &MIDI,
            ContentType::Minidump => &MINIDUMP,
            ContentType::Mkv => &MKV,
            ContentType::Mp2 => &MP2,
            ContentType::Mp3 => &MP3,
            ContentType::Mp4 => &MP4,
            ContentType::MpegPs => &MPEG_PS,
            ContentType::Mpegts => &MPEGTS,
            ContentType::Mscompress => &MSCOMPRESS,
            ContentType::Msgpack => &MSGPACK,
            ContentType::Msi => &MSI,
            ContentType::Msix => &MSIX,
            ContentType::Mst => &MST,
            ContentType::Mtl => &MTL,
            ContentType::Mum => &MUM,
            ContentType::MysqlStorage => &MYSQL_STORAGE,
            ContentType::Netcdf => &NETCDF,
            ContentType::NetwareNlm => &NETWARE_NLM,
            ContentType::Nifti => &NIFTI,
            ContentType::Npy => &NPY,
            ContentType::Npz => &NPZ,
            ContentType::Nrrd => &NRRD,
            ContentType::Nupkg => &NUPKG,
            ContentType::Obj => &OBJ,
            ContentType::Objectivec => &OBJECTIVEC,
            ContentType::Ocaml => &OCAML,
            ContentType::Odex => &ODEX,
            ContentType::Odp => &ODP,
            ContentType::Ods => &ODS,
            ContentType::Odt => &ODT,
            ContentType::Ogg => &OGG,
            ContentType::Omf => &OMF,
            ContentType::One => &ONE,
            ContentType::Onnx => &ONNX,
            ContentType::OpenvinoIr => &OPENVINO_IR,
            ContentType::OracleDb => &ORACLE_DB,
            ContentType::Orc => &ORC,
            ContentType::Osm => &OSM,
            ContentType::Otf => &OTF,
            ContentType::Outlook => &OUTLOOK,
            ContentType::Palmos => &PALMOS,
            ContentType::Paradox => &PARADOX,
            ContentType::Parquet => &PARQUET,
            ContentType::Pascal => &PASCAL,
            ContentType::Pbm => &PBM,
            ContentType::Pbzx => &PBZX,
            ContentType::Pcap => &PCAP,
            ContentType::Pcapng => &PCAPNG,
            ContentType::Pcd => &PCD,
            ContentType::Pdb => &PDB,
            ContentType::Pdf => &PDF,
            ContentType::Pebin => &PEBIN,
            ContentType::Pem => &PEM,
            ContentType::Perl => &PERL,
            ContentType::Pff2 => &PFF2,
            ContentType::Pgp => &PGP,
            ContentType::Php => &PHP,
            ContentType::Pickle => &PICKLE,
            ContentType::Ply => &PLY,
            ContentType::Pmtiles => &PMTILES,
            ContentType::Png => &PNG,
            ContentType::Po => &PO,
            ContentType::PostgresDump => &POSTGRES_DUMP,
            ContentType::Postscript => &POSTSCRIPT,
            ContentType::Powershell => &POWERSHELL,
            ContentType::Ppt => &PPT,
            ContentType::Pptx => &PPTX,
            ContentType::Prefetch => &PREFETCH,
            ContentType::Printfox => &PRINTFOX,
            ContentType::Prolog => &PROLOG,
            ContentType::Proteindb => &PROTEINDB,
            ContentType::Proto => &PROTO,
            ContentType::Protobuf => &PROTOBUF,
            ContentType::Psd => &PSD,
            ContentType::Pub => &PUB,
            ContentType::Python => &PYTHON,
            ContentType::Pythonbytecode => &PYTHONBYTECODE,
            ContentType::Pythonpar => &PYTHONPAR,
            ContentType::Pytorch => &PYTORCH,
            ContentType::PytorchExport => &PYTORCH_EXPORT,
            ContentType::Qgis => &QGIS,
            ContentType::Qoi => &QOI,
            ContentType::Qt => &QT,
            ContentType::R => &R,
            ContentType::Randombytes => &RANDOMBYTES,
            ContentType::Randomtxt => &RANDOMTXT,
            ContentType::Rar => &RAR,
            ContentType::Rdata => &RDATA,
            ContentType::Rdf => &RDF,
            ContentType::Rdp => &RDP,
            ContentType::Realm => &REALM,
            ContentType::RedisAof => &REDIS_AOF,
            ContentType::RedisRdb => &REDIS_RDB,
            ContentType::Rhinoceros => &RHINOCEROS,
            ContentType::Rlib => &RLIB,
            ContentType::RobloxRbxm => &ROBLOX_RBXM,
            ContentType::Rocksdb => &ROCKSDB,
            ContentType::Rpm => &RPM,
            ContentType::Rst => &RST,
            ContentType::Rtf => &RTF,
            ContentType::Ruby => &RUBY,
            ContentType::Rust => &RUST,
            ContentType::Rzip => &RZIP,
            ContentType::Safetensors => &SAFETENSORS,
            ContentType::Sas => &SAS,
            ContentType::Scala => &SCALA,
            ContentType::Scriptwsf => &SCRIPTWSF,
            ContentType::Scss => &SCSS,
            ContentType::Segy => &SEGY,
            ContentType::Sevenzip => &SEVENZIP,
            ContentType::Sgml => &SGML,
            ContentType::Sh3d => &SH3D,
            ContentType::Shapefile => &SHAPEFILE,
            ContentType::Shell => &SHELL,
            ContentType::Sit => &SIT,
            ContentType::Sitx => &SITX,
            ContentType::Sketchup => &SKETCHUP,
            ContentType::Skops => &SKOPS,
            ContentType::Smali => &SMALI,
            ContentType::Snap => &SNAP,
            ContentType::Solidity => &SOLIDITY,
            ContentType::Spirv => &SPIRV,
            ContentType::Spss => &SPSS,
            ContentType::Sql => &SQL,
            ContentType::Sqlite => &SQLITE,
            ContentType::Squashfs => &SQUASHFS,
            ContentType::Srecord => &SRECORD,
            ContentType::Srt => &SRT,
            ContentType::Stata => &STATA,
            ContentType::Step => &STEP,
            ContentType::Stlbinary => &STLBINARY,
            ContentType::Stltext => &STLTEXT,
            ContentType::Sum => &SUM,
            ContentType::Svd => &SVD,
            ContentType::Svg => &SVG,
            ContentType::Swf => &SWF,
            ContentType::Swift => &SWIFT,
            ContentType::Tar => &TAR,
            ContentType::Tcl => &TCL,
            ContentType::Tensorflowjs => &TENSORFLOWJS,
            ContentType::Textproto => &TEXTPROTO,
            ContentType::Tflite => &TFLITE,
            ContentType::Tga => &TGA,
            ContentType::Thumbsdb => &THUMBSDB,
            ContentType::Tiff => &TIFF,
            ContentType::Tmdx => &TMDX,
            ContentType::Toml => &TOML,
            ContentType::Torchscript => &TORCHSCRIPT,
            ContentType::Torrent => &TORRENT,
            ContentType::Tsv => &TSV,
            ContentType::Ttf => &TTF,
            ContentType::Twig => &TWIG,
            ContentType::Txt => &TXT,
            ContentType::Typescript => &TYPESCRIPT,
            ContentType::Udf => &UDF,
            ContentType::UefiFv => &UEFI_FV,
            ContentType::Uf2 => &UF2,
            ContentType::Undefined => &UNDEFINED,
            ContentType::Unityfs => &UNITYFS,
            ContentType::Unixcompress => &UNIXCOMPRESS,
            ContentType::Unknown => &UNKNOWN,
            ContentType::Usd => &USD,
            ContentType::Vba => &VBA,
            ContentType::Vbe => &VBE,
            ContentType::Vcard => &VCARD,
            ContentType::Vcdiff => &VCDIFF,
            ContentType::VcfGenomics => &VCF_GENOMICS,
            ContentType::Vcs => &VCS,
            ContentType::Vcxproj => &VCXPROJ,
            ContentType::Verilog => &VERILOG,
            ContentType::Vhd => &VHD,
            ContentType::Vhdl => &VHDL,
            ContentType::Vib => &VIB,
            ContentType::Visio => &VISIO,
            ContentType::Vtk => &VTK,
            ContentType::Vtt => &VTT,
            ContentType::Vue => &VUE,
            ContentType::Wad => &WAD,
            ContentType::Wasm => &WASM,
            ContentType::Wav => &WAV,
            ContentType::Wb3 => &WB3,
            ContentType::Webm => &WEBM,
            ContentType::Webp => &WEBP,
            ContentType::Wim => &WIM,
            ContentType::Winregistry => &WINREGISTRY,
            ContentType::Wiredtiger => &WIREDTIGER,
            ContentType::Wkt => &WKT,
            ContentType::Wma => &WMA,
            ContentType::Wmf => &WMF,
            ContentType::Wmv => &WMV,
            ContentType::Woff => &WOFF,
            ContentType::Woff2 => &WOFF2,
            ContentType::Wordpro => &WORDPRO,
            ContentType::Xar => &XAR,
            ContentType::Xcf => &XCF,
            ContentType::Xcoff => &XCOFF,
            ContentType::Xls => &XLS,
            ContentType::Xlsb => &XLSB,
            ContentType::Xlsx => &XLSX,
            ContentType::Xml => &XML,
            ContentType::Xpi => &XPI,
            ContentType::Xsd => &XSD,
            ContentType::Xz => &XZ,
            ContentType::Yaml => &YAML,
            ContentType::Yara => &YARA,
            ContentType::Zbrush => &ZBRUSH,
            ContentType::Zig => &ZIG,
            ContentType::Zip => &ZIP,
            ContentType::Zlibstream => &ZLIBSTREAM,
            ContentType::Zst => &ZST,
        }
    }
}
