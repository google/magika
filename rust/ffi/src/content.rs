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

use std::ptr;

use crate::MagikaTypeInfo;

#[rustfmt::skip] pub(crate) static _123: MagikaTypeInfo = MagikaTypeInfo {
    label: c"123".as_ptr(),
    mime_type: c"application/vnd.lotus-1-2-3".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Lotus 1-2-3 worksheet".as_ptr(),
    extensions: [c"123".as_ptr(), c"wk1".as_ptr(), c"wk3".as_ptr(), c"wk4".as_ptr(), c"wks".as_ptr(), c"wrk".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static _3DS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"3ds".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Nintendo 3DS ROM".as_ptr(),
    extensions: [c"3ds".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static _3DSM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"3dsm".as_ptr(),
    mime_type: c"application/x-3ds".as_ptr(),
    group: c"image".as_ptr(),
    description: c"3D studio Max".as_ptr(),
    extensions: [c"3ds".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static _3DSX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"3dsx".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Nintendo 3DS homebrew".as_ptr(),
    extensions: [c"3dsx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static _3GP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"3gp".as_ptr(),
    mime_type: c"video/3gpp".as_ptr(),
    group: c"video".as_ptr(),
    description: c"3GPP multimedia file".as_ptr(),
    extensions: [c"3gp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static _3MF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"3mf".as_ptr(),
    mime_type: c"application/vnd.ms-package.3dmanufacturing-3dmodel+xml".as_ptr(),
    group: c"image".as_ptr(),
    description: c"3D Manufacturing Format".as_ptr(),
    extensions: [c"3mf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ACCESS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"access".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Microsoft Access database".as_ptr(),
    extensions: [c"accdb".as_ptr(), c"mdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ACE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ace".as_ptr(),
    mime_type: c"application/x-ace-compressed".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"ACE archive".as_ptr(),
    extensions: [c"ace".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"aff".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Hunspell Affix".as_ptr(),
    extensions: [c"aff".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static AI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ai".as_ptr(),
    mime_type: c"application/pdf".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Adobe Illustrator Artwork".as_ptr(),
    extensions: [c"ai".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AIDL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"aidl".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Android Interface Definition Language".as_ptr(),
    extensions: [c"aidl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ALEMBIC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"alembic".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Alembic geometry cache".as_ptr(),
    extensions: [c"abc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AMIGA_HUNK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"amiga_hunk".as_ptr(),
    mime_type: c"application/x-amiga-executable".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"AmigaOS Hunk executable".as_ptr(),
    extensions: [c"hunk".as_ptr(), c"library".as_ptr(), c"device".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AMR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"amr".as_ptr(),
    mime_type: c"audio/amr".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"Adaptive Multi-Rate audio".as_ptr(),
    extensions: [c"amr".as_ptr(), c"awb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ANDROID_BOOT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"android_boot".as_ptr(),
    mime_type: c"application/x-android-bootimg".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Android boot image".as_ptr(),
    extensions: [c"img".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ANI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ani".as_ptr(),
    mime_type: c"application/x-navi-animation".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Animated cursor".as_ptr(),
    extensions: [c"ani".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AOUT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"aout".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"a.out object / executable".as_ptr(),
    extensions: [c"out".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static APK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"apk".as_ptr(),
    mime_type: c"application/vnd.android.package-archive".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Android package".as_ptr(),
    extensions: [c"apk".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static APPLEBPLIST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"applebplist".as_ptr(),
    mime_type: c"application/x-bplist".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Apple binary property list".as_ptr(),
    extensions: [c"bplist".as_ptr(), c"plist".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static APPLEDOUBLE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"appledouble".as_ptr(),
    mime_type: c"multipart/appledouble".as_ptr(),
    group: c"application".as_ptr(),
    description: c"AppleDouble".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static APPLEPLIST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"appleplist".as_ptr(),
    mime_type: c"application/x-plist".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Apple property list".as_ptr(),
    extensions: [c"plist".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static APPLESINGLE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"applesingle".as_ptr(),
    mime_type: c"application/applefile".as_ptr(),
    group: c"application".as_ptr(),
    description: c"AppleSingle".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ar".as_ptr(),
    mime_type: c"application/x-archive".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"AR Archive".as_ptr(),
    extensions: [c"a".as_ptr(), c"ar".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ARC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"arc".as_ptr(),
    mime_type: c"application/x-arc".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"ARC archive".as_ptr(),
    extensions: [c"arc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ARCGRID: MagikaTypeInfo = MagikaTypeInfo {
    label: c"arcgrid".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"ESRI ASCII Grid".as_ptr(),
    extensions: [c"asc".as_ptr(), c"grd".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ARJ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"arj".as_ptr(),
    mime_type: c"application/arj".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"ARJ archive".as_ptr(),
    extensions: [c"arj".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ARROW: MagikaTypeInfo = MagikaTypeInfo {
    label: c"arrow".as_ptr(),
    mime_type: c"application/vnd.apache.arrow.file".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Apache Arrow".as_ptr(),
    extensions: [c"arrow".as_ptr(), c"feather".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ARSC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"arsc".as_ptr(),
    mime_type: c"application/x-android-resource-table".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Android compiled resource table".as_ptr(),
    extensions: [c"arsc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ASAR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"asar".as_ptr(),
    mime_type: c"application/x-asar".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Electron ASAR archive".as_ptr(),
    extensions: [c"asar".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ASD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"asd".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"ASD archive".as_ptr(),
    extensions: [c"asd".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ASF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"asf".as_ptr(),
    mime_type: c"video/x-ms-asf".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Microsoft Advanced Systems Format".as_ptr(),
    extensions: [c"asf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ASM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"asm".as_ptr(),
    mime_type: c"text/x-asm".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Assembly".as_ptr(),
    extensions: [c"s".as_ptr(), c"S".as_ptr(), c"asm".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ASP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"asp".as_ptr(),
    mime_type: c"text/html".as_ptr(),
    group: c"code".as_ptr(),
    description: c"ASP source".as_ptr(),
    extensions: [c"aspx".as_ptr(), c"asp".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ATARI_TOS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"atari_tos".as_ptr(),
    mime_type: c"application/x-atari-tos-executable".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Atari TOS executable".as_ptr(),
    extensions: [c"prg".as_ptr(), c"tos".as_ptr(), c"ttp".as_ptr(), c"app".as_ptr(), c"acc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AU: MagikaTypeInfo = MagikaTypeInfo {
    label: c"au".as_ptr(),
    mime_type: c"audio/basic".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"NeXT/Sun AU".as_ptr(),
    extensions: [c"au".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AUTOHOTKEY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"autohotkey".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"AutoHotKey script".as_ptr(),
    extensions: [c"ahk".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static AUTOIT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"autoit".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"AutoIt script".as_ptr(),
    extensions: [c"au3".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static AVI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"avi".as_ptr(),
    mime_type: c"video/x-msvideo".as_ptr(),
    group: c"video".as_ptr(),
    description: c"Audio Video Interleave".as_ptr(),
    extensions: [c"avi".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AVIF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"avif".as_ptr(),
    mime_type: c"image/avif".as_ptr(),
    group: c"image".as_ptr(),
    description: c"AV1 Image File Format".as_ptr(),
    extensions: [c"avif".as_ptr(), c"avifs".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AVRO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"avro".as_ptr(),
    mime_type: c"application/x-avro-binary".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Apache Avro binary".as_ptr(),
    extensions: [c"avro".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static AWK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"awk".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Awk".as_ptr(),
    extensions: [c"awk".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static AXML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"axml".as_ptr(),
    mime_type: c"application/x-android-binary-xml".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Android binary XML".as_ptr(),
    extensions: [c"xml".as_ptr(), c"axml".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BAM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bam".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"BAM alignment".as_ptr(),
    extensions: [c"bam".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BATCH: MagikaTypeInfo = MagikaTypeInfo {
    label: c"batch".as_ptr(),
    mime_type: c"text/x-msdos-batch".as_ptr(),
    group: c"code".as_ptr(),
    description: c"DOS batch file".as_ptr(),
    extensions: [c"bat".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static BAZEL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bazel".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Bazel build file".as_ptr(),
    extensions: [c"bzl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static BEAM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"beam".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Erlang BEAM".as_ptr(),
    extensions: [c"beam".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BERKELEYDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"berkeleydb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Berkeley DB".as_ptr(),
    extensions: [c"db".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BIB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bib".as_ptr(),
    mime_type: c"text/x-bibtex".as_ptr(),
    group: c"text".as_ptr(),
    description: c"BibTeX".as_ptr(),
    extensions: [c"bib".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static BLEND: MagikaTypeInfo = MagikaTypeInfo {
    label: c"blend".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Blender scene".as_ptr(),
    extensions: [c"blend".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BLURAY_INDX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bluray_indx".as_ptr(),
    mime_type: c"application/x-bluray-index".as_ptr(),
    group: c"video".as_ptr(),
    description: c"Blu-ray Disc index table".as_ptr(),
    extensions: [c"bdmv".as_ptr(), c"bdm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BMP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bmp".as_ptr(),
    mime_type: c"image/bmp".as_ptr(),
    group: c"image".as_ptr(),
    description: c"BMP image data".as_ptr(),
    extensions: [c"bmp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BPG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bpg".as_ptr(),
    mime_type: c"image/bpg".as_ptr(),
    group: c"image".as_ptr(),
    description: c"BPG".as_ptr(),
    extensions: [c"bpg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BPL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bpl".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"BCPL source".as_ptr(),
    extensions: [c"bpl".as_ptr(), c"bcpl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static BSON: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bson".as_ptr(),
    mime_type: c"application/bson".as_ptr(),
    group: c"application".as_ptr(),
    description: c"BSON".as_ptr(),
    extensions: [c"bson".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BZIP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bzip".as_ptr(),
    mime_type: c"application/x-bzip2".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"bzip2 compressed data".as_ptr(),
    extensions: [c"bz2".as_ptr(), c"tbz2".as_ptr(), c"tar.bz2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static BZIP3: MagikaTypeInfo = MagikaTypeInfo {
    label: c"bzip3".as_ptr(),
    mime_type: c"application/x-bzip3".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"bzip3 compressed data".as_ptr(),
    extensions: [c"bz3".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static C: MagikaTypeInfo = MagikaTypeInfo {
    label: c"c".as_ptr(),
    mime_type: c"text/x-c".as_ptr(),
    group: c"code".as_ptr(),
    description: c"C source".as_ptr(),
    extensions: [c"c".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CAB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cab".as_ptr(),
    mime_type: c"application/vnd.ms-cab-compressed".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Microsoft Cabinet archive data".as_ptr(),
    extensions: [c"cab".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CASTLEDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"castledb".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"CastleDB".as_ptr(),
    extensions: [c"cdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CAT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cat".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows Catalog file".as_ptr(),
    extensions: [c"cat".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CATBOOST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"catboost".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"CatBoost model".as_ptr(),
    extensions: [c"cbm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CBOR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cbor".as_ptr(),
    mime_type: c"application/cbor".as_ptr(),
    group: c"application".as_ptr(),
    description: c"CBOR".as_ptr(),
    extensions: [c"cbor".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CDF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cdf".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Common Data Format".as_ptr(),
    extensions: [c"cdf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CHM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"chm".as_ptr(),
    mime_type: c"application/chm".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MS Windows HtmlHelp Data".as_ptr(),
    extensions: [c"chm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CHROMIUM_PAK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"chromium_pak".as_ptr(),
    mime_type: c"application/x-chromium-pak".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Chromium resource pack".as_ptr(),
    extensions: [c"pak".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CINEMA4D: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cinema4d".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Cinema 4D scene".as_ptr(),
    extensions: [c"c4d".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CLOJURE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"clojure".as_ptr(),
    mime_type: c"text/x-clojure".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Clojure".as_ptr(),
    extensions: [c"clj".as_ptr(), c"cljs".as_ptr(), c"cljc".as_ptr(), c"cljr".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CMAKE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cmake".as_ptr(),
    mime_type: c"text/x-cmake".as_ptr(),
    group: c"code".as_ptr(),
    description: c"CMake build file".as_ptr(),
    extensions: [c"cmake".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static COBOL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cobol".as_ptr(),
    mime_type: c"text/x-cobol".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Cobol".as_ptr(),
    extensions: [c"cbl".as_ptr(), c"cob".as_ptr(), c"cpy".as_ptr(), c"CBL".as_ptr(), c"COB".as_ptr(), c"CPY".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static COFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"coff".as_ptr(),
    mime_type: c"application/x-coff".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Intel 80386 COFF".as_ptr(),
    extensions: [c"obj".as_ptr(), c"o".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static COFFEESCRIPT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"coffeescript".as_ptr(),
    mime_type: c"text/coffeescript".as_ptr(),
    group: c"code".as_ptr(),
    description: c"CoffeeScript".as_ptr(),
    extensions: [c"coffee".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static COLLADA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"collada".as_ptr(),
    mime_type: c"model/vnd.collada+xml".as_ptr(),
    group: c"image".as_ptr(),
    description: c"COLLADA digital asset".as_ptr(),
    extensions: [c"dae".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CPP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cpp".as_ptr(),
    mime_type: c"text/x-c".as_ptr(),
    group: c"code".as_ptr(),
    description: c"C++ source".as_ptr(),
    extensions: [c"cc".as_ptr(), c"cpp".as_ptr(), c"cxx".as_ptr(), c"c++".as_ptr(), c"cppm".as_ptr(), c"ixx".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CRAM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cram".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"CRAM alignment".as_ptr(),
    extensions: [c"cram".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CRT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"crt".as_ptr(),
    mime_type: c"application/x-x509-ca-cert".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Certificates (binary format)".as_ptr(),
    extensions: [c"der".as_ptr(), c"cer".as_ptr(), c"crt".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CRX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"crx".as_ptr(),
    mime_type: c"application/x-chrome-extension".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Google Chrome extension".as_ptr(),
    extensions: [c"crx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cs".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"C# source".as_ptr(),
    extensions: [c"cs".as_ptr(), c"csx".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CSPROJ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"csproj".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c".NET project config".as_ptr(),
    extensions: [c"csproj".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CSS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"css".as_ptr(),
    mime_type: c"text/css".as_ptr(),
    group: c"code".as_ptr(),
    description: c"CSS source".as_ptr(),
    extensions: [c"css".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CSV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"csv".as_ptr(),
    mime_type: c"text/csv".as_ptr(),
    group: c"code".as_ptr(),
    description: c"CSV document".as_ptr(),
    extensions: [c"csv".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static CUBIN: MagikaTypeInfo = MagikaTypeInfo {
    label: c"cubin".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"NVIDIA CUDA binary".as_ptr(),
    extensions: [c"cubin".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static CUSTOM_DESTINATIONS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"custom_destinations".as_ptr(),
    mime_type: c"application/x-windows-jump-list".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows Jump List custom destinations".as_ptr(),
    extensions: [c"customDestinations-ms".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DART: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dart".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Dart source".as_ptr(),
    extensions: [c"dart".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static DB2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"db2".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"IBM DB2 database / backup".as_ptr(),
    extensions: [c"db2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DBASE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dbase".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"dBASE / FoxPro table".as_ptr(),
    extensions: [c"dbf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DDS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dds".as_ptr(),
    mime_type: c"image/vnd.ms-dds".as_ptr(),
    group: c"image".as_ptr(),
    description: c"DirectDraw Surface texture".as_ptr(),
    extensions: [c"dds".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DEB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"deb".as_ptr(),
    mime_type: c"application/vnd.debian.binary-package".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Debian binary package".as_ptr(),
    extensions: [c"deb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DEGAS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"degas".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Atari ST DEGAS image".as_ptr(),
    extensions: [c"pi1".as_ptr(), c"pi2".as_ptr(), c"pi3".as_ptr(), c"pc1".as_ptr(), c"pc2".as_ptr(), c"pc3".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DEX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dex".as_ptr(),
    mime_type: c"application/x-android-dex".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Dalvik dex file".as_ptr(),
    extensions: [c"dex".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DFM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dfm".as_ptr(),
    mime_type: c"application/x-delphi-form".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Delphi binary form resource".as_ptr(),
    extensions: [c"dfm".as_ptr(), c"fmx".as_ptr(), c"xfm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DICOM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dicom".as_ptr(),
    mime_type: c"application/dicom".as_ptr(),
    group: c"image".as_ptr(),
    description: c"DICOM".as_ptr(),
    extensions: [c"dcm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DIFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"diff".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Diff file".as_ptr(),
    extensions: [c"diff".as_ptr(), c"patch".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static DIRECTORY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"directory".as_ptr(),
    mime_type: c"inode/directory".as_ptr(),
    group: c"inode".as_ptr(),
    description: c"A directory".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dm".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Dream Maker".as_ptr(),
    extensions: [c"dm".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static DMG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dmg".as_ptr(),
    mime_type: c"application/x-apple-diskimage".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Apple disk image".as_ptr(),
    extensions: [c"dmg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DOC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"doc".as_ptr(),
    mime_type: c"application/msword".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Word CDF document".as_ptr(),
    extensions: [c"doc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DOCKERFILE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dockerfile".as_ptr(),
    mime_type: c"text/x-dockerfile".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Dockerfile".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static DOCX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"docx".as_ptr(),
    mime_type: c"application/vnd.openxmlformats-officedocument.wordprocessingml.document".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Word 2007+ document".as_ptr(),
    extensions: [c"docx".as_ptr(), c"docm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DOSMBR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dosmbr".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Master boot record".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DOTX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dotx".as_ptr(),
    mime_type: c"application/vnd.openxmlformats-officedocument.wordprocessingml.template".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Office Word 2007 template".as_ptr(),
    extensions: [c"dotx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DSSTORE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dsstore".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Application Desktop Services Store".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DUCKDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"duckdb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"DuckDB database".as_ptr(),
    extensions: [c"duckdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DWG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dwg".as_ptr(),
    mime_type: c"image/x-dwg".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Autocad Drawing".as_ptr(),
    extensions: [c"dwg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DXBC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dxbc".as_ptr(),
    mime_type: c"application/x-dxbc".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"DirectX bytecode shader container".as_ptr(),
    extensions: [c"dxbc".as_ptr(), c"cso".as_ptr(), c"fxc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static DXF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dxf".as_ptr(),
    mime_type: c"image/vnd.dxf".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Autocad Drawing Exchange Format".as_ptr(),
    extensions: [c"dxf".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static DXIL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"dxil".as_ptr(),
    mime_type: c"application/x-dxil".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"DirectX Intermediate Language shader".as_ptr(),
    extensions: [c"dxil".as_ptr(), c"cso".as_ptr(), c"dxbc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ELF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"elf".as_ptr(),
    mime_type: c"application/x-executable-elf".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"ELF executable".as_ptr(),
    extensions: [c"elf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ELIXIR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"elixir".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Elixir script".as_ptr(),
    extensions: [c"ex".as_ptr(), c"exs".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static EMF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"emf".as_ptr(),
    mime_type: c"image/emf".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Windows Enhanced Metafile image data".as_ptr(),
    extensions: [c"emf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static EML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"eml".as_ptr(),
    mime_type: c"message/rfc822".as_ptr(),
    group: c"text".as_ptr(),
    description: c"RFC 822 mail".as_ptr(),
    extensions: [c"eml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static EMPTY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"empty".as_ptr(),
    mime_type: c"inode/x-empty".as_ptr(),
    group: c"inode".as_ptr(),
    description: c"Empty file".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static EPUB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"epub".as_ptr(),
    mime_type: c"application/epub+zip".as_ptr(),
    group: c"document".as_ptr(),
    description: c"EPUB document".as_ptr(),
    extensions: [c"epub".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ERB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"erb".as_ptr(),
    mime_type: c"text/x-ruby".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Embedded Ruby source".as_ptr(),
    extensions: [c"erb".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ERDAS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"erdas".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"ERDAS Imagine".as_ptr(),
    extensions: [c"img".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ERLANG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"erlang".as_ptr(),
    mime_type: c"text/x-erlang".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Erlang source".as_ptr(),
    extensions: [c"erl".as_ptr(), c"hrl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ESE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ese".as_ptr(),
    mime_type: c"application/x-ms-ese".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Microsoft ESE database".as_ptr(),
    extensions: [c"dat".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FASTA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"fasta".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"FASTA sequence data".as_ptr(),
    extensions: [c"fa".as_ptr(), c"fasta".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static FASTQ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"fastq".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"FASTQ sequence data".as_ptr(),
    extensions: [c"fastq".as_ptr(), c"fq".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static FBX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"fbx".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Autodesk FBX".as_ptr(),
    extensions: [c"fbx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FILEMAKER: MagikaTypeInfo = MagikaTypeInfo {
    label: c"filemaker".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"FileMaker database".as_ptr(),
    extensions: [c"fmp12".as_ptr(), c"fp7".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FIREBIRD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"firebird".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Firebird / InterBase database".as_ptr(),
    extensions: [c"fdb".as_ptr(), c"gdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FITS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"fits".as_ptr(),
    mime_type: c"application/fits".as_ptr(),
    group: c"application".as_ptr(),
    description: c"FITS astronomy data".as_ptr(),
    extensions: [c"fit".as_ptr(), c"fits".as_ptr(), c"fts".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FLAC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"flac".as_ptr(),
    mime_type: c"audio/flac".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"FLAC audio bitstream data".as_ptr(),
    extensions: [c"flac".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FLATGEOBUF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"flatgeobuf".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"FlatGeobuf".as_ptr(),
    extensions: [c"fgb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FLV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"flv".as_ptr(),
    mime_type: c"video/x-flv".as_ptr(),
    group: c"video".as_ptr(),
    description: c"Flash Video".as_ptr(),
    extensions: [c"flv".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FORTRAN: MagikaTypeInfo = MagikaTypeInfo {
    label: c"fortran".as_ptr(),
    mime_type: c"text/x-fortran".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Fortran".as_ptr(),
    extensions: [c"f90".as_ptr(), c"f95".as_ptr(), c"f03".as_ptr(), c"F90".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static FPX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"fpx".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Flashpix".as_ptr(),
    extensions: [c"fpx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static FREEDESKTOP_MIME_MAGIC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"freedesktop_mime_magic".as_ptr(),
    mime_type: c"application/x-freedesktop-mime-magic".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Freedesktop shared MIME magic rules".as_ptr(),
    extensions: [c"magic".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GEMFILE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gemfile".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Gemfile file".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GEMSPEC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gemspec".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Gemspec file".as_ptr(),
    extensions: [c"gemspec".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GEOJSON: MagikaTypeInfo = MagikaTypeInfo {
    label: c"geojson".as_ptr(),
    mime_type: c"application/geo+json".as_ptr(),
    group: c"application".as_ptr(),
    description: c"GeoJSON".as_ptr(),
    extensions: [c"geojson".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GEOPACKAGE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"geopackage".as_ptr(),
    mime_type: c"application/geopackage+sqlite3".as_ptr(),
    group: c"application".as_ptr(),
    description: c"OGC GeoPackage".as_ptr(),
    extensions: [c"gpkg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GGML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ggml".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Legacy GGML model".as_ptr(),
    extensions: [c"ggml".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GGUF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gguf".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"GGUF".as_ptr(),
    extensions: [c"gguf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GIF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gif".as_ptr(),
    mime_type: c"image/gif".as_ptr(),
    group: c"image".as_ptr(),
    description: c"GIF image data".as_ptr(),
    extensions: [c"gif".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GITATTRIBUTES: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gitattributes".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Gitattributes file".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GITMODULES: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gitmodules".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Gitmodules file".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GLTF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gltf".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"glTF".as_ptr(),
    extensions: [c"glb".as_ptr(), c"gltf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gml".as_ptr(),
    mime_type: c"application/gml+xml".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Geography Markup Language".as_ptr(),
    extensions: [c"gml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"go".as_ptr(),
    mime_type: c"text/x-golang".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Golang source".as_ptr(),
    extensions: [c"go".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GPX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gpx".as_ptr(),
    mime_type: c"application/gpx+xml".as_ptr(),
    group: c"application".as_ptr(),
    description: c"GPS Exchange Format".as_ptr(),
    extensions: [c"gpx".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GRADLE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gradle".as_ptr(),
    mime_type: c"text/x-groovy".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Gradle source".as_ptr(),
    extensions: [c"gradle".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GRIB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"grib".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"GRIB meteorological data".as_ptr(),
    extensions: [c"grb".as_ptr(), c"grb2".as_ptr(), c"grib".as_ptr(), c"grib2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static GROOVY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"groovy".as_ptr(),
    mime_type: c"text/x-groovy".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Groovy source".as_ptr(),
    extensions: [c"groovy".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static GZIP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"gzip".as_ptr(),
    mime_type: c"application/gzip".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"gzip compressed data".as_ptr(),
    extensions: [c"gz".as_ptr(), c"gzip".as_ptr(), c"tgz".as_ptr(), c"tar.gz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static H2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"h2".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"H2 database".as_ptr(),
    extensions: [c"h2.db".as_ptr(), c"mv.db".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static H5: MagikaTypeInfo = MagikaTypeInfo {
    label: c"h5".as_ptr(),
    mime_type: c"application/x-hdf5".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Hierarchical Data Format v5".as_ptr(),
    extensions: [c"h5".as_ptr(), c"hdf5".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static HANDLEBARS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"handlebars".as_ptr(),
    mime_type: c"text/x-handlebars-template".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Handlebars source".as_ptr(),
    extensions: [c"hbs".as_ptr(), c"handlebars".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static HASKELL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"haskell".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Haskell source".as_ptr(),
    extensions: [c"hs".as_ptr(), c"lhs".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static HCL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hcl".as_ptr(),
    mime_type: c"text/x-hcl".as_ptr(),
    group: c"code".as_ptr(),
    description: c"HashiCorp configuration language".as_ptr(),
    extensions: [c"hcl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static HDF4: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hdf4".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"HDF4".as_ptr(),
    extensions: [c"h4".as_ptr(), c"hdf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static HEIF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"heif".as_ptr(),
    mime_type: c"image/heic".as_ptr(),
    group: c"image".as_ptr(),
    description: c"High Efficiency Image File".as_ptr(),
    extensions: [c"heif".as_ptr(), c"heifs".as_ptr(), c"heic".as_ptr(), c"heics".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static HFS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hfs".as_ptr(),
    mime_type: c"application/x-hfs".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Apple HFS filesystem image".as_ptr(),
    extensions: [c"hfs".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static HLP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hlp".as_ptr(),
    mime_type: c"application/winhlp".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MS Windows help".as_ptr(),
    extensions: [c"hlp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static HTA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hta".as_ptr(),
    mime_type: c"application/hta".as_ptr(),
    group: c"code".as_ptr(),
    description: c"HTML Application".as_ptr(),
    extensions: [c"hta".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static HTACCESS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"htaccess".as_ptr(),
    mime_type: c"text/x-apache-conf".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Apache access configuration".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static HTML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"html".as_ptr(),
    mime_type: c"text/html".as_ptr(),
    group: c"code".as_ptr(),
    description: c"HTML document".as_ptr(),
    extensions: [c"html".as_ptr(), c"htm".as_ptr(), c"xhtml".as_ptr(), c"xht".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static HVE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hve".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows Registry hive".as_ptr(),
    extensions: [c"hve".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static HWP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"hwp".as_ptr(),
    mime_type: c"application/x-hwp".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Hangul Word Processor".as_ptr(),
    extensions: [c"hwp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ICC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"icc".as_ptr(),
    mime_type: c"application/vnd.iccprofile".as_ptr(),
    group: c"application".as_ptr(),
    description: c"ICC profile".as_ptr(),
    extensions: [c"icc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ICNS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"icns".as_ptr(),
    mime_type: c"image/x-icns".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Mac OS X icon".as_ptr(),
    extensions: [c"icns".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ICO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ico".as_ptr(),
    mime_type: c"image/vnd.microsoft.icon".as_ptr(),
    group: c"image".as_ptr(),
    description: c"MS Windows icon resource".as_ptr(),
    extensions: [c"ico".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ICS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ics".as_ptr(),
    mime_type: c"text/calendar".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Internet Calendaring and Scheduling".as_ptr(),
    extensions: [c"ics".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static IGES: MagikaTypeInfo = MagikaTypeInfo {
    label: c"iges".as_ptr(),
    mime_type: c"model/iges".as_ptr(),
    group: c"image".as_ptr(),
    description: c"IGES CAD exchange".as_ptr(),
    extensions: [c"iges".as_ptr(), c"igs".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static IGNOREFILE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ignorefile".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Ignorefile".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ILBM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ilbm".as_ptr(),
    mime_type: c"image/x-ilbm".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Amiga IFF ILBM image".as_ptr(),
    extensions: [c"iff".as_ptr(), c"ilbm".as_ptr(), c"lbm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static IMG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"img".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"FAT disk image".as_ptr(),
    extensions: [c"img".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static INI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ini".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"text".as_ptr(),
    description: c"INI configuration file".as_ptr(),
    extensions: [c"ini".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static INTELHEX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"intelhex".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Intel HEX".as_ptr(),
    extensions: [c"hex".as_ptr(), c"ihex".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static INTERNETSHORTCUT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"internetshortcut".as_ptr(),
    mime_type: c"application/x-mswinurl".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MS Windows Internet shortcut".as_ptr(),
    extensions: [c"url".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static IOSAPP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"iosapp".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"iOS app package".as_ptr(),
    extensions: [c"ipa".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static IPS_PATCH: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ips_patch".as_ptr(),
    mime_type: c"application/x-ips-patch".as_ptr(),
    group: c"application".as_ptr(),
    description: c"International Patching System binary patch".as_ptr(),
    extensions: [c"ips".as_ptr(), c"ebp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static IPYNB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ipynb".as_ptr(),
    mime_type: c"application/json".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Jupyter notebook".as_ptr(),
    extensions: [c"ipynb".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ISO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"iso".as_ptr(),
    mime_type: c"application/x-iso9660-image".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"ISO 9660 CD-ROM filesystem data".as_ptr(),
    extensions: [c"iso".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JAR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jar".as_ptr(),
    mime_type: c"application/java-archive".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Java archive data (JAR)".as_ptr(),
    extensions: [c"jar".as_ptr(), c"klib".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JAVA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"java".as_ptr(),
    mime_type: c"text/x-java".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Java source".as_ptr(),
    extensions: [c"java".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JAVA_PACK200: MagikaTypeInfo = MagikaTypeInfo {
    label: c"java_pack200".as_ptr(),
    mime_type: c"application/x-java-pack200".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Java Pack200 compressed JAR archive".as_ptr(),
    extensions: [c"pack".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JAVABYTECODE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"javabytecode".as_ptr(),
    mime_type: c"application/x-java-applet".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Java compiled bytecode".as_ptr(),
    extensions: [c"class".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JAVASCRIPT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"javascript".as_ptr(),
    mime_type: c"application/javascript".as_ptr(),
    group: c"code".as_ptr(),
    description: c"JavaScript source".as_ptr(),
    extensions: [c"js".as_ptr(), c"mjs".as_ptr(), c"cjs".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JINJA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jinja".as_ptr(),
    mime_type: c"text/x-jinja2-template".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Jinja template".as_ptr(),
    extensions: [c"jinja".as_ptr(), c"jinja2".as_ptr(), c"j2".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JNG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jng".as_ptr(),
    mime_type: c"image/jng".as_ptr(),
    group: c"image".as_ptr(),
    description: c"JPEG network graphics".as_ptr(),
    extensions: [c"jng".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JNLP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jnlp".as_ptr(),
    mime_type: c"application/x-java-jnlp-file".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Java Network Launch Protocol".as_ptr(),
    extensions: [c"jnlp".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JP2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jp2".as_ptr(),
    mime_type: c"image/jpeg2000".as_ptr(),
    group: c"image".as_ptr(),
    description: c"JPEG 2000 image".as_ptr(),
    extensions: [c"jp2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JPEG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jpeg".as_ptr(),
    mime_type: c"image/jpeg".as_ptr(),
    group: c"image".as_ptr(),
    description: c"JPEG image data".as_ptr(),
    extensions: [c"jpg".as_ptr(), c"jpeg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static JSON: MagikaTypeInfo = MagikaTypeInfo {
    label: c"json".as_ptr(),
    mime_type: c"application/json".as_ptr(),
    group: c"code".as_ptr(),
    description: c"JSON document".as_ptr(),
    extensions: [c"json".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JSONL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jsonl".as_ptr(),
    mime_type: c"application/json".as_ptr(),
    group: c"code".as_ptr(),
    description: c"JSONL document".as_ptr(),
    extensions: [c"jsonl".as_ptr(), c"jsonld".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JULIA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"julia".as_ptr(),
    mime_type: c"text/x-julia".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Julia source".as_ptr(),
    extensions: [c"jl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static JXL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"jxl".as_ptr(),
    mime_type: c"image/jxl".as_ptr(),
    group: c"image".as_ptr(),
    description: c"JPEG XL".as_ptr(),
    extensions: [c"jxl".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static KERAS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"keras".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Keras model archive".as_ptr(),
    extensions: [c"keras".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static KML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"kml".as_ptr(),
    mime_type: c"application/vnd.google-earth.kml+xml".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Keyhole Markup Language".as_ptr(),
    extensions: [c"kml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static KMZ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"kmz".as_ptr(),
    mime_type: c"application/vnd.google-earth.kmz".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Keyhole Markup Language archive".as_ptr(),
    extensions: [c"kmz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static KOALA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"koala".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Commodore 64 Koala Painter image".as_ptr(),
    extensions: [c"koa".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static KOTLIN: MagikaTypeInfo = MagikaTypeInfo {
    label: c"kotlin".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Kotlin source".as_ptr(),
    extensions: [c"kt".as_ptr(), c"kts".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static LAS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"las".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"LAS point cloud".as_ptr(),
    extensions: [c"las".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LATEX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"latex".as_ptr(),
    mime_type: c"text/x-tex".as_ptr(),
    group: c"text".as_ptr(),
    description: c"LaTeX document".as_ptr(),
    extensions: [c"tex".as_ptr(), c"sty".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static LEVELDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"leveldb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"LevelDB".as_ptr(),
    extensions: [c"ldb".as_ptr(), c"log".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LHA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lha".as_ptr(),
    mime_type: c"application/x-lha".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"LHarc archive".as_ptr(),
    extensions: [c"lha".as_ptr(), c"lzh".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LIGHTWAVE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lightwave".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"LightWave object / scene".as_ptr(),
    extensions: [c"lwo".as_ptr(), c"lws".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LISP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lisp".as_ptr(),
    mime_type: c"text/x-lisp".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Lisp source".as_ptr(),
    extensions: [c"lisp".as_ptr(), c"lsp".as_ptr(), c"l".as_ptr(), c"cl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static LLVM_BITCODE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"llvm_bitcode".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"LLVM bitcode".as_ptr(),
    extensions: [c"bc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LLVM_IR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"llvm_ir".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"LLVM textual IR".as_ptr(),
    extensions: [c"ll".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static LMDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lmdb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"LMDB".as_ptr(),
    extensions: [c"mdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LNK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lnk".as_ptr(),
    mime_type: c"application/x-ms-shortcut".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MS Windows shortcut".as_ptr(),
    extensions: [c"lnk".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LRZ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lrz".as_ptr(),
    mime_type: c"application/x-lrzip".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"LRZip".as_ptr(),
    extensions: [c"lrz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LUA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lua".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Lua".as_ptr(),
    extensions: [c"lua".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static LUABYTECODE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"luabytecode".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Lua bytecode".as_ptr(),
    extensions: [c"luac".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LZ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lz".as_ptr(),
    mime_type: c"application/x-lzip".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"LZip".as_ptr(),
    extensions: [c"lz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LZ4: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lz4".as_ptr(),
    mime_type: c"application/x-lz4".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"LZ4".as_ptr(),
    extensions: [c"lz4".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static LZX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"lzx".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"LZX archive".as_ptr(),
    extensions: [c"lzx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static M3U: MagikaTypeInfo = MagikaTypeInfo {
    label: c"m3u".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"M3U playlist".as_ptr(),
    extensions: [c"m3u8".as_ptr(), c"m3u".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static M4: MagikaTypeInfo = MagikaTypeInfo {
    label: c"m4".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"GNU Macro".as_ptr(),
    extensions: [c"m4".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MACHO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"macho".as_ptr(),
    mime_type: c"application/x-mach-o".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Mach-O executable".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MAFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"maff".as_ptr(),
    mime_type: c"application/x-maff".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Mozilla Archive Format".as_ptr(),
    extensions: [c"maff".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MAKEFILE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"makefile".as_ptr(),
    mime_type: c"text/x-makefile".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Makefile source".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MAPINFO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mapinfo".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MapInfo dataset".as_ptr(),
    extensions: [c"map".as_ptr(), c"mid".as_ptr(), c"mif".as_ptr(), c"tab".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MARKDOWN: MagikaTypeInfo = MagikaTypeInfo {
    label: c"markdown".as_ptr(),
    mime_type: c"text/markdown".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Markdown document".as_ptr(),
    extensions: [c"md".as_ptr(), c"markdown".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MAT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mat".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MATLAB MAT data".as_ptr(),
    extensions: [c"mat".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MATLAB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"matlab".as_ptr(),
    mime_type: c"text/x-matlab".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Matlab Source".as_ptr(),
    extensions: [c"m".as_ptr(), c"matlab".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MAX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"max".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"3ds Max scene".as_ptr(),
    extensions: [c"max".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MAYA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"maya".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Maya scene".as_ptr(),
    extensions: [c"ma".as_ptr(), c"mb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MBTILES: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mbtiles".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MBTiles tile set".as_ptr(),
    extensions: [c"mbtiles".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MHT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mht".as_ptr(),
    mime_type: c"application/x-mimearchive".as_ptr(),
    group: c"code".as_ptr(),
    description: c"MHTML document".as_ptr(),
    extensions: [c"mht".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MIDI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"midi".as_ptr(),
    mime_type: c"audio/midi".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"Midi".as_ptr(),
    extensions: [c"mid".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MINIDUMP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"minidump".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows minidump".as_ptr(),
    extensions: [c"dmp".as_ptr(), c"mdmp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MKV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mkv".as_ptr(),
    mime_type: c"video/x-matroska".as_ptr(),
    group: c"video".as_ptr(),
    description: c"Matroska".as_ptr(),
    extensions: [c"mkv".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MP2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mp2".as_ptr(),
    mime_type: c"audio/mpeg".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"MP2 stream".as_ptr(),
    extensions: [c"mp2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MP3: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mp3".as_ptr(),
    mime_type: c"audio/mpeg".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"MP3 media file".as_ptr(),
    extensions: [c"mp3".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MP4: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mp4".as_ptr(),
    mime_type: c"video/mp4".as_ptr(),
    group: c"video".as_ptr(),
    description: c"MP4 media file".as_ptr(),
    extensions: [c"mp4".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MPEG_PS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mpeg_ps".as_ptr(),
    mime_type: c"video/mpeg".as_ptr(),
    group: c"video".as_ptr(),
    description: c"MPEG Program Stream".as_ptr(),
    extensions: [c"mpg".as_ptr(), c"mpeg".as_ptr(), c"vob".as_ptr(), c"ps".as_ptr(), c"m2p".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MPEGTS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mpegts".as_ptr(),
    mime_type: c"video/MP2T".as_ptr(),
    group: c"video".as_ptr(),
    description: c"MPEG Transport stream".as_ptr(),
    extensions: [c"ts".as_ptr(), c"tsv".as_ptr(), c"tsa".as_ptr(), c"m2t".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MSCOMPRESS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mscompress".as_ptr(),
    mime_type: c"application/x-ms-compress-szdd".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"MS Compress archive data".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MSGPACK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"msgpack".as_ptr(),
    mime_type: c"application/vnd.msgpack".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MessagePack".as_ptr(),
    extensions: [c"mpk".as_ptr(), c"msgpack".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MSI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"msi".as_ptr(),
    mime_type: c"application/x-msi".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Microsoft Installer file".as_ptr(),
    extensions: [c"msi".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MSIX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"msix".as_ptr(),
    mime_type: c"application/msix".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows app package".as_ptr(),
    extensions: [c"msix".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mst".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Microsoft Installer transform".as_ptr(),
    extensions: [c"mst".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static MTL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mtl".as_ptr(),
    mime_type: c"model/mtl".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Wavefront material library".as_ptr(),
    extensions: [c"mtl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MUM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mum".as_ptr(),
    mime_type: c"text/xml".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows Update Package file".as_ptr(),
    extensions: [c"mum".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static MYSQL_STORAGE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"mysql_storage".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MySQL / MariaDB storage".as_ptr(),
    extensions: [c"ibd".as_ptr(), c"myd".as_ptr(), c"myi".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NETCDF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"netcdf".as_ptr(),
    mime_type: c"application/x-netcdf".as_ptr(),
    group: c"application".as_ptr(),
    description: c"NetCDF".as_ptr(),
    extensions: [c"cdf".as_ptr(), c"nc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NETWARE_NLM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"netware_nlm".as_ptr(),
    mime_type: c"application/x-netware-nlm".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Novell NetWare Loadable Module".as_ptr(),
    extensions: [c"nlm".as_ptr(), c"dsk".as_ptr(), c"lan".as_ptr(), c"nam".as_ptr(), c"ham".as_ptr(), c"cdm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NIFTI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"nifti".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"NIfTI neuroimaging data".as_ptr(),
    extensions: [c"nii".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NPY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"npy".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Numpy Array".as_ptr(),
    extensions: [c"npy".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NPZ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"npz".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Numpy Arrays Archive".as_ptr(),
    extensions: [c"npz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NRRD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"nrrd".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Nearly Raw Raster Data".as_ptr(),
    extensions: [c"nhdr".as_ptr(), c"nrrd".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static NUPKG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"nupkg".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"NuGet Package".as_ptr(),
    extensions: [c"nupkg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OBJ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"obj".as_ptr(),
    mime_type: c"model/obj".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Wavefront OBJ".as_ptr(),
    extensions: [c"obj".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static OBJECTIVEC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"objectivec".as_ptr(),
    mime_type: c"text/x-objcsrc".as_ptr(),
    group: c"code".as_ptr(),
    description: c"ObjectiveC source".as_ptr(),
    extensions: [c"m".as_ptr(), c"mm".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static OCAML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ocaml".as_ptr(),
    mime_type: c"text/ocaml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"OCaml".as_ptr(),
    extensions: [c"ml".as_ptr(), c"mli".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ODEX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"odex".as_ptr(),
    mime_type: c"application/x-android-dey".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Optimized Dalvik dex file".as_ptr(),
    extensions: [c"odex".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ODP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"odp".as_ptr(),
    mime_type: c"application/vnd.oasis.opendocument.presentation".as_ptr(),
    group: c"document".as_ptr(),
    description: c"OpenDocument Presentation".as_ptr(),
    extensions: [c"odp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ODS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ods".as_ptr(),
    mime_type: c"application/vnd.oasis.opendocument.spreadsheet".as_ptr(),
    group: c"document".as_ptr(),
    description: c"OpenDocument Spreadsheet".as_ptr(),
    extensions: [c"ods".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ODT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"odt".as_ptr(),
    mime_type: c"application/vnd.oasis.opendocument.text".as_ptr(),
    group: c"document".as_ptr(),
    description: c"OpenDocument Text".as_ptr(),
    extensions: [c"odt".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OGG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ogg".as_ptr(),
    mime_type: c"audio/ogg".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"Ogg data".as_ptr(),
    extensions: [c"ogg".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OMF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"omf".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"OMF object".as_ptr(),
    extensions: [c"obj".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ONE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"one".as_ptr(),
    mime_type: c"application/msonenote".as_ptr(),
    group: c"document".as_ptr(),
    description: c"OneNote".as_ptr(),
    extensions: [c"one".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ONNX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"onnx".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Open Neural Network Exchange".as_ptr(),
    extensions: [c"onnx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OPENVINO_IR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"openvino_ir".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"OpenVINO IR".as_ptr(),
    extensions: [c"xml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ORACLE_DB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"oracle_db".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Oracle database / export".as_ptr(),
    extensions: [c"dbf".as_ptr(), c"dmp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ORC: MagikaTypeInfo = MagikaTypeInfo {
    label: c"orc".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Apache ORC".as_ptr(),
    extensions: [c"orc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OSM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"osm".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"OpenStreetMap data".as_ptr(),
    extensions: [c"osm".as_ptr(), c"pbf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OTF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"otf".as_ptr(),
    mime_type: c"font/otf".as_ptr(),
    group: c"font".as_ptr(),
    description: c"OpenType font".as_ptr(),
    extensions: [c"otf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static OUTLOOK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"outlook".as_ptr(),
    mime_type: c"application/vnd.ms-outlook".as_ptr(),
    group: c"application".as_ptr(),
    description: c"MS Outlook Message".as_ptr(),
    extensions: [c"msg".as_ptr(), c"pst".as_ptr(), c"ost".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PALMOS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"palmos".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Palm OS application".as_ptr(),
    extensions: [c"prc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PARADOX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"paradox".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Paradox database".as_ptr(),
    extensions: [c"db".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PARQUET: MagikaTypeInfo = MagikaTypeInfo {
    label: c"parquet".as_ptr(),
    mime_type: c"application/vnd.apache.parquet".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Apache Parquet".as_ptr(),
    extensions: [c"pqt".as_ptr(), c"parquet".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PASCAL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pascal".as_ptr(),
    mime_type: c"text/x-pascal".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Pascal source".as_ptr(),
    extensions: [c"pas".as_ptr(), c"pp".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PBM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pbm".as_ptr(),
    mime_type: c"image/x-portable-anymap".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Netpbm image".as_ptr(),
    extensions: [c"pbm".as_ptr(), c"pgm".as_ptr(), c"ppm".as_ptr(), c"pnm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PBZX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pbzx".as_ptr(),
    mime_type: c"application/x-pbzx".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Apple PBZX payload archive".as_ptr(),
    extensions: [c"pbzx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PCAP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pcap".as_ptr(),
    mime_type: c"application/vnd.tcpdump.pcap".as_ptr(),
    group: c"application".as_ptr(),
    description: c"pcap capture file".as_ptr(),
    extensions: [c"pcap".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PCAPNG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pcapng".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Packet capture PCAPNG".as_ptr(),
    extensions: [c"pcapng".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PCD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pcd".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Point Cloud Data".as_ptr(),
    extensions: [c"pcd".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pdb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows Program Database".as_ptr(),
    extensions: [c"pdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PDF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pdf".as_ptr(),
    mime_type: c"application/pdf".as_ptr(),
    group: c"document".as_ptr(),
    description: c"PDF document".as_ptr(),
    extensions: [c"pdf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PEBIN: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pebin".as_ptr(),
    mime_type: c"application/x-dosexec".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"PE Windows executable".as_ptr(),
    extensions: [c"exe".as_ptr(), c"dll".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PEM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pem".as_ptr(),
    mime_type: c"application/x-pem-file".as_ptr(),
    group: c"application".as_ptr(),
    description: c"PEM certificate".as_ptr(),
    extensions: [c"pem".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PERL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"perl".as_ptr(),
    mime_type: c"text/x-perl".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Perl source".as_ptr(),
    extensions: [c"pl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PFF2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pff2".as_ptr(),
    mime_type: c"font/x-grub-pff2".as_ptr(),
    group: c"font".as_ptr(),
    description: c"GNU GRUB 2 PFF2 bitmap font".as_ptr(),
    extensions: [c"pf2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PGP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pgp".as_ptr(),
    mime_type: c"application/pgp-keys".as_ptr(),
    group: c"application".as_ptr(),
    description: c"OpenPGP data".as_ptr(),
    extensions: [c"gpg".as_ptr(), c"pgp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PHP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"php".as_ptr(),
    mime_type: c"text/x-php".as_ptr(),
    group: c"code".as_ptr(),
    description: c"PHP source".as_ptr(),
    extensions: [c"php".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PICKLE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pickle".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Python pickle".as_ptr(),
    extensions: [c"pickle".as_ptr(), c"pkl".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PLY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ply".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Polygon File Format".as_ptr(),
    extensions: [c"ply".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PMTILES: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pmtiles".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"PMTiles".as_ptr(),
    extensions: [c"pmtiles".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PNG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"png".as_ptr(),
    mime_type: c"image/png".as_ptr(),
    group: c"image".as_ptr(),
    description: c"PNG image".as_ptr(),
    extensions: [c"png".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"po".as_ptr(),
    mime_type: c"text/gettext-translation".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Portable Object (PO) for i18n".as_ptr(),
    extensions: [c"po".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static POSTGRES_DUMP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"postgres_dump".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"PostgreSQL dump".as_ptr(),
    extensions: [c"backup".as_ptr(), c"dump".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static POSTSCRIPT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"postscript".as_ptr(),
    mime_type: c"application/postscript".as_ptr(),
    group: c"document".as_ptr(),
    description: c"PostScript document".as_ptr(),
    extensions: [c"ps".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static POWERSHELL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"powershell".as_ptr(),
    mime_type: c"application/x-powershell".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Powershell source".as_ptr(),
    extensions: [c"ps1".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PPT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ppt".as_ptr(),
    mime_type: c"application/vnd.ms-powerpoint".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft PowerPoint CDF document".as_ptr(),
    extensions: [c"ppt".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PPTX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pptx".as_ptr(),
    mime_type: c"application/vnd.openxmlformats-officedocument.presentationml.presentation".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft PowerPoint 2007+ document".as_ptr(),
    extensions: [c"pptx".as_ptr(), c"pptm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PREFETCH: MagikaTypeInfo = MagikaTypeInfo {
    label: c"prefetch".as_ptr(),
    mime_type: c"application/x-windows-prefetch".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows SuperFetch prefetch trace".as_ptr(),
    extensions: [c"pf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PRINTFOX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"printfox".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Commodore 64 Printfox bitmap".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PROLOG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"prolog".as_ptr(),
    mime_type: c"text/x-prolog".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Prolog source".as_ptr(),
    extensions: [c"pl".as_ptr(), c"pro".as_ptr(), c"P".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PROTEINDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"proteindb".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Protein DB".as_ptr(),
    extensions: [c"pdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PROTO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"proto".as_ptr(),
    mime_type: c"text/x-proto".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Protocol buffer definition".as_ptr(),
    extensions: [c"proto".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PROTOBUF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"protobuf".as_ptr(),
    mime_type: c"application/protobuf".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Protocol buffers".as_ptr(),
    extensions: [c"protobuf".as_ptr(), c"pb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PSD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"psd".as_ptr(),
    mime_type: c"image/vnd.adobe.photoshop".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Adobe Photoshop".as_ptr(),
    extensions: [c"psd".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PUB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pub".as_ptr(),
    mime_type: c"application/x-mspublisher".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Publisher document".as_ptr(),
    extensions: [c"pub".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PYTHON: MagikaTypeInfo = MagikaTypeInfo {
    label: c"python".as_ptr(),
    mime_type: c"text/x-python".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Python source".as_ptr(),
    extensions: [c"py".as_ptr(), c"pyi".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static PYTHONBYTECODE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pythonbytecode".as_ptr(),
    mime_type: c"application/x-bytecode.python".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Python compiled bytecode".as_ptr(),
    extensions: [c"pyc".as_ptr(), c"pyo".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PYTHONPAR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pythonpar".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Self-executing Python archive".as_ptr(),
    extensions: [c"par".as_ptr(), c"pyz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PYTORCH: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pytorch".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Pytorch storage file".as_ptr(),
    extensions: [c"pt".as_ptr(), c"pth".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static PYTORCH_EXPORT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"pytorch_export".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"PyTorch exported program".as_ptr(),
    extensions: [c"pt2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static QGIS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"qgis".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"QGIS project archive".as_ptr(),
    extensions: [c"qgz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static QOI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"qoi".as_ptr(),
    mime_type: c"image/x-qoi".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Quite Ok Image".as_ptr(),
    extensions: [c"qoi".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static QT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"qt".as_ptr(),
    mime_type: c"video/quicktime".as_ptr(),
    group: c"video".as_ptr(),
    description: c"QuickTime".as_ptr(),
    extensions: [c"mov".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static R: MagikaTypeInfo = MagikaTypeInfo {
    label: c"r".as_ptr(),
    mime_type: c"text/x-R".as_ptr(),
    group: c"code".as_ptr(),
    description: c"R (language)".as_ptr(),
    extensions: [c"R".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RANDOMBYTES: MagikaTypeInfo = MagikaTypeInfo {
    label: c"randombytes".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"unknown".as_ptr(),
    description: c"Random bytes".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RANDOMTXT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"randomtxt".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Random text".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RAR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rar".as_ptr(),
    mime_type: c"application/vnd.rar".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"RAR archive data".as_ptr(),
    extensions: [c"rar".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RDATA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rdata".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"R serialized data".as_ptr(),
    extensions: [c"rda".as_ptr(), c"rdata".as_ptr(), c"rds".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RDF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rdf".as_ptr(),
    mime_type: c"application/rdf+xml".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Resource Description Framework document (RDF)".as_ptr(),
    extensions: [c"rdf".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RDP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rdp".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Remote Desktop configuration".as_ptr(),
    extensions: [c"rdp".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static REALM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"realm".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Realm database".as_ptr(),
    extensions: [c"realm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static REDIS_AOF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"redis_aof".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Redis append-only log".as_ptr(),
    extensions: [c"aof".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static REDIS_RDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"redis_rdb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Redis snapshot".as_ptr(),
    extensions: [c"rdb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RHINOCEROS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rhinoceros".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Rhino 3DM".as_ptr(),
    extensions: [c"3dm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RLIB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rlib".as_ptr(),
    mime_type: c"application/x-archive".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Rust library".as_ptr(),
    extensions: [c"rlib".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ROBLOX_RBXM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"roblox_rbxm".as_ptr(),
    mime_type: c"application/x-roblox-model".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Roblox binary model".as_ptr(),
    extensions: [c"rbxm".as_ptr(), c"rbxl".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ROCKSDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rocksdb".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"RocksDB".as_ptr(),
    extensions: [c"sst".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RPM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rpm".as_ptr(),
    mime_type: c"application/x-rpm".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"RedHat Package Manager archive (RPM)".as_ptr(),
    extensions: [c"rpm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static RST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rst".as_ptr(),
    mime_type: c"text/x-rst".as_ptr(),
    group: c"text".as_ptr(),
    description: c"ReStructuredText document".as_ptr(),
    extensions: [c"rst".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RTF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rtf".as_ptr(),
    mime_type: c"text/rtf".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Rich Text Format document".as_ptr(),
    extensions: [c"rtf".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RUBY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ruby".as_ptr(),
    mime_type: c"application/x-ruby".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Ruby source".as_ptr(),
    extensions: [c"rb".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RUST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rust".as_ptr(),
    mime_type: c"application/x-rust".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Rust source".as_ptr(),
    extensions: [c"rs".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static RZIP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"rzip".as_ptr(),
    mime_type: c"application/x-rzip".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Rzip".as_ptr(),
    extensions: [c"rz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SAFETENSORS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"safetensors".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Safetensors".as_ptr(),
    extensions: [c"safetensors".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SAS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sas".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"SAS dataset / transport".as_ptr(),
    extensions: [c"sas7bdat".as_ptr(), c"xpt".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SCALA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"scala".as_ptr(),
    mime_type: c"application/x-scala".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Scala source".as_ptr(),
    extensions: [c"scala".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SCRIPTWSF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"scriptwsf".as_ptr(),
    mime_type: c"text/xml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Windows Script File".as_ptr(),
    extensions: [c"wsf".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SCSS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"scss".as_ptr(),
    mime_type: c"text/x-scss".as_ptr(),
    group: c"code".as_ptr(),
    description: c"SCSS source".as_ptr(),
    extensions: [c"scss".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SEGY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"segy".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"SEG-Y seismic data".as_ptr(),
    extensions: [c"segy".as_ptr(), c"sgy".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SEVENZIP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sevenzip".as_ptr(),
    mime_type: c"application/x-7z-compressed".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"7-zip archive data".as_ptr(),
    extensions: [c"7z".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SGML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sgml".as_ptr(),
    mime_type: c"application/sgml".as_ptr(),
    group: c"text".as_ptr(),
    description: c"SGML document".as_ptr(),
    extensions: [c"sgml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SH3D: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sh3d".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Sweet Home 3D design".as_ptr(),
    extensions: [c"sh3d".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SHAPEFILE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"shapefile".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"ESRI Shapefile".as_ptr(),
    extensions: [c"dbf".as_ptr(), c"prj".as_ptr(), c"shp".as_ptr(), c"shx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SHELL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"shell".as_ptr(),
    mime_type: c"text/x-shellscript".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Shell script".as_ptr(),
    extensions: [c"sh".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SIT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sit".as_ptr(),
    mime_type: c"application/x-stuffit".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"StuffIt archive".as_ptr(),
    extensions: [c"sit".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SITX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sitx".as_ptr(),
    mime_type: c"application/x-stuffitx".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"StuffIt X archive".as_ptr(),
    extensions: [c"sitx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SKETCHUP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sketchup".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"SketchUp model".as_ptr(),
    extensions: [c"skp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SKOPS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"skops".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"skops model".as_ptr(),
    extensions: [c"skops".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SMALI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"smali".as_ptr(),
    mime_type: c"application/x-smali".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Smali source".as_ptr(),
    extensions: [c"smali".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SNAP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"snap".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Snap archive".as_ptr(),
    extensions: [c"snap".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SOLIDITY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"solidity".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Solidity source".as_ptr(),
    extensions: [c"sol".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SPIRV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"spirv".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"SPIR-V".as_ptr(),
    extensions: [c"spv".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SPSS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"spss".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"SPSS dataset".as_ptr(),
    extensions: [c"por".as_ptr(), c"sav".as_ptr(), c"zsav".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SQL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sql".as_ptr(),
    mime_type: c"application/x-sql".as_ptr(),
    group: c"code".as_ptr(),
    description: c"SQL source".as_ptr(),
    extensions: [c"sql".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SQLITE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sqlite".as_ptr(),
    mime_type: c"application/vnd.sqlite3".as_ptr(),
    group: c"application".as_ptr(),
    description: c"SQLite database".as_ptr(),
    extensions: [c"sqlite".as_ptr(), c"sqlite3".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SQUASHFS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"squashfs".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Squash filesystem".as_ptr(),
    extensions: [c"sqfs".as_ptr(), c"squashfs".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SRECORD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"srecord".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Motorola S-record firmware".as_ptr(),
    extensions: [c"s19".as_ptr(), c"srec".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SRT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"srt".as_ptr(),
    mime_type: c"text/srt".as_ptr(),
    group: c"application".as_ptr(),
    description: c"SubRip Text Format".as_ptr(),
    extensions: [c"srt".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static STATA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"stata".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Stata dataset".as_ptr(),
    extensions: [c"dta".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static STEP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"step".as_ptr(),
    mime_type: c"model/step".as_ptr(),
    group: c"image".as_ptr(),
    description: c"ISO 10303 STEP CAD model".as_ptr(),
    extensions: [c"step".as_ptr(), c"stp".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static STLBINARY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"stlbinary".as_ptr(),
    mime_type: c"application/sla".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Stereolithography CAD (binary)".as_ptr(),
    extensions: [c"stl".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static STLTEXT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"stltext".as_ptr(),
    mime_type: c"application/sla".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Stereolithography CAD (text)".as_ptr(),
    extensions: [c"stl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SUM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"sum".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Checksum file".as_ptr(),
    extensions: [c"sum".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SVD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"svd".as_ptr(),
    mime_type: c"application/xml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"CMSIS System View Description".as_ptr(),
    extensions: [c"svd".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SVG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"svg".as_ptr(),
    mime_type: c"image/svg+xml".as_ptr(),
    group: c"image".as_ptr(),
    description: c"SVG Scalable Vector Graphics image data".as_ptr(),
    extensions: [c"svg".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SWF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"swf".as_ptr(),
    mime_type: c"application/x-shockwave-flash".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Small Web Format".as_ptr(),
    extensions: [c"swf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static SWIFT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"swift".as_ptr(),
    mime_type: c"text/x-swift".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Swift".as_ptr(),
    extensions: [c"swift".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static SYMLINK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"symlink".as_ptr(),
    mime_type: c"inode/symlink".as_ptr(),
    group: c"inode".as_ptr(),
    description: c"Symbolic link".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TAR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tar".as_ptr(),
    mime_type: c"application/x-tar".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"POSIX tar archive".as_ptr(),
    extensions: [c"tar".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TCL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tcl".as_ptr(),
    mime_type: c"application/x-tcl".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Tcl".as_ptr(),
    extensions: [c"tcl".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TENSORFLOWJS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tensorflowjs".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"TensorFlow.js model".as_ptr(),
    extensions: [c"json".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TEXTPROTO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"textproto".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Text protocol buffer".as_ptr(),
    extensions: [c"textproto".as_ptr(), c"textpb".as_ptr(), c"pbtxt".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TFLITE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tflite".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"TensorFlow Lite / LiteRT".as_ptr(),
    extensions: [c"tflite".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TGA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tga".as_ptr(),
    mime_type: c"image/x-tga".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Targa image data".as_ptr(),
    extensions: [c"tga".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static THUMBSDB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"thumbsdb".as_ptr(),
    mime_type: c"image/vnd.ms-thumb".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows thumbnail cache".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TIFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tiff".as_ptr(),
    mime_type: c"image/tiff".as_ptr(),
    group: c"image".as_ptr(),
    description: c"TIFF image data".as_ptr(),
    extensions: [c"tiff".as_ptr(), c"tif".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TMDX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tmdx".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"document".as_ptr(),
    description: c"SoftMaker TextMaker document".as_ptr(),
    extensions: [c"tmdx".as_ptr(), c"tmvx".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TOML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"toml".as_ptr(),
    mime_type: c"application/toml".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Tom's obvious, minimal language".as_ptr(),
    extensions: [c"toml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TORCHSCRIPT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"torchscript".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"TorchScript archive".as_ptr(),
    extensions: [c"pt".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TORRENT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"torrent".as_ptr(),
    mime_type: c"application/x-bittorrent".as_ptr(),
    group: c"application".as_ptr(),
    description: c"BitTorrent file".as_ptr(),
    extensions: [c"torrent".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TSV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"tsv".as_ptr(),
    mime_type: c"text/tab-separated-values".as_ptr(),
    group: c"code".as_ptr(),
    description: c"TSV document".as_ptr(),
    extensions: [c"tsv".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TTF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"ttf".as_ptr(),
    mime_type: c"font/sfnt".as_ptr(),
    group: c"font".as_ptr(),
    description: c"TrueType Font data".as_ptr(),
    extensions: [c"ttf".as_ptr(), c"ttc".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static TWIG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"twig".as_ptr(),
    mime_type: c"text/x-twig".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Twig template".as_ptr(),
    extensions: [c"twig".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TXT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"txt".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Generic text document".as_ptr(),
    extensions: [c"txt".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static TYPESCRIPT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"typescript".as_ptr(),
    mime_type: c"application/typescript".as_ptr(),
    group: c"code".as_ptr(),
    description: c"TypeScript source".as_ptr(),
    extensions: [c"ts".as_ptr(), c"mts".as_ptr(), c"cts".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static UDF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"udf".as_ptr(),
    mime_type: c"application/x-udf-image".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Universal Disc Format".as_ptr(),
    extensions: [c"udf".as_ptr(), c"iso".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UEFI_FV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"uefi_fv".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"UEFI firmware volume".as_ptr(),
    extensions: [c"fd".as_ptr(), c"fv".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UF2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"uf2".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"UF2 firmware".as_ptr(),
    extensions: [c"uf2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UNDEFINED: MagikaTypeInfo = MagikaTypeInfo {
    label: c"undefined".as_ptr(),
    mime_type: c"application/undefined".as_ptr(),
    group: c"undefined".as_ptr(),
    description: c"Undefined".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UNITYFS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"unityfs".as_ptr(),
    mime_type: c"application/x-unity-assetbundle".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Unity AssetBundle archive".as_ptr(),
    extensions: [c"bundle".as_ptr(), c"unity3d".as_ptr(), c"assets".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UNIXCOMPRESS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"unixcompress".as_ptr(),
    mime_type: c"application/x-compress".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Unix compress archive data".as_ptr(),
    extensions: [c"z".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UNKNOWN: MagikaTypeInfo = MagikaTypeInfo {
    label: c"unknown".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"unknown".as_ptr(),
    description: c"Unknown binary data".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static UNSUPPORTED: MagikaTypeInfo = MagikaTypeInfo {
    label: c"unsupported".as_ptr(),
    mime_type: c"inode/x-unsupported".as_ptr(),
    group: c"inode".as_ptr(),
    description: c"Unsupported file type".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static USD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"usd".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Universal Scene Description".as_ptr(),
    extensions: [c"usd".as_ptr(), c"usda".as_ptr(), c"usdc".as_ptr(), c"usdz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VBA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vba".as_ptr(),
    mime_type: c"text/vbscript".as_ptr(),
    group: c"code".as_ptr(),
    description: c"MS Visual Basic source (VBA)".as_ptr(),
    extensions: [c"vbs".as_ptr(), c"vba".as_ptr(), c"vb".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VBE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vbe".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Encoded VBScript".as_ptr(),
    extensions: [c"vbe".as_ptr(), c"jse".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VCARD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vcard".as_ptr(),
    mime_type: c"text/vcard".as_ptr(),
    group: c"application".as_ptr(),
    description: c"vCard".as_ptr(),
    extensions: [c"vcard".as_ptr(), c"vcf".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VCDIFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vcdiff".as_ptr(),
    mime_type: c"application/x-vcdiff".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"VCDIFF binary delta patch".as_ptr(),
    extensions: [c"vcdiff".as_ptr(), c"xdelta".as_ptr(), c"xdelta3".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VCF_GENOMICS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vcf_genomics".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Variant Call Format".as_ptr(),
    extensions: [c"vcf".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VCS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vcs".as_ptr(),
    mime_type: c"text/x-vcalendar".as_ptr(),
    group: c"application".as_ptr(),
    description: c"vCalendar".as_ptr(),
    extensions: [c"vcs".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VCXPROJ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vcxproj".as_ptr(),
    mime_type: c"application/xml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Visual Studio MSBuild project".as_ptr(),
    extensions: [c"vcxproj".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VERILOG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"verilog".as_ptr(),
    mime_type: c"text/x-verilog".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Verilog source".as_ptr(),
    extensions: [c"v".as_ptr(), c"verilog".as_ptr(), c"vlg".as_ptr(), c"vh".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VHD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vhd".as_ptr(),
    mime_type: c"application/x-vhd".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Virtual Hard Disk".as_ptr(),
    extensions: [c"vhd".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VHDL: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vhdl".as_ptr(),
    mime_type: c"text/x-vhdl".as_ptr(),
    group: c"code".as_ptr(),
    description: c"VHDL source".as_ptr(),
    extensions: [c"vhd".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VIB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vib".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"VMware Installation Bundle".as_ptr(),
    extensions: [c"vib".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VISIO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"visio".as_ptr(),
    mime_type: c"application/vnd.ms-visio.drawing.main+xml".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Visio".as_ptr(),
    extensions: [c"vsd".as_ptr(), c"vsdm".as_ptr(), c"vsdx".as_ptr(), c"vdw".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VTK: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vtk".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"VTK dataset".as_ptr(),
    extensions: [c"vtk".as_ptr(), c"vtp".as_ptr(), c"vtu".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static VTT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vtt".as_ptr(),
    mime_type: c"text/vtt".as_ptr(),
    group: c"text".as_ptr(),
    description: c"Web Video Text Tracks".as_ptr(),
    extensions: [c"vtt".as_ptr(), c"webvtt".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static VUE: MagikaTypeInfo = MagikaTypeInfo {
    label: c"vue".as_ptr(),
    mime_type: c"application/javascript".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Vue source".as_ptr(),
    extensions: [c"vue".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static WAD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wad".as_ptr(),
    mime_type: c"application/wad".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"WAD".as_ptr(),
    extensions: [c"wad".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WASM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wasm".as_ptr(),
    mime_type: c"application/wasm".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"Web Assembly".as_ptr(),
    extensions: [c"wasm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WAV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wav".as_ptr(),
    mime_type: c"audio/x-wav".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"Waveform Audio file (WAV)".as_ptr(),
    extensions: [c"wav".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WB3: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wb3".as_ptr(),
    mime_type: c"application/x-quattro-pro".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Quattro Pro spreadsheet".as_ptr(),
    extensions: [c"wb1".as_ptr(), c"wb2".as_ptr(), c"wb3".as_ptr(), c"wq1".as_ptr(), c"wq2".as_ptr(), c"wkq".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WEBM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"webm".as_ptr(),
    mime_type: c"video/webm".as_ptr(),
    group: c"video".as_ptr(),
    description: c"WebM media file".as_ptr(),
    extensions: [c"webm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WEBP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"webp".as_ptr(),
    mime_type: c"image/webp".as_ptr(),
    group: c"image".as_ptr(),
    description: c"WebP media file".as_ptr(),
    extensions: [c"webp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WIM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wim".as_ptr(),
    mime_type: c"application/x-ms-wim".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Windows Imaging Format".as_ptr(),
    extensions: [c"wim".as_ptr(), c"swm".as_ptr(), c"esd".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WINREGISTRY: MagikaTypeInfo = MagikaTypeInfo {
    label: c"winregistry".as_ptr(),
    mime_type: c"text/x-ms-regedit".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Windows Registry text".as_ptr(),
    extensions: [c"reg".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static WIREDTIGER: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wiredtiger".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"application".as_ptr(),
    description: c"WiredTiger storage".as_ptr(),
    extensions: [c"wt".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WKT: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wkt".as_ptr(),
    mime_type: c"text/plain".as_ptr(),
    group: c"application".as_ptr(),
    description: c"Well-Known Text geometry".as_ptr(),
    extensions: [c"wkt".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static WMA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wma".as_ptr(),
    mime_type: c"audio/x-ms-wma".as_ptr(),
    group: c"audio".as_ptr(),
    description: c"Windows Media Audio".as_ptr(),
    extensions: [c"wma".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WMF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wmf".as_ptr(),
    mime_type: c"image/wmf".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Windows metafile".as_ptr(),
    extensions: [c"wmf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WMV: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wmv".as_ptr(),
    mime_type: c"video/x-ms-wmv".as_ptr(),
    group: c"video".as_ptr(),
    description: c"Windows Media Video".as_ptr(),
    extensions: [c"wmv".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WOFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"woff".as_ptr(),
    mime_type: c"font/woff".as_ptr(),
    group: c"font".as_ptr(),
    description: c"Web Open Font Format".as_ptr(),
    extensions: [c"woff".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WOFF2: MagikaTypeInfo = MagikaTypeInfo {
    label: c"woff2".as_ptr(),
    mime_type: c"font/woff2".as_ptr(),
    group: c"font".as_ptr(),
    description: c"Web Open Font Format v2".as_ptr(),
    extensions: [c"woff2".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static WORDPRO: MagikaTypeInfo = MagikaTypeInfo {
    label: c"wordpro".as_ptr(),
    mime_type: c"application/vnd.lotus-wordpro".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Lotus Word Pro document".as_ptr(),
    extensions: [c"lwp".as_ptr(), c"mwp".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XAR: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xar".as_ptr(),
    mime_type: c"application/x-xar".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"XAR archive compressed data".as_ptr(),
    extensions: [c"pkg".as_ptr(), c"xar".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XCF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xcf".as_ptr(),
    mime_type: c"image/x-xcf".as_ptr(),
    group: c"image".as_ptr(),
    description: c"Gimp image".as_ptr(),
    extensions: [c"xcf".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XCOFF: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xcoff".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"executable".as_ptr(),
    description: c"XCOFF".as_ptr(),
    extensions: [c"o".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XLS: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xls".as_ptr(),
    mime_type: c"application/vnd.ms-excel".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Excel CDF document".as_ptr(),
    extensions: [c"xls".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XLSB: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xlsb".as_ptr(),
    mime_type: c"application/vnd.ms-excel.sheet.binary.macroEnabled.12".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Excel 2007+ document (binary format)".as_ptr(),
    extensions: [c"xlsb".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XLSX: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xlsx".as_ptr(),
    mime_type: c"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".as_ptr(),
    group: c"document".as_ptr(),
    description: c"Microsoft Excel 2007+ document".as_ptr(),
    extensions: [c"xlsx".as_ptr(), c"xlsm".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xml".as_ptr(),
    mime_type: c"text/xml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"XML document".as_ptr(),
    extensions: [c"xml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static XPI: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xpi".as_ptr(),
    mime_type: c"application/zip".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Compressed installation archive (XPI)".as_ptr(),
    extensions: [c"xpi".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static XSD: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xsd".as_ptr(),
    mime_type: c"application/xml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"XML Schema".as_ptr(),
    extensions: [c"xsd".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static XZ: MagikaTypeInfo = MagikaTypeInfo {
    label: c"xz".as_ptr(),
    mime_type: c"application/x-xz".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"XZ compressed data".as_ptr(),
    extensions: [c"xz".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static YAML: MagikaTypeInfo = MagikaTypeInfo {
    label: c"yaml".as_ptr(),
    mime_type: c"application/x-yaml".as_ptr(),
    group: c"code".as_ptr(),
    description: c"YAML source".as_ptr(),
    extensions: [c"yml".as_ptr(), c"yaml".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static YARA: MagikaTypeInfo = MagikaTypeInfo {
    label: c"yara".as_ptr(),
    mime_type: c"text/x-yara".as_ptr(),
    group: c"code".as_ptr(),
    description: c"YARA rule".as_ptr(),
    extensions: [c"yar".as_ptr(), c"yara".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ZBRUSH: MagikaTypeInfo = MagikaTypeInfo {
    label: c"zbrush".as_ptr(),
    mime_type: c"application/octet-stream".as_ptr(),
    group: c"image".as_ptr(),
    description: c"ZBrush project / tool".as_ptr(),
    extensions: [c"zpr".as_ptr(), c"ztl".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ZIG: MagikaTypeInfo = MagikaTypeInfo {
    label: c"zig".as_ptr(),
    mime_type: c"text/zig".as_ptr(),
    group: c"code".as_ptr(),
    description: c"Zig source".as_ptr(),
    extensions: [c"zig".as_ptr(), ptr::null()].as_ptr(),
    is_text: true,
};

#[rustfmt::skip] pub(crate) static ZIP: MagikaTypeInfo = MagikaTypeInfo {
    label: c"zip".as_ptr(),
    mime_type: c"application/zip".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Zip archive data".as_ptr(),
    extensions: [c"zip".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ZLIBSTREAM: MagikaTypeInfo = MagikaTypeInfo {
    label: c"zlibstream".as_ptr(),
    mime_type: c"application/zlib".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"zlib compressed data".as_ptr(),
    extensions: [ptr::null()].as_ptr(),
    is_text: false,
};

#[rustfmt::skip] pub(crate) static ZST: MagikaTypeInfo = MagikaTypeInfo {
    label: c"zst".as_ptr(),
    mime_type: c"application/zstd".as_ptr(),
    group: c"archive".as_ptr(),
    description: c"Zstandard".as_ptr(),
    extensions: [c"zst".as_ptr(), ptr::null()].as_ptr(),
    is_text: false,
};

pub(crate) fn content_type_info(content_type: magika::ContentType) -> &'static MagikaTypeInfo {
    match content_type {
        magika::ContentType::_123 => &_123,
        magika::ContentType::_3ds => &_3DS,
        magika::ContentType::_3dsm => &_3DSM,
        magika::ContentType::_3dsx => &_3DSX,
        magika::ContentType::_3gp => &_3GP,
        magika::ContentType::_3mf => &_3MF,
        magika::ContentType::Access => &ACCESS,
        magika::ContentType::Ace => &ACE,
        magika::ContentType::Aff => &AFF,
        magika::ContentType::Ai => &AI,
        magika::ContentType::Aidl => &AIDL,
        magika::ContentType::Alembic => &ALEMBIC,
        magika::ContentType::AmigaHunk => &AMIGA_HUNK,
        magika::ContentType::Amr => &AMR,
        magika::ContentType::AndroidBoot => &ANDROID_BOOT,
        magika::ContentType::Ani => &ANI,
        magika::ContentType::Aout => &AOUT,
        magika::ContentType::Apk => &APK,
        magika::ContentType::Applebplist => &APPLEBPLIST,
        magika::ContentType::Appledouble => &APPLEDOUBLE,
        magika::ContentType::Appleplist => &APPLEPLIST,
        magika::ContentType::Applesingle => &APPLESINGLE,
        magika::ContentType::Ar => &AR,
        magika::ContentType::Arc => &ARC,
        magika::ContentType::Arcgrid => &ARCGRID,
        magika::ContentType::Arj => &ARJ,
        magika::ContentType::Arrow => &ARROW,
        magika::ContentType::Arsc => &ARSC,
        magika::ContentType::Asar => &ASAR,
        magika::ContentType::Asd => &ASD,
        magika::ContentType::Asf => &ASF,
        magika::ContentType::Asm => &ASM,
        magika::ContentType::Asp => &ASP,
        magika::ContentType::AtariTos => &ATARI_TOS,
        magika::ContentType::Au => &AU,
        magika::ContentType::Autohotkey => &AUTOHOTKEY,
        magika::ContentType::Autoit => &AUTOIT,
        magika::ContentType::Avi => &AVI,
        magika::ContentType::Avif => &AVIF,
        magika::ContentType::Avro => &AVRO,
        magika::ContentType::Awk => &AWK,
        magika::ContentType::Axml => &AXML,
        magika::ContentType::Bam => &BAM,
        magika::ContentType::Batch => &BATCH,
        magika::ContentType::Bazel => &BAZEL,
        magika::ContentType::Beam => &BEAM,
        magika::ContentType::Berkeleydb => &BERKELEYDB,
        magika::ContentType::Bib => &BIB,
        magika::ContentType::Blend => &BLEND,
        magika::ContentType::BlurayIndx => &BLURAY_INDX,
        magika::ContentType::Bmp => &BMP,
        magika::ContentType::Bpg => &BPG,
        magika::ContentType::Bpl => &BPL,
        magika::ContentType::Bson => &BSON,
        magika::ContentType::Bzip => &BZIP,
        magika::ContentType::Bzip3 => &BZIP3,
        magika::ContentType::C => &C,
        magika::ContentType::Cab => &CAB,
        magika::ContentType::Castledb => &CASTLEDB,
        magika::ContentType::Cat => &CAT,
        magika::ContentType::Catboost => &CATBOOST,
        magika::ContentType::Cbor => &CBOR,
        magika::ContentType::Cdf => &CDF,
        magika::ContentType::Chm => &CHM,
        magika::ContentType::ChromiumPak => &CHROMIUM_PAK,
        magika::ContentType::Cinema4d => &CINEMA4D,
        magika::ContentType::Clojure => &CLOJURE,
        magika::ContentType::Cmake => &CMAKE,
        magika::ContentType::Cobol => &COBOL,
        magika::ContentType::Coff => &COFF,
        magika::ContentType::Coffeescript => &COFFEESCRIPT,
        magika::ContentType::Collada => &COLLADA,
        magika::ContentType::Cpp => &CPP,
        magika::ContentType::Cram => &CRAM,
        magika::ContentType::Crt => &CRT,
        magika::ContentType::Crx => &CRX,
        magika::ContentType::Cs => &CS,
        magika::ContentType::Csproj => &CSPROJ,
        magika::ContentType::Css => &CSS,
        magika::ContentType::Csv => &CSV,
        magika::ContentType::Cubin => &CUBIN,
        magika::ContentType::CustomDestinations => &CUSTOM_DESTINATIONS,
        magika::ContentType::Dart => &DART,
        magika::ContentType::Db2 => &DB2,
        magika::ContentType::Dbase => &DBASE,
        magika::ContentType::Dds => &DDS,
        magika::ContentType::Deb => &DEB,
        magika::ContentType::Degas => &DEGAS,
        magika::ContentType::Dex => &DEX,
        magika::ContentType::Dfm => &DFM,
        magika::ContentType::Dicom => &DICOM,
        magika::ContentType::Diff => &DIFF,
        magika::ContentType::Dm => &DM,
        magika::ContentType::Dmg => &DMG,
        magika::ContentType::Doc => &DOC,
        magika::ContentType::Dockerfile => &DOCKERFILE,
        magika::ContentType::Docx => &DOCX,
        magika::ContentType::Dosmbr => &DOSMBR,
        magika::ContentType::Dotx => &DOTX,
        magika::ContentType::Dsstore => &DSSTORE,
        magika::ContentType::Duckdb => &DUCKDB,
        magika::ContentType::Dwg => &DWG,
        magika::ContentType::Dxbc => &DXBC,
        magika::ContentType::Dxf => &DXF,
        magika::ContentType::Dxil => &DXIL,
        magika::ContentType::Elf => &ELF,
        magika::ContentType::Elixir => &ELIXIR,
        magika::ContentType::Emf => &EMF,
        magika::ContentType::Eml => &EML,
        magika::ContentType::Empty => &EMPTY,
        magika::ContentType::Epub => &EPUB,
        magika::ContentType::Erb => &ERB,
        magika::ContentType::Erdas => &ERDAS,
        magika::ContentType::Erlang => &ERLANG,
        magika::ContentType::Ese => &ESE,
        magika::ContentType::Fasta => &FASTA,
        magika::ContentType::Fastq => &FASTQ,
        magika::ContentType::Fbx => &FBX,
        magika::ContentType::Filemaker => &FILEMAKER,
        magika::ContentType::Firebird => &FIREBIRD,
        magika::ContentType::Fits => &FITS,
        magika::ContentType::Flac => &FLAC,
        magika::ContentType::Flatgeobuf => &FLATGEOBUF,
        magika::ContentType::Flv => &FLV,
        magika::ContentType::Fortran => &FORTRAN,
        magika::ContentType::Fpx => &FPX,
        magika::ContentType::FreedesktopMimeMagic => &FREEDESKTOP_MIME_MAGIC,
        magika::ContentType::Gemfile => &GEMFILE,
        magika::ContentType::Gemspec => &GEMSPEC,
        magika::ContentType::Geojson => &GEOJSON,
        magika::ContentType::Geopackage => &GEOPACKAGE,
        magika::ContentType::Ggml => &GGML,
        magika::ContentType::Gguf => &GGUF,
        magika::ContentType::Gif => &GIF,
        magika::ContentType::Gitattributes => &GITATTRIBUTES,
        magika::ContentType::Gitmodules => &GITMODULES,
        magika::ContentType::Gltf => &GLTF,
        magika::ContentType::Gml => &GML,
        magika::ContentType::Go => &GO,
        magika::ContentType::Gpx => &GPX,
        magika::ContentType::Gradle => &GRADLE,
        magika::ContentType::Grib => &GRIB,
        magika::ContentType::Groovy => &GROOVY,
        magika::ContentType::Gzip => &GZIP,
        magika::ContentType::H2 => &H2,
        magika::ContentType::H5 => &H5,
        magika::ContentType::Handlebars => &HANDLEBARS,
        magika::ContentType::Haskell => &HASKELL,
        magika::ContentType::Hcl => &HCL,
        magika::ContentType::Hdf4 => &HDF4,
        magika::ContentType::Heif => &HEIF,
        magika::ContentType::Hfs => &HFS,
        magika::ContentType::Hlp => &HLP,
        magika::ContentType::Hta => &HTA,
        magika::ContentType::Htaccess => &HTACCESS,
        magika::ContentType::Html => &HTML,
        magika::ContentType::Hve => &HVE,
        magika::ContentType::Hwp => &HWP,
        magika::ContentType::Icc => &ICC,
        magika::ContentType::Icns => &ICNS,
        magika::ContentType::Ico => &ICO,
        magika::ContentType::Ics => &ICS,
        magika::ContentType::Iges => &IGES,
        magika::ContentType::Ignorefile => &IGNOREFILE,
        magika::ContentType::Ilbm => &ILBM,
        magika::ContentType::Img => &IMG,
        magika::ContentType::Ini => &INI,
        magika::ContentType::Intelhex => &INTELHEX,
        magika::ContentType::Internetshortcut => &INTERNETSHORTCUT,
        magika::ContentType::Iosapp => &IOSAPP,
        magika::ContentType::IpsPatch => &IPS_PATCH,
        magika::ContentType::Ipynb => &IPYNB,
        magika::ContentType::Iso => &ISO,
        magika::ContentType::Jar => &JAR,
        magika::ContentType::Java => &JAVA,
        magika::ContentType::JavaPack200 => &JAVA_PACK200,
        magika::ContentType::Javabytecode => &JAVABYTECODE,
        magika::ContentType::Javascript => &JAVASCRIPT,
        magika::ContentType::Jinja => &JINJA,
        magika::ContentType::Jng => &JNG,
        magika::ContentType::Jnlp => &JNLP,
        magika::ContentType::Jp2 => &JP2,
        magika::ContentType::Jpeg => &JPEG,
        magika::ContentType::Json => &JSON,
        magika::ContentType::Jsonl => &JSONL,
        magika::ContentType::Julia => &JULIA,
        magika::ContentType::Jxl => &JXL,
        magika::ContentType::Keras => &KERAS,
        magika::ContentType::Kml => &KML,
        magika::ContentType::Kmz => &KMZ,
        magika::ContentType::Koala => &KOALA,
        magika::ContentType::Kotlin => &KOTLIN,
        magika::ContentType::Las => &LAS,
        magika::ContentType::Latex => &LATEX,
        magika::ContentType::Leveldb => &LEVELDB,
        magika::ContentType::Lha => &LHA,
        magika::ContentType::Lightwave => &LIGHTWAVE,
        magika::ContentType::Lisp => &LISP,
        magika::ContentType::LlvmBitcode => &LLVM_BITCODE,
        magika::ContentType::LlvmIr => &LLVM_IR,
        magika::ContentType::Lmdb => &LMDB,
        magika::ContentType::Lnk => &LNK,
        magika::ContentType::Lrz => &LRZ,
        magika::ContentType::Lua => &LUA,
        magika::ContentType::Luabytecode => &LUABYTECODE,
        magika::ContentType::Lz => &LZ,
        magika::ContentType::Lz4 => &LZ4,
        magika::ContentType::Lzx => &LZX,
        magika::ContentType::M3u => &M3U,
        magika::ContentType::M4 => &M4,
        magika::ContentType::Macho => &MACHO,
        magika::ContentType::Maff => &MAFF,
        magika::ContentType::Makefile => &MAKEFILE,
        magika::ContentType::Mapinfo => &MAPINFO,
        magika::ContentType::Markdown => &MARKDOWN,
        magika::ContentType::Mat => &MAT,
        magika::ContentType::Matlab => &MATLAB,
        magika::ContentType::Max => &MAX,
        magika::ContentType::Maya => &MAYA,
        magika::ContentType::Mbtiles => &MBTILES,
        magika::ContentType::Mht => &MHT,
        magika::ContentType::Midi => &MIDI,
        magika::ContentType::Minidump => &MINIDUMP,
        magika::ContentType::Mkv => &MKV,
        magika::ContentType::Mp2 => &MP2,
        magika::ContentType::Mp3 => &MP3,
        magika::ContentType::Mp4 => &MP4,
        magika::ContentType::MpegPs => &MPEG_PS,
        magika::ContentType::Mpegts => &MPEGTS,
        magika::ContentType::Mscompress => &MSCOMPRESS,
        magika::ContentType::Msgpack => &MSGPACK,
        magika::ContentType::Msi => &MSI,
        magika::ContentType::Msix => &MSIX,
        magika::ContentType::Mst => &MST,
        magika::ContentType::Mtl => &MTL,
        magika::ContentType::Mum => &MUM,
        magika::ContentType::MysqlStorage => &MYSQL_STORAGE,
        magika::ContentType::Netcdf => &NETCDF,
        magika::ContentType::NetwareNlm => &NETWARE_NLM,
        magika::ContentType::Nifti => &NIFTI,
        magika::ContentType::Npy => &NPY,
        magika::ContentType::Npz => &NPZ,
        magika::ContentType::Nrrd => &NRRD,
        magika::ContentType::Nupkg => &NUPKG,
        magika::ContentType::Obj => &OBJ,
        magika::ContentType::Objectivec => &OBJECTIVEC,
        magika::ContentType::Ocaml => &OCAML,
        magika::ContentType::Odex => &ODEX,
        magika::ContentType::Odp => &ODP,
        magika::ContentType::Ods => &ODS,
        magika::ContentType::Odt => &ODT,
        magika::ContentType::Ogg => &OGG,
        magika::ContentType::Omf => &OMF,
        magika::ContentType::One => &ONE,
        magika::ContentType::Onnx => &ONNX,
        magika::ContentType::OpenvinoIr => &OPENVINO_IR,
        magika::ContentType::OracleDb => &ORACLE_DB,
        magika::ContentType::Orc => &ORC,
        magika::ContentType::Osm => &OSM,
        magika::ContentType::Otf => &OTF,
        magika::ContentType::Outlook => &OUTLOOK,
        magika::ContentType::Palmos => &PALMOS,
        magika::ContentType::Paradox => &PARADOX,
        magika::ContentType::Parquet => &PARQUET,
        magika::ContentType::Pascal => &PASCAL,
        magika::ContentType::Pbm => &PBM,
        magika::ContentType::Pbzx => &PBZX,
        magika::ContentType::Pcap => &PCAP,
        magika::ContentType::Pcapng => &PCAPNG,
        magika::ContentType::Pcd => &PCD,
        magika::ContentType::Pdb => &PDB,
        magika::ContentType::Pdf => &PDF,
        magika::ContentType::Pebin => &PEBIN,
        magika::ContentType::Pem => &PEM,
        magika::ContentType::Perl => &PERL,
        magika::ContentType::Pff2 => &PFF2,
        magika::ContentType::Pgp => &PGP,
        magika::ContentType::Php => &PHP,
        magika::ContentType::Pickle => &PICKLE,
        magika::ContentType::Ply => &PLY,
        magika::ContentType::Pmtiles => &PMTILES,
        magika::ContentType::Png => &PNG,
        magika::ContentType::Po => &PO,
        magika::ContentType::PostgresDump => &POSTGRES_DUMP,
        magika::ContentType::Postscript => &POSTSCRIPT,
        magika::ContentType::Powershell => &POWERSHELL,
        magika::ContentType::Ppt => &PPT,
        magika::ContentType::Pptx => &PPTX,
        magika::ContentType::Prefetch => &PREFETCH,
        magika::ContentType::Printfox => &PRINTFOX,
        magika::ContentType::Prolog => &PROLOG,
        magika::ContentType::Proteindb => &PROTEINDB,
        magika::ContentType::Proto => &PROTO,
        magika::ContentType::Protobuf => &PROTOBUF,
        magika::ContentType::Psd => &PSD,
        magika::ContentType::Pub => &PUB,
        magika::ContentType::Python => &PYTHON,
        magika::ContentType::Pythonbytecode => &PYTHONBYTECODE,
        magika::ContentType::Pythonpar => &PYTHONPAR,
        magika::ContentType::Pytorch => &PYTORCH,
        magika::ContentType::PytorchExport => &PYTORCH_EXPORT,
        magika::ContentType::Qgis => &QGIS,
        magika::ContentType::Qoi => &QOI,
        magika::ContentType::Qt => &QT,
        magika::ContentType::R => &R,
        magika::ContentType::Randombytes => &RANDOMBYTES,
        magika::ContentType::Randomtxt => &RANDOMTXT,
        magika::ContentType::Rar => &RAR,
        magika::ContentType::Rdata => &RDATA,
        magika::ContentType::Rdf => &RDF,
        magika::ContentType::Rdp => &RDP,
        magika::ContentType::Realm => &REALM,
        magika::ContentType::RedisAof => &REDIS_AOF,
        magika::ContentType::RedisRdb => &REDIS_RDB,
        magika::ContentType::Rhinoceros => &RHINOCEROS,
        magika::ContentType::Rlib => &RLIB,
        magika::ContentType::RobloxRbxm => &ROBLOX_RBXM,
        magika::ContentType::Rocksdb => &ROCKSDB,
        magika::ContentType::Rpm => &RPM,
        magika::ContentType::Rst => &RST,
        magika::ContentType::Rtf => &RTF,
        magika::ContentType::Ruby => &RUBY,
        magika::ContentType::Rust => &RUST,
        magika::ContentType::Rzip => &RZIP,
        magika::ContentType::Safetensors => &SAFETENSORS,
        magika::ContentType::Sas => &SAS,
        magika::ContentType::Scala => &SCALA,
        magika::ContentType::Scriptwsf => &SCRIPTWSF,
        magika::ContentType::Scss => &SCSS,
        magika::ContentType::Segy => &SEGY,
        magika::ContentType::Sevenzip => &SEVENZIP,
        magika::ContentType::Sgml => &SGML,
        magika::ContentType::Sh3d => &SH3D,
        magika::ContentType::Shapefile => &SHAPEFILE,
        magika::ContentType::Shell => &SHELL,
        magika::ContentType::Sit => &SIT,
        magika::ContentType::Sitx => &SITX,
        magika::ContentType::Sketchup => &SKETCHUP,
        magika::ContentType::Skops => &SKOPS,
        magika::ContentType::Smali => &SMALI,
        magika::ContentType::Snap => &SNAP,
        magika::ContentType::Solidity => &SOLIDITY,
        magika::ContentType::Spirv => &SPIRV,
        magika::ContentType::Spss => &SPSS,
        magika::ContentType::Sql => &SQL,
        magika::ContentType::Sqlite => &SQLITE,
        magika::ContentType::Squashfs => &SQUASHFS,
        magika::ContentType::Srecord => &SRECORD,
        magika::ContentType::Srt => &SRT,
        magika::ContentType::Stata => &STATA,
        magika::ContentType::Step => &STEP,
        magika::ContentType::Stlbinary => &STLBINARY,
        magika::ContentType::Stltext => &STLTEXT,
        magika::ContentType::Sum => &SUM,
        magika::ContentType::Svd => &SVD,
        magika::ContentType::Svg => &SVG,
        magika::ContentType::Swf => &SWF,
        magika::ContentType::Swift => &SWIFT,
        magika::ContentType::Tar => &TAR,
        magika::ContentType::Tcl => &TCL,
        magika::ContentType::Tensorflowjs => &TENSORFLOWJS,
        magika::ContentType::Textproto => &TEXTPROTO,
        magika::ContentType::Tflite => &TFLITE,
        magika::ContentType::Tga => &TGA,
        magika::ContentType::Thumbsdb => &THUMBSDB,
        magika::ContentType::Tiff => &TIFF,
        magika::ContentType::Tmdx => &TMDX,
        magika::ContentType::Toml => &TOML,
        magika::ContentType::Torchscript => &TORCHSCRIPT,
        magika::ContentType::Torrent => &TORRENT,
        magika::ContentType::Tsv => &TSV,
        magika::ContentType::Ttf => &TTF,
        magika::ContentType::Twig => &TWIG,
        magika::ContentType::Txt => &TXT,
        magika::ContentType::Typescript => &TYPESCRIPT,
        magika::ContentType::Udf => &UDF,
        magika::ContentType::UefiFv => &UEFI_FV,
        magika::ContentType::Uf2 => &UF2,
        magika::ContentType::Undefined => &UNDEFINED,
        magika::ContentType::Unityfs => &UNITYFS,
        magika::ContentType::Unixcompress => &UNIXCOMPRESS,
        magika::ContentType::Unknown => &UNKNOWN,
        magika::ContentType::Usd => &USD,
        magika::ContentType::Vba => &VBA,
        magika::ContentType::Vbe => &VBE,
        magika::ContentType::Vcard => &VCARD,
        magika::ContentType::Vcdiff => &VCDIFF,
        magika::ContentType::VcfGenomics => &VCF_GENOMICS,
        magika::ContentType::Vcs => &VCS,
        magika::ContentType::Vcxproj => &VCXPROJ,
        magika::ContentType::Verilog => &VERILOG,
        magika::ContentType::Vhd => &VHD,
        magika::ContentType::Vhdl => &VHDL,
        magika::ContentType::Vib => &VIB,
        magika::ContentType::Visio => &VISIO,
        magika::ContentType::Vtk => &VTK,
        magika::ContentType::Vtt => &VTT,
        magika::ContentType::Vue => &VUE,
        magika::ContentType::Wad => &WAD,
        magika::ContentType::Wasm => &WASM,
        magika::ContentType::Wav => &WAV,
        magika::ContentType::Wb3 => &WB3,
        magika::ContentType::Webm => &WEBM,
        magika::ContentType::Webp => &WEBP,
        magika::ContentType::Wim => &WIM,
        magika::ContentType::Winregistry => &WINREGISTRY,
        magika::ContentType::Wiredtiger => &WIREDTIGER,
        magika::ContentType::Wkt => &WKT,
        magika::ContentType::Wma => &WMA,
        magika::ContentType::Wmf => &WMF,
        magika::ContentType::Wmv => &WMV,
        magika::ContentType::Woff => &WOFF,
        magika::ContentType::Woff2 => &WOFF2,
        magika::ContentType::Wordpro => &WORDPRO,
        magika::ContentType::Xar => &XAR,
        magika::ContentType::Xcf => &XCF,
        magika::ContentType::Xcoff => &XCOFF,
        magika::ContentType::Xls => &XLS,
        magika::ContentType::Xlsb => &XLSB,
        magika::ContentType::Xlsx => &XLSX,
        magika::ContentType::Xml => &XML,
        magika::ContentType::Xpi => &XPI,
        magika::ContentType::Xsd => &XSD,
        magika::ContentType::Xz => &XZ,
        magika::ContentType::Yaml => &YAML,
        magika::ContentType::Yara => &YARA,
        magika::ContentType::Zbrush => &ZBRUSH,
        magika::ContentType::Zig => &ZIG,
        magika::ContentType::Zip => &ZIP,
        magika::ContentType::Zlibstream => &ZLIBSTREAM,
        magika::ContentType::Zst => &ZST,
        _ => unreachable!(),
    }
}
