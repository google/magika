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

//! SQLite 3 subformat descriptors and tiered schema/header matchers (Tier 0 `application_id` and
//! `user_version`, Tier 3 disambiguated DDL/`S4` hashes, Tier 2A exact table-set `S1` hashes, and
//! Tier 2B structural anchor rules).

use super::{TextEncoding, fnv1a64};
use crate::resolvers::magic::{Subformat, tag_u32};

// ============================================================================
// Subformat descriptors
// ============================================================================

static SUB_ACORN_IMAGE: Subformat = Subformat::new("Acorn image (.acorn)");
static SUB_ACTIVEPRESENTER: Subformat = Subformat::new("ActivePresenter project (.approj)");
static SUB_ADOBE_ACROBAT_SYNC: Subformat =
    Subformat::new("Adobe Acrobat Cloud Synchronizer database");
static SUB_ADOBE_CC_DATATABLE: Subformat = Subformat::new("Adobe Acrobat Creative Cloud cache");
static SUB_ADOBE_CC_PCD_MASTER: Subformat =
    Subformat::new("Adobe Creative Cloud PCD master database (pcd.db)");
static SUB_ADOBE_CC_PIM: Subformat =
    Subformat::new("Adobe Creative Cloud package manager database (pim.db)");
static SUB_ADOBE_CRCOMMON: Subformat = Subformat::new("Adobe Acrobat CRCommon cache");
static SUB_ADOBE_LIGHTROOM: Subformat = Subformat::new("Adobe Lightroom catalog (.lrcat)");
static SUB_ADOBE_LIGHTROOM_TEMP: Subformat =
    Subformat::new("Adobe Lightroom temporary import catalog");
static SUB_ADOBE_MEDIA_DB: Subformat =
    Subformat::new("Adobe Creative Suite / Creative Cloud Installer Media database (Media_db.db)");
static SUB_ADOBE_MUSE: Subformat = Subformat::new("Adobe Muse project (.muse)");
static SUB_ADOBE_OPM_DB: Subformat = Subformat::new("Adobe Creative Cloud OOBE policy database");
static SUB_ADOBE_PCD_CACHE: Subformat = Subformat::new("Adobe Creative Cloud PCD licensing cache");
static SUB_ADOBE_READER_MSGS: Subformat = Subformat::new("Adobe Acrobat Reader messaging cache");
static SUB_ADOBE_SHARED_DATA_EVENTS: Subformat =
    Subformat::new("Adobe Creative Cloud SharedDataEvents");
static SUB_AIRFLOW_DB: Subformat = Subformat::new("Apache Airflow metadata database");
static SUB_AMD_DXCACHE: Subformat = Subformat::new("AMD DirectX shader cache (.dxcache)");
static SUB_ANDROID_ACCOUNTS: Subformat =
    Subformat::new("Android AccountManager database (accounts.db)");
static SUB_ANDROID_AIRGUARD: Subformat =
    Subformat::new("AirGuard AirTag tracker detection database (attd_db)");
static SUB_ANDROID_BURNER: Subformat =
    Subformat::new("Burner Android communication database (burners.sqlite)");
static SUB_ANDROID_CALENDAR: Subformat =
    Subformat::new("Android CalendarProvider database (calendar.db)");
static SUB_ANDROID_CONTACTS: Subformat =
    Subformat::new("Android Contacts Provider database (contacts2.db)");
static SUB_ANDROID_DIGITAL_WELLBEING: Subformat =
    Subformat::new("Android Digital Wellbeing usage database (app_usage)");
static SUB_ANDROID_DOWNLOADS: Subformat =
    Subformat::new("Android DownloadProvider database (downloads.db)");
static SUB_ANDROID_KEYSTORE: Subformat = Subformat::new("Android Keystore 2.0 database");
static SUB_ANDROID_MEDIA: Subformat = Subformat::new("Android MediaProvider database");
static SUB_ANDROID_MMSSMS: Subformat =
    Subformat::new("Android Telephony MMS/SMS database (mmssms.db)");
static SUB_ANDROID_ROOM: Subformat = Subformat::new("Android Jetpack Room database");
static SUB_ANDROID_SETTINGS: Subformat =
    Subformat::new("Android SettingsProvider database (settings.db)");
static SUB_ANDROID_SIMPLESTORAGE: Subformat =
    Subformat::new("Android System Intelligence launch database (SimpleStorage)");
static SUB_ANDROID_TELEPHONY: Subformat =
    Subformat::new("Android Telephony Carriers database (telephony.db)");
static SUB_ANDROID_TURBO_BATTERY: Subformat =
    Subformat::new("Android Device Health Services battery database (turbo.db)");
static SUB_ANDROID_TV: Subformat = Subformat::new("Android TvProvider database");
static SUB_ANDROID_TWITTER: Subformat = Subformat::new("Twitter / X Android database (twitter.db)");
static SUB_ANDROID_VIBER: Subformat =
    Subformat::new("Viber Messenger Android database (viber_data)");
static SUB_ANDROID_WEBVIEW_CACHE: Subformat =
    Subformat::new("Android WebView HTTP Cache (webviewCache.db)");
static SUB_ANDROID_WEBVIEW_CREDS: Subformat =
    Subformat::new("Android WebView Credentials database (webview.db)");
static SUB_ANDROID_WORKMANAGER: Subformat = Subformat::new("AndroidX WorkManager database");
static SUB_ANGR_DB: Subformat = Subformat::new("angr binary analysis database (.adb)");
static SUB_ANKI_1_DECK: Subformat = Subformat::new("Anki 1.x flashcard deck (.anki)");
static SUB_ANKI_2_DECK: Subformat = Subformat::new("Anki flashcard deck (.anki2)");
static SUB_ANTIGRAVITY_CLI_SESSION: Subformat =
    Subformat::new("Google Antigravity CLI session database (session.db)");
static SUB_APPLE_ACCOUNTS3: Subformat =
    Subformat::new("Apple Accounts3 CoreData database (Accounts3.sqlite)");
static SUB_APPLE_ADDRESSBOOK: Subformat =
    Subformat::new("Apple AddressBook database (AddressBook.sqlitedb)");
static SUB_APPLE_APS_DB: Subformat =
    Subformat::new("Apple Push Notification Service database (aps.db)");
static SUB_APPLE_CALENDAR: Subformat =
    Subformat::new("Apple Calendar database (Calendar.sqlitedb)");
static SUB_APPLE_CALL_HISTORY: Subformat =
    Subformat::new("Apple iOS Call History database (CallHistory.storedata)");
static SUB_APPLE_CFURLCACHE: Subformat =
    Subformat::new("Apple CFURLCache network cache (Cache.db)");
static SUB_APPLE_COREDATA: Subformat = Subformat::new("Apple CoreData persistent store");
static SUB_APPLE_DATAUSAGE: Subformat =
    Subformat::new("Apple Data Usage CoreData database (DataUsage.sqlite)");
static SUB_APPLE_DOC_REVISIONS: Subformat =
    Subformat::new("Apple macOS Document Revisions database");
static SUB_APPLE_FCP_EVENT: Subformat =
    Subformat::new("Apple Final Cut Pro / iMovie Event CoreData database (.fcpevent)");
static SUB_APPLE_HEALTHKIT: Subformat =
    Subformat::new("Apple iOS HealthKit database (healthdb_secure.sqlite)");
static SUB_APPLE_IMESSAGE: Subformat = Subformat::new("Apple iMessage / SMS database (sms.db)");
static SUB_APPLE_IOS_POWERLOG: Subformat =
    Subformat::new("Apple iOS Powerlog telemetry database (CurrentPowerlog.PLSQL)");
static SUB_APPLE_IPHOTO_LIB: Subformat = Subformat::new("Apple iPhoto / Aperture library database");
static SUB_APPLE_IPHOTO_ROOTPIXELS: Subformat =
    Subformat::new("Apple iPhoto / Aperture RootPixels database");
static SUB_APPLE_ITUNES_EXTRAS: Subformat =
    Subformat::new("Apple iTunes Library Extras CDDB database (.itdb)");
static SUB_APPLE_KNOWLEDGEC: Subformat =
    Subformat::new("Apple KnowledgeC CoreData database (knowledgeC.db)");
static SUB_APPLE_MAIL_ENVELOPE: Subformat = Subformat::new("Apple Mail Envelope Index database");
static SUB_APPLE_NETUSAGE: Subformat =
    Subformat::new("Apple Network Usage CoreData database (netusage.sqlite)");
static SUB_APPLE_NOTES_LEGACY: Subformat =
    Subformat::new("Apple macOS Legacy Notes CoreData database");
static SUB_APPLE_NOTES_MODERN: Subformat =
    Subformat::new("Apple Notes CoreData database (NoteStore.sqlite)");
static SUB_APPLE_NOTIF_CENTER: Subformat =
    Subformat::new("Apple macOS Notification Center database");
static SUB_APPLE_PHOTOS_PREVIEW: Subformat = Subformat::new("Apple Photos preview cache");
static SUB_APPLE_QUARANTINE: Subformat = Subformat::new("Apple macOS QuarantineEventsV2 database");
static SUB_APPLE_SCREENTIME: Subformat = Subformat::new("Apple Screen Time CoreData database");
static SUB_APPLE_TCC: Subformat = Subformat::new("Apple TCC permissions database (TCC.db)");
static SUB_APPLE_WEBKIT_DB: Subformat =
    Subformat::new("Apple WebKit database info store (__WebKitDatabaseInfoTable__)");
static SUB_APSIM_DB: Subformat = Subformat::new("APSIM simulator database");
static SUB_AUDACITY_3: Subformat =
    Subformat::with_ids("Audacity 3 project (.aup3)", "fmt/1826", None);
static SUB_AUTOCAD_DIMPTS: Subformat = Subformat::new("AutoCAD dimension points cache");
static SUB_AUTOCAD_FDO: Subformat = Subformat::new("AutoCAD Map 3D FDO spatial database (.sdf)");
static SUB_AUTOPSY_TSK: Subformat = Subformat::new("The Sleuth Kit / Autopsy forensic database");
static SUB_BALSAMIQ_BMPR: Subformat = Subformat::new("Balsamiq Mockups project (.bmpr)");
static SUB_BEEREF_SCENE: Subformat = Subformat::new("BeeRef scene (.bee)");
static SUB_BENTLEY_BELN: Subformat = Subformat::new("Bentley localization database");
static SUB_BENTLEY_BESQLITE: Subformat = Subformat::new("Bentley BeSQLite database");
static SUB_BINARY_NINJA: Subformat = Subformat::new("Binary Ninja analysis database (.bndb)");
static SUB_BINDIFF_DB: Subformat = Subformat::new("BinDiff binary comparison database (.BinDiff)");
static SUB_BINDIFF_WORKSPACE: Subformat =
    Subformat::new("BinDiff Workspace database (.BinDiffWorkspace)");
static SUB_BITCOIN_WALLET: Subformat = Subformat::new("Bitcoin Core descriptor wallet");
static SUB_BNSQL_EXPORT: Subformat = Subformat::new("Binary Ninja SQLite export database (BNSQL)");
static SUB_CALIBRE_LIBRARY: Subformat = Subformat::new("Calibre library database");
static SUB_CERN_CMS_CONDDB: Subformat = Subformat::new("CERN CMS CondDB database");
static SUB_CEWE_PHOTOBOOK: Subformat = Subformat::new("CEWE Photobook project (.mcfx)");
static SUB_CHERRYTREE_NOTE: Subformat = Subformat::new("CherryTree note document (.ctb)");
static SUB_CHROMADB: Subformat = Subformat::new("ChromaDB vector database (chroma.sqlite3)");
static SUB_CHROMIUM_AFFILIATION: Subformat =
    Subformat::new("Chromium Password Affiliation database");
static SUB_CHROMIUM_APP_CACHE: Subformat = Subformat::new("Chromium HTML5 Application Cache");
static SUB_CHROMIUM_ATTRIBUTION: Subformat =
    Subformat::new("Chromium Attribution Reporting database");
static SUB_CHROMIUM_COOKIES: Subformat = Subformat::new("Chromium Cookies database");
static SUB_CHROMIUM_DIPS: Subformat =
    Subformat::new("Chromium Bounce Tracking Mitigations database (DIPS)");
static SUB_CHROMIUM_EXT_ACTIVITY: Subformat =
    Subformat::new("Chromium Extension Activity database");
static SUB_CHROMIUM_FAVICONS: Subformat = Subformat::new("Chromium Favicons database");
static SUB_CHROMIUM_FLEDGE: Subformat = Subformat::new("Chromium Protected Audience database");
static SUB_CHROMIUM_FPS: Subformat = Subformat::new("Chromium First-Party Sets database");
static SUB_CHROMIUM_HISTORY: Subformat = Subformat::new("Chromium History database");
static SUB_CHROMIUM_HISTORY_EMBEDDINGS: Subformat =
    Subformat::new("Chromium History Embeddings database");
static SUB_CHROMIUM_HISTORY_INDEX: Subformat =
    Subformat::new("Chromium full-text History Index database");
static SUB_CHROMIUM_INDEXEDDB: Subformat = Subformat::new("Chromium IndexedDB database");
static SUB_CHROMIUM_LOCALSTORAGE: Subformat = Subformat::new("Chromium LocalStorage (ItemTable)");
static SUB_CHROMIUM_LOGIN_DATA: Subformat = Subformat::new("Chromium Login Data database");
static SUB_CHROMIUM_NEL: Subformat = Subformat::new("Chromium Reporting and NEL database");
static SUB_CHROMIUM_NET_PREDICTOR: Subformat =
    Subformat::new("Chromium Network Action Predictor database");
static SUB_CHROMIUM_ORIGIN_CERTS: Subformat =
    Subformat::new("Chromium Origin Bound Certs database");
static SUB_CHROMIUM_POWER_BOOKMARKS: Subformat =
    Subformat::new("Chromium Power Bookmarks database");
static SUB_CHROMIUM_QUOTA_MANAGER: Subformat = Subformat::new("Chromium QuotaManager database");
static SUB_CHROMIUM_SHARED_STORAGE: Subformat = Subformat::new("Chromium Shared Storage database");
static SUB_CHROMIUM_SHORTCUTS: Subformat = Subformat::new("Chromium Shortcuts database");
static SUB_CHROMIUM_TOPICS: Subformat = Subformat::new("Chromium Browsing Topics database");
static SUB_CHROMIUM_TOP_SITES: Subformat = Subformat::new("Chromium Top Sites database");
static SUB_CHROMIUM_TRUST_TOKENS: Subformat = Subformat::new("Chromium Trust Tokens database");
static SUB_CHROMIUM_UKM: Subformat = Subformat::new("Chromium URL-Keyed Metrics database");
static SUB_CHROMIUM_WEB_DATA: Subformat = Subformat::new("Chromium Web Data database");
static SUB_CLIP_STUDIO_PAINT: Subformat = Subformat::new("Clip Studio Paint artwork (.clip)");
static SUB_COLMAP_DB: Subformat = Subformat::new("COLMAP 3D reconstruction database");
static SUB_CORSAIR_ICUE: Subformat = Subformat::new("Corsair iCUE package registry");
static SUB_DARKTABLE_DATA: Subformat = Subformat::new("Darktable styles and presets database");
static SUB_DARKTABLE_LIB: Subformat = Subformat::new("Darktable photo library database");
static SUB_DAW_VST_CACHE: Subformat = Subformat::new("Audio DAW VST plugin cache");
static SUB_DEBUGINFOD_DB: Subformat = Subformat::new("GNU elfutils debuginfod index");
static SUB_DENON_MARANTZ_DMU: Subformat =
    Subformat::new("Denon / Marantz media manual database (.dmu)");
static SUB_DFANALYZER_ZINDEX: Subformat = Subformat::new("DFAnalyzer zindex compressed file index");
static SUB_DIAPHORA_DB: Subformat = Subformat::new("Diaphora program diffing database (.diaphora)");
static SUB_DIGIKAM_DB: Subformat = Subformat::new("KDE digiKam photo database");
static SUB_DRAKON_DIAGRAM: Subformat = Subformat::new("DRAKON flowchart diagram (.drn)");
static SUB_DROPBOX_SYNC_HISTORY: Subformat = Subformat::new("Dropbox sync history database");
static SUB_EMBEDDED_MEDIA_LIB: Subformat = Subformat::new("Embedded media player library");
static SUB_EMBEDDED_RECENT_PLAY: Subformat = Subformat::new("Embedded media recent play database");
static SUB_ESRI_ST_GEOMETRY: Subformat = Subformat::new("Esri ST_Geometry database");
static SUB_FAIL2BAN_DB: Subformat = Subformat::new("Fail2Ban ban database");
static SUB_FAR_MANAGER_CONFIG: Subformat = Subformat::new("Far Manager v3 configuration database");
static SUB_FILES_BY_GOOGLE: Subformat = Subformat::new("Files by Google Android master database");
static SUB_FIREBASE_APP_MEASUREMENT: Subformat =
    Subformat::new("Google Play / Firebase App Measurement database");
static SUB_FIREFOX_ADDONS: Subformat =
    Subformat::new("Mozilla Firefox Add-ons metadata database (addons.sqlite)");
static SUB_FIREFOX_CONTENT_PREFS: Subformat =
    Subformat::new("Mozilla Firefox Content Preferences database (content-prefs.sqlite)");
static SUB_FIREFOX_COOKIES: Subformat =
    Subformat::new("Mozilla Firefox Cookies database (cookies.sqlite)");
static SUB_FIREFOX_DOWNLOADS: Subformat =
    Subformat::new("Mozilla Firefox Legacy Downloads database (downloads.sqlite)");
static SUB_FIREFOX_EXTENSIONS: Subformat =
    Subformat::new("Mozilla Firefox Extensions database (extensions.sqlite)");
static SUB_FIREFOX_FAVICONS: Subformat =
    Subformat::new("Mozilla Firefox Favicons database (favicons.sqlite)");
static SUB_FIREFOX_FORM_HISTORY: Subformat =
    Subformat::new("Mozilla Firefox Form History database (formhistory.sqlite)");
static SUB_FIREFOX_HEALTH_REPORT: Subformat =
    Subformat::new("Mozilla Firefox Health Report database (healthreport.sqlite)");
static SUB_FIREFOX_INDEXEDDB: Subformat = Subformat::new("Mozilla Firefox IndexedDB database");
static SUB_FIREFOX_OFFLINE_CACHE: Subformat =
    Subformat::new("Mozilla Firefox Offline Application Cache");
static SUB_FIREFOX_PERMISSIONS: Subformat =
    Subformat::new("Mozilla Firefox Site Permissions database (permissions.sqlite)");
static SUB_FIREFOX_PLACES: Subformat =
    Subformat::new("Mozilla Firefox Places database (places.sqlite)");
static SUB_FIREFOX_REMOTE_SETTINGS: Subformat =
    Subformat::new("Mozilla Firefox Remote Settings database (kinto.sqlite)");
static SUB_FIREFOX_SIGNONS: Subformat =
    Subformat::new("Mozilla Firefox Legacy Signons database (signons.sqlite)");
static SUB_FIREFOX_STORAGE: Subformat =
    Subformat::new("Mozilla Firefox Storage Manager database (storage.sqlite)");
static SUB_FIREFOX_URL_CLASSIFIER: Subformat =
    Subformat::new("Mozilla Firefox SafeBrowsing URL Classifier database");
static SUB_FIREFOX_WEBAPPSSTORE: Subformat =
    Subformat::new("Mozilla Firefox DOM LocalStorage database (webappsstore.sqlite)");
static SUB_FLARE_SHELLCODE_HASHES: Subformat =
    Subformat::new("FLARE shellcode API hashes database (sc_hashes.db)");
static SUB_FORENSICSTORE_ELEM: Subformat =
    Subformat::new("ForensicStore container (.forensicstore)");
static SUB_FOSSIL_BUNDLE: Subformat = Subformat::new("Fossil SCM bundle");
static SUB_FOSSIL_CHECKOUT: Subformat = Subformat::new("Fossil SCM checkout");
static SUB_FOSSIL_GLOBAL_CFG: Subformat = Subformat::new("Fossil SCM global configuration");
static SUB_FOSSIL_REPO: Subformat = Subformat::new("Fossil SCM repository");
static SUB_GAMEANALYTICS_CACHE: Subformat = Subformat::new("GameAnalytics SDK event cache");
static SUB_GEOPACKAGE_SCHEMA: Subformat =
    Subformat::with_ids("OGC GeoPackage (schema)", "fmt/1700", Some("fdd000520"));
static SUB_GHIDRASQL_EXPORT: Subformat =
    Subformat::new("Ghidra SQLite export database (GhidraSQL)");
static SUB_GNOME_TRACKER_SPARQL: Subformat = Subformat::new("GNOME Tracker SPARQL store");
static SUB_GNOME_ZEITGEIST: Subformat = Subformat::new("GNOME Zeitgeist activity database");
static SUB_GNUPG_KEYBOX: Subformat = Subformat::new("GnuPG 2 Keybox keyring (pubring.db)");
static SUB_GNUPG_TOFU: Subformat = Subformat::new("GnuPG 2 TOFU policy database (tofu.db)");
static SUB_GOOGLE_ANALYTICS_V4: Subformat =
    Subformat::new("Google Analytics Android SDK v4 database");
static SUB_GOOGLE_DRIVE_SNAPSHOT: Subformat =
    Subformat::new("Google Drive Backup and Sync snapshot database");
static SUB_GOOGLE_HANGOUTS: Subformat =
    Subformat::new("Google Hangouts Android conversations database (babel.db)");
static SUB_GOOGLE_SAFE_BROWSING: Subformat = Subformat::new("Google Safe Browsing chunk database");
static SUB_GRAFANA_DB: Subformat = Subformat::new("Grafana database (grafana.db)");
static SUB_HEIMDAL_KRB5: Subformat = Subformat::new("Heimdal Kerberos 5 credential cache");
static SUB_HOME_ASSISTANT_DB: Subformat = Subformat::new("Home Assistant recorder database");
static SUB_IDARLING_DB: Subformat =
    Subformat::new("IDArling collaborative IDA server database (idarling.db)");
static SUB_IDASQL_EXPORT: Subformat = Subformat::new("IDA Pro SQLite export database (IDASQL)");
static SUB_INTERNET_ARCHIVE_META: Subformat =
    Subformat::new("Internet Archive S3 per-key metadata database (*_meta.sqlite)");
static SUB_IOS_IMO_HD: Subformat =
    Subformat::new("IMO HD Messenger iOS chat database (IMODb2.sqlite)");
static SUB_IOS_INSTAGRAM_DIRECT: Subformat =
    Subformat::new("Instagram Direct iOS threads database");
static SUB_IOS_KIK_MESSENGER: Subformat =
    Subformat::new("Kik Messenger iOS chat database (kik.sqlite)");
static SUB_IOS_MANIFEST: Subformat = Subformat::new("Apple iOS Backup Manifest (Manifest.db)");
static SUB_IOS_TWITTER: Subformat = Subformat::new("Twitter / X iOS database (twitter.db)");
static SUB_IPYTHON_HISTORY: Subformat =
    Subformat::new("IPython shell history database (history.sqlite)");
static SUB_JELLYFIN_LIBRARY: Subformat = Subformat::new("Jellyfin / Emby media library database");
static SUB_JUPYTER_NBSIG: Subformat = Subformat::new("Jupyter Notebook trust signatures database");
static SUB_K3S_KINE_DB: Subformat = Subformat::new("K3s / Kine Kubernetes etcd-shim database");
static SUB_KASPERSKY_KAV_REPORTS: Subformat =
    Subformat::new("Kaspersky Anti-Virus reports database");
static SUB_KASPERSKY_KVDB: Subformat =
    Subformat::new("Kaspersky key-value settings database (.kvdb)");
static SUB_KDE_KSTARS: Subformat = Subformat::new("KDE KStars catalog (.kscat)");
static SUB_KISMET_CAPTURE: Subformat = Subformat::new("Kismet wireless capture database (.kismet)");
static SUB_KODI_VIDEOS: Subformat = Subformat::new("Kodi video library database");
static SUB_KYUA_RESULTS: Subformat = Subformat::new("BSD Kyua test results database");
static SUB_LANGCHAIN_CACHE: Subformat = Subformat::new("LangChain LLM cache database");
static SUB_LIBCHEWING_PHRASE_DB: Subformat = Subformat::new("libchewing user phrase database");
static SUB_LINUX_PERF_DB: Subformat = Subformat::new("Linux perf trace export database");
static SUB_LOGITECH_GHUB: Subformat =
    Subformat::new("Logitech G HUB / Logi Options+ settings database (settings.db)");
static SUB_MACOS_APP_USAGE: Subformat =
    Subformat::new("Apple macOS Application Usage database (application_usage.sqlite)");
static SUB_MAKEMANDB: Subformat = Subformat::new("BSD makemandb manual page index");
static SUB_MANDOC_DB: Subformat = Subformat::new("BSD mandoc manual page index");
static SUB_MAPLE_WORKBOOK: Subformat = Subformat::new("Maple workbook (.maple)");
static SUB_MATRIX_RUST_SDK: Subformat = Subformat::new("Matrix Rust SDK crypto store");
pub(super) static SUB_MBTILES_SCHEMA: Subformat = Subformat::new("MBTiles (schema)");
static SUB_MINECRAFT_COREPROTECT: Subformat = Subformat::new("Minecraft CoreProtect database");
static SUB_MINECRAFT_LWC: Subformat = Subformat::new("Minecraft LWC protection database");
static SUB_MINECRAFT_PLOTME: Subformat = Subformat::new("Minecraft PlotMe database");
static SUB_MLFLOW_DB: Subformat = Subformat::new("MLflow tracking database (mlflow.db)");
static SUB_MONEY_MANAGER_EX: Subformat = Subformat::new("Money Manager Ex database (.mmb)");
pub(super) static SUB_MONOTONE_REPO: Subformat = Subformat::new("Monotone SCM repository (.mtn)");
static SUB_MOZILLA_NSS_CERT9: Subformat =
    Subformat::new("Mozilla NSS Public Certificate store (cert9.db)");
static SUB_MOZILLA_NSS_KEY4: Subformat = Subformat::new("Mozilla NSS Private Key store (key4.db)");
static SUB_NIX_BINARY_CACHE: Subformat = Subformat::new("Nix binary cache metadata database");
static SUB_NIX_FETCHER_CACHE: Subformat = Subformat::new("Nix fetcher cache");
static SUB_NIX_STORE: Subformat = Subformat::new("Nix / GNU Guix store database");
static SUB_OFFICE_C2R: Subformat = Subformat::new("Microsoft Office Click-to-Run database");
static SUB_ONE_C_EVENTLOG: Subformat = Subformat::new("1C:Enterprise 8 event log database");
static SUB_OPENCODE_SESSION: Subformat =
    Subformat::new("OpenCode AI coding agent session database (opencode.db)");
static SUB_OPERA_LOAD_STATS: Subformat = Subformat::new("Opera Load Statistics database");
static SUB_OPERA_SESSION: Subformat = Subformat::new("Opera Browser Session database");
static SUB_OPTUNA_DB: Subformat = Subformat::new("Optuna study database (optuna.db)");
static SUB_OSGEO_PROJ: Subformat = Subformat::new("OSGeo PROJ geodetic registry (proj.db)");
static SUB_PAESSLER_PRTG: Subformat = Subformat::new("Paessler PRTG Network Monitor database");
static SUB_PDBSQL_EXPORT: Subformat =
    Subformat::new("Microsoft PDB SQLite export database (PDBSQL)");
static SUB_PHOTOTHUMB_CACHE: Subformat =
    Subformat::new("Photo thumbnail cache database (photothumb.db)");
static SUB_PLASO_STORAGE: Subformat = Subformat::new("Plaso forensic event storage (.plaso)");
static SUB_PLASO_WINEVT_RC: Subformat =
    Subformat::new("Plaso Windows Event Log resources database (winevt-rc.db)");
static SUB_PLEX_LIBRARY: Subformat = Subformat::new("Plex Media Server library database");
static SUB_PYTHON_DBM_SQLITE3: Subformat = Subformat::new("Python dbm.sqlite3 database");
static SUB_PYTHON_LOCKFILE: Subformat = Subformat::new("Python lockfile.sqlitelockfile database");
static SUB_QT_COMPRESSED_HELP: Subformat =
    Subformat::new("Qt Compressed Help documentation database (.qch)");
static SUB_QT_HELP_COLLECTION: Subformat =
    Subformat::new("Qt Help Collection index database (.qhc)");
static SUB_QUICK_MACROS_2: Subformat =
    Subformat::new("Quick Macros 2 automation database (.qml / .qm2)");
static SUB_REFLET_DB: Subformat = Subformat::new("Reflet database (.reflet)");
static SUB_RESONIC_PLAYER: Subformat = Subformat::new("Resonic Player media database");
static SUB_RPM_REPO_METADATA: Subformat =
    Subformat::new("RPM/YUM/DNF repository metadata database");
static SUB_RTI_APEX_PROJECT: Subformat =
    Subformat::new("RTI Integration Designer APEX project database");
static SUB_SAFARI_HISTORY: Subformat = Subformat::new("Apple Safari History database (History.db)");
static SUB_SAFARI_STORAGE_TRACKER: Subformat =
    Subformat::new("Apple Safari LocalStorage tracker (StorageTracker.db)");
static SUB_SAFARI_WEBPAGE_ICONS: Subformat =
    Subformat::new("Apple Safari WebpageIcons database (WebpageIcons.db)");
static SUB_SDL_TRADOS: Subformat = Subformat::new("SDL Trados translation memory (.sdltm)");
static SUB_SIDECHANNELMARVELS_TRACER: Subformat =
    Subformat::new("SideChannelMarvels TracerGrind / TracerPIN trace database");
static SUB_SIGNAL_DESKTOP: Subformat = Subformat::new("Signal Desktop database");
static SUB_SKETCH_DOC: Subformat = Subformat::new("Sketch design document (.sketch)");
static SUB_SKYPE_CONFIG_DB: Subformat = Subformat::new("Microsoft Skype configuration database");
static SUB_SKYPE_MAIN_DB: Subformat = Subformat::new("Microsoft Skype main database (main.db)");
static SUB_SOURCETRAIL_DB: Subformat =
    Subformat::new("Sourcetrail source index database (.srctrldb)");
static SUB_SPATIALITE: Subformat = Subformat::new("SpatiaLite spatial database");
static SUB_SQLAR: Subformat = Subformat::new("SQLite Archive (.sqlar)");
static SUB_SUPERANTISPYWARE_DB: Subformat =
    Subformat::new("SUPERAntiSpyware configuration database (.db3)");
static SUB_SVN_REP_CACHE: Subformat =
    Subformat::new("Apache Subversion FSFS representation cache (rep-cache.db)");
static SUB_SVN_WC: Subformat = Subformat::new("Apache Subversion working copy database (wc.db)");
static SUB_TANGO_ANDROID: Subformat = Subformat::new("Tango Messenger Android database (tc.db)");
static SUB_TENSORBOARD_DB: Subformat = Subformat::new("TensorFlow / TensorBoard summary database");
static SUB_TEXNICARD_DB: Subformat = Subformat::new("TeXnicard card database");
static SUB_THUNDERBIRD_GLOBAL_MSGS: Subformat =
    Subformat::new("Mozilla Thunderbird Global Messages database");
static SUB_TOPCON_SURVEY_JOB: Subformat = Subformat::new("Topcon Survey Job database (.tsj)");
static SUB_TWINMOTION_ITEM: Subformat = Subformat::new("Twinmotion library item (.tmi)");
static SUB_TWINMOTION_PROJECT: Subformat = Subformat::new("Twinmotion project (.tm)");
static SUB_UNITY_ASSET_VERSIONING: Subformat =
    Subformat::new("Unity Editor Asset Versioning database");
static SUB_UNITY_SHADER_CACHE: Subformat =
    Subformat::new("Unity Editor Shader Cache (ShaderCache.db)");
static SUB_VISUAL_PARADIGM: Subformat = Subformat::new("Visual Paradigm UML project (.vpp)");
static SUB_VISUAL_STUDIO_STORAGE_IDE: Subformat =
    Subformat::new("Microsoft Visual Studio solution cache (storage.ide)");
static SUB_VIVALDI_CALENDAR: Subformat = Subformat::new("Vivaldi Browser Calendar database");
static SUB_VSCODE_STATE: Subformat = Subformat::new("VS Code workspace state (state.vscdb)");
static SUB_VS_CPP_BROWSE: Subformat =
    Subformat::new("Microsoft Visual Studio C++ browse database (.browse.VC.db)");
static SUB_VS_SLNX_INDEX: Subformat =
    Subformat::new("Microsoft Visual Studio workspace index (slnx.sqlite)");
static SUB_WAZUH_INVENTORY: Subformat = Subformat::new("Wazuh Syscollector inventory database");
static SUB_WHATSAPP_AXOLOTL: Subformat =
    Subformat::new("WhatsApp Signal-protocol key store (axolotl.db)");
static SUB_WHATSAPP_CONTACTS: Subformat = Subformat::new("WhatsApp Contacts database (wa.db)");
static SUB_WHATSAPP_MSGSTORE: Subformat =
    Subformat::new("WhatsApp Messages database (msgstore.db)");
static SUB_WINDOWS_ASIMOV: Subformat =
    Subformat::new("Microsoft Windows Asimov EventStore database");
static SUB_WINDOWS_EVENTTRANSCRIPT: Subformat =
    Subformat::new("Microsoft Windows EventTranscript database (EventTranscript.db)");
static SUB_WINDOWS_STATEREPOSITORY: Subformat =
    Subformat::new("Microsoft Windows AppX StateRepository database (.srd)");
static SUB_WINDOWS_TIMELINE: Subformat =
    Subformat::new("Microsoft Windows Timeline database (ActivitiesCache.db)");
static SUB_WINDOWS_UPDATE_STORE: Subformat =
    Subformat::new("Microsoft Windows Update Store database");
static SUB_WINDOWS_WPN: Subformat =
    Subformat::new("Microsoft Windows Push Notification database (wpndatabase.db)");
static SUB_WOWOOL_NLP_MODEL: Subformat =
    Subformat::new("Wowool NLP linguistic model database (.dom / .hmm)");
static SUB_XKLB_MEDIA: Subformat = Subformat::new("xklb media library database");
static SUB_YANDEX_AUTOFILL: Subformat =
    Subformat::new("Yandex Browser autofill database (Ya Autofill Data)");

// ============================================================================
// Tier 0: Header `application_id` (@68) and `user_version` (@60)
// ============================================================================

pub(super) const MONOTONE_USER_VERSION: u32 = tag_u32(b"_MTN");

/// SQLite 3 subformat identified directly by its big-endian `application_id` at offset `@68`.
pub(super) fn sqlite_app_subformat(app_id: u32) -> Option<&'static Subformat> {
    const APP_ACORN: u32 = tag_u32(b"Acrn");
    const APP_AMD_DXCACHE: u32 = 0xD3D1_2CDB;
    const APP_AUDACITY_3: u32 = tag_u32(b"AUDY");
    const APP_BEEREF: u32 = 0x7ACC_CCCE;
    const APP_BENTLEY_BELN: u32 = tag_u32(b"BeLn");
    const APP_BENTLEY_BEDB: u32 = tag_u32(b"BeDb");
    const APP_BENTLEY_BESQLITE: u32 = 0xBE7D_EC1A;
    const APP_BINARY_NINJA_BNDB: u32 = tag_u32(b"BNDB");
    const APP_BINARY_NINJA_V35: u32 = tag_u32(b"V35\0");
    const APP_BITCOIN_TESTNET: u32 = 0x0B11_0907;
    const APP_BITCOIN_MAINNET: u32 = 0xF9BE_B4D9;
    const APP_BITCOIN_REGTEST: u32 = 0xFABF_B5DA;
    const APP_CALIBRE: u32 = tag_u32(b"cali");
    const APP_CEWE_PHOTOBOOK: u32 = tag_u32(b"CEWE");
    const APP_CORSAIR_ICUE: u32 = 0x5E96_730E;
    const APP_DFANALYZER_ZINDEX: u32 = tag_u32(b"ZIDX");
    const APP_ESRI_UPPER: u32 = tag_u32(b"ESRI");
    const APP_ESRI_LOWER: u32 = tag_u32(b"Esri");
    const APP_FORENSICSTORE: u32 = tag_u32(b"elem");
    const APP_FOSSIL_CHECKOUT: u32 = 0x0F05_5112;
    const APP_FOSSIL_GLOBAL_CFG: u32 = 0x0F05_5113;
    const APP_FOSSIL_REPO: u32 = 0x0F05_5111;
    const APP_FOSSIL_LEGACY: u32 = tag_u32(b"_FSL");
    const APP_GNOME_TRACKER: u32 = tag_u32(b"Spql");
    const APP_KASPERSKY_KAV: u32 = tag_u32(b"\0KAV");
    const APP_KSTARS: u32 = tag_u32(b"MQQX");
    const APP_LIBCHEWING: u32 = tag_u32(b"CHEW");
    const APP_MAPLE_WORKBOOK: u32 = 0x5CDE_09EF;
    const APP_MONEY_MANAGER_EX: u32 = tag_u32(b"MMEX");
    const APP_PAESSLER_PRTG_MSDB: u32 = tag_u32(b"MSDB");
    const APP_PAESSLER_PRTG: u32 = tag_u32(b"prtg");
    const APP_QUICK_MACROS_2: u32 = tag_u32(b"QM2\0");
    const APP_REFLET: u32 = tag_u32(b"RFLT");
    const APP_RESONIC_PLAYER: u32 = tag_u32(b"#P#P");
    const APP_RTI_APEX: u32 = 0x000C_A439;
    const APP_SQLAR: u32 = tag_u32(b"Sqlr");
    const APP_TENSORBOARD: u32 = 0xFEED_ABEE;
    const APP_TEXNICARD: u32 = 0x6A03_5744;
    const APP_TWINMOTION_ITEM: u32 = tag_u32(b"TMLI");
    const APP_TWINMOTION_PROJECT: u32 = tag_u32(b"TMPR");
    const APP_XKLB_MEDIA: u32 = tag_u32(b"XKLB");

    match app_id {
        APP_ACORN => Some(&SUB_ACORN_IMAGE),
        APP_AMD_DXCACHE => Some(&SUB_AMD_DXCACHE),
        APP_AUDACITY_3 => Some(&SUB_AUDACITY_3),
        APP_BEEREF => Some(&SUB_BEEREF_SCENE),
        APP_BENTLEY_BELN => Some(&SUB_BENTLEY_BELN),
        APP_BENTLEY_BEDB | APP_BENTLEY_BESQLITE => Some(&SUB_BENTLEY_BESQLITE),
        APP_BINARY_NINJA_BNDB | APP_BINARY_NINJA_V35 => Some(&SUB_BINARY_NINJA),
        APP_BITCOIN_TESTNET | APP_BITCOIN_MAINNET | APP_BITCOIN_REGTEST => {
            Some(&SUB_BITCOIN_WALLET)
        }
        APP_CALIBRE => Some(&SUB_CALIBRE_LIBRARY),
        APP_CEWE_PHOTOBOOK => Some(&SUB_CEWE_PHOTOBOOK),
        APP_CORSAIR_ICUE => Some(&SUB_CORSAIR_ICUE),
        APP_DFANALYZER_ZINDEX => Some(&SUB_DFANALYZER_ZINDEX),
        APP_ESRI_UPPER | APP_ESRI_LOWER => Some(&SUB_ESRI_ST_GEOMETRY),
        APP_FORENSICSTORE => Some(&SUB_FORENSICSTORE_ELEM),
        APP_FOSSIL_CHECKOUT => Some(&SUB_FOSSIL_CHECKOUT),
        APP_FOSSIL_GLOBAL_CFG => Some(&SUB_FOSSIL_GLOBAL_CFG),
        APP_FOSSIL_REPO | APP_FOSSIL_LEGACY => Some(&SUB_FOSSIL_REPO),
        APP_GNOME_TRACKER => Some(&SUB_GNOME_TRACKER_SPARQL),
        APP_KASPERSKY_KAV => Some(&SUB_KASPERSKY_KAV_REPORTS),
        APP_KSTARS => Some(&SUB_KDE_KSTARS),
        APP_LIBCHEWING => Some(&SUB_LIBCHEWING_PHRASE_DB),
        APP_MAPLE_WORKBOOK => Some(&SUB_MAPLE_WORKBOOK),
        APP_MONEY_MANAGER_EX => Some(&SUB_MONEY_MANAGER_EX),
        APP_PAESSLER_PRTG_MSDB | APP_PAESSLER_PRTG => Some(&SUB_PAESSLER_PRTG),
        APP_QUICK_MACROS_2 => Some(&SUB_QUICK_MACROS_2),
        APP_REFLET => Some(&SUB_REFLET_DB),
        APP_RESONIC_PLAYER => Some(&SUB_RESONIC_PLAYER),
        APP_RTI_APEX => Some(&SUB_RTI_APEX_PROJECT),
        APP_SQLAR => Some(&SUB_SQLAR),
        APP_TENSORBOARD => Some(&SUB_TENSORBOARD_DB),
        APP_TEXNICARD => Some(&SUB_TEXNICARD_DB),
        APP_TWINMOTION_ITEM => Some(&SUB_TWINMOTION_ITEM),
        APP_TWINMOTION_PROJECT => Some(&SUB_TWINMOTION_PROJECT),
        APP_XKLB_MEDIA => Some(&SUB_XKLB_MEDIA),
        _ => None,
    }
}

// ============================================================================
// Tier 3: Disambiguated DDL & ordered column-tuple (`S4`) matching
// ============================================================================

const S1_SQLAR: u64 = fnv1a64(b"sqlar");
const S1_FILES: u64 = fnv1a64(b"files");
const S1_FILES_PROPERTIES: u64 = fnv1a64(b"files\nproperties");
const S1_CACHE: u64 = fnv1a64(b"cache");
const S1_MAIN: u64 = fnv1a64(b"main");
const S1_DICT: u64 = fnv1a64(b"dict");
const S1_ITEMTABLE: u64 = fnv1a64(b"itemtable");
const S1_DATATABLE: u64 = fnv1a64(b"datatable");
const S1_LOCKS: u64 = fnv1a64(b"locks");
const S1_ORIGINS: u64 = fnv1a64(b"origins");
const S1_TABLES_VERSION_TOBJDIMPTS: u64 = fnv1a64(b"tables_version\ntobjdimpts");
const S1_METADATA_PAYLOAD: u64 = fnv1a64(b"metadata\npayload");
const S1_THUMB: u64 = fnv1a64(b"thumb");
const S1_SETTINGS: u64 = fnv1a64(b"settings");
const S1_STORAGE: u64 = fnv1a64(b"storage");
const S1_MESSAGES: u64 = fnv1a64(b"messages");
const S1_SYNC_HISTORY: u64 = fnv1a64(b"sync_history");
const S1_APPLICATION_USAGE: u64 = fnv1a64(b"application_usage");
const S1_DATA_SNAPSHOTS: u64 = fnv1a64(b"data\nsnapshots");
const S1_ITEMS_TEXTS: u64 = fnv1a64(b"items\ntexts");
const S1_GLOBAL_CONFIG: u64 = fnv1a64(b"global_config");
const S1_CAT_CATALOGS: u64 = fnv1a64(b"cat\ncatalogs");
const S1_CONFIG_RESULTS_UNMATCHED: u64 = fnv1a64(b"config\nresults\nunmatched");
const S1_KINE: u64 = fnv1a64(b"kine");
const S1_REP_CACHE: u64 = fnv1a64(b"rep_cache");
const S1_GROUPS_PREFS_SETTINGS: u64 = fnv1a64(b"groups\nprefs\nsettings");
const S1_DATABASES_EVENTS_PROJECTS: u64 = fnv1a64(b"databases\nevents\nprojects");
const S1_ACTIVE_REFINDEX: u64 = fnv1a64(b"active\nrefindex");
const S1_DIFFS_METADATA: u64 = fnv1a64(b"diffs\nmetadata");

pub(super) fn is_tier3_candidate(s1_hash: u64) -> bool {
    matches!(
        s1_hash,
        S1_SQLAR
            | S1_FILES
            | S1_FILES_PROPERTIES
            | S1_CACHE
            | S1_MAIN
            | S1_DICT
            | S1_ITEMTABLE
            | S1_DATATABLE
            | S1_LOCKS
            | S1_ORIGINS
            | S1_TABLES_VERSION_TOBJDIMPTS
            | S1_METADATA_PAYLOAD
            | S1_THUMB
            | S1_SETTINGS
            | S1_STORAGE
            | S1_MESSAGES
            | S1_SYNC_HISTORY
            | S1_APPLICATION_USAGE
            | S1_DATA_SNAPSHOTS
            | S1_ITEMS_TEXTS
            | S1_GLOBAL_CONFIG
            | S1_CAT_CATALOGS
            | S1_CONFIG_RESULTS_UNMATCHED
            | S1_KINE
            | S1_REP_CACHE
            | S1_GROUPS_PREFS_SETTINGS
            | S1_DATABASES_EVENTS_PROJECTS
            | S1_ACTIVE_REFINDEX
            | S1_DIFFS_METADATA
    )
}

pub(super) fn match_tier3(
    s1_hash: u64, s4_hash: u64, single_sql_hash: u64, enc: TextEncoding,
) -> Option<&'static Subformat> {
    match s1_hash {
        S1_SQLAR => {
            if s4_hash == const { fnv1a64(b"name|mode|mtime|sz|data") } {
                return Some(&SUB_SQLAR);
            }
            None
        }
        S1_FILES => {
            if s4_hash == const { fnv1a64(b"fileid|domain|relativepath|flags|file") } {
                return Some(&SUB_IOS_MANIFEST);
            }
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE Files(Filename TEXT PRIMARY KEY,Data BLOB,LastModified INTEGER)",
                    )
                }
                || s4_hash == 0xD25449ADD81A89B5
            // corpus variant
            {
                return Some(&SUB_CEWE_PHOTOBOOK);
            }
            if s4_hash == const { fnv1a64(b"uri|attributes|data") } {
                return Some(&SUB_WOWOOL_NLP_MODEL);
            }
            None
        }
        S1_FILES_PROPERTIES => {
            if s4_hash == const { fnv1a64(b"fileid|domain|relativepath|flags|file\nkey|value") } {
                return Some(&SUB_IOS_MANIFEST);
            }
            None
        }
        S1_CACHE => {
            if s4_hash == 0xEEC3A6306C02C86C // corpus variant
                || s4_hash
                    == const {
                        fnv1a64(
                            b"_id|url|filepath|lastmodify|etag|expires|expiresstring|mimetype|encoding|httpstatus|location|contentlength|contentdisposition|crossdomain",
                        )
                    }
            {
                return Some(&SUB_ANDROID_WEBVIEW_CACHE);
            }
            if single_sql_hash == const { fnv1a64(b"CREATE TABLE cache(key PRIMARY KEY, value)") } {
                return Some(&SUB_AMD_DXCACHE);
            }
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE Cache (\n    domain    text not null,\n    key       text not null,\n    value     text not null,\n    timestamp integer not null,\n    primary key (domain, key)\n)",
                    )
                }
            {
                return Some(&SUB_NIX_FETCHER_CACHE);
            }
            None
        }
        S1_MAIN => {
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE main(key BLOB PRIMARY KEY NOT NULL, value BLOB NOT NULL)",
                    )
                }
            {
                return Some(&SUB_BITCOIN_WALLET);
            }
            None
        }
        S1_DICT => {
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE Dict (\n    key BLOB UNIQUE NOT NULL,\n    value BLOB NOT NULL\n  )",
                    )
                }
                || single_sql_hash
                    == const {
                        fnv1a64(
                            b"CREATE TABLE Dict (key BLOB UNIQUE NOT NULL, value BLOB NOT NULL)",
                        )
                    }
            {
                return Some(&SUB_PYTHON_DBM_SQLITE3);
            }
            None
        }
        S1_ITEMTABLE => {
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE ItemTable (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB)",
                    )
                }
            {
                return Some(&SUB_VSCODE_STATE);
            }
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE ItemTable (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB NOT NULL ON CONFLICT FAIL)",
                    )
                }
                || (matches!(enc, TextEncoding::Utf16Le)
                    && s4_hash == const { fnv1a64(b"key|value") })
            {
                return Some(&SUB_CHROMIUM_LOCALSTORAGE);
            }
            None
        }
        S1_DATATABLE => {
            if s4_hash == const { fnv1a64(b"sequencenumber|sessionid|attributes|timestamp") } {
                return Some(&SUB_ADOBE_CC_DATATABLE);
            }
            if s4_hash == 0xCC32B7894B55E504 // corpus variant
                || s4_hash
                    == const { fnv1a64(b"sessionid|product|updatetimestamp|status|schemaversion") }
            {
                return Some(&SUB_ADOBE_CRCOMMON);
            }
            None
        }
        S1_LOCKS => {
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE locks(   lock_file varchar(32),   unique_name varchar(32))",
                    )
                }
            {
                return Some(&SUB_PYTHON_LOCKFILE);
            }
            None
        }
        S1_ORIGINS => {
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE Origins (origin TEXT UNIQUE ON CONFLICT REPLACE, path TEXT)",
                    )
                }
                || (matches!(enc, TextEncoding::Utf16Le)
                    && s4_hash == const { fnv1a64(b"origin|path") })
            {
                return Some(&SUB_SAFARI_STORAGE_TRACKER);
            }
            None
        }
        S1_TABLES_VERSION_TOBJDIMPTS => {
            if s4_hash
                == const {
                    fnv1a64(
                        b"id|handle|dimblkname|pt1x|pt1y|pt2x|pt2y|pt3x|pt3y|pt4x|pt4y|pt5x|pt5y|textrot|dimscale|dimstyle|leaderlen|oblique\ntable_name|table_version",
                    )
                }
                || s4_hash == 0x864E4F984E7033E6 // corpus variant
                || s4_hash
                    == const {
                        fnv1a64(b"id|handle|dimtype|ptx|pty|ptz\ntable_name|table_version")
                    }
            {
                return Some(&SUB_AUTOCAD_DIMPTS);
            }
            None
        }
        S1_METADATA_PAYLOAD => {
            if s4_hash == const { fnv1a64(b"name|value\nname|value") } {
                return Some(&SUB_SKETCH_DOC);
            }
            None
        }
        S1_THUMB => {
            if s4_hash == const { fnv1a64(b"fname|tcreate|tmodify|fsize|width|height|image") } {
                return Some(&SUB_PHOTOTHUMB_CACHE);
            }
            None
        }
        S1_SETTINGS => {
            if single_sql_hash
                == const {
                    fnv1a64(
                        b"CREATE TABLE SETTINGS ( id INTEGER, name TEXT COLLATE NOCASE, type INTEGER, data BLOB, PRIMARY KEY(id asc) )",
                    )
                }
            {
                return Some(&SUB_SUPERANTISPYWARE_DB);
            }
            None
        }
        S1_STORAGE => {
            if s4_hash == const { fnv1a64(b"id|keyhash|keylob|valuelob") } {
                return Some(&SUB_KASPERSKY_KVDB);
            }
            None
        }
        S1_MESSAGES => {
            if s4_hash == 0x153092B036325D5D {
                // corpus variant
                return Some(&SUB_FIREBASE_APP_MEASUREMENT);
            }
            None
        }
        S1_SYNC_HISTORY => {
            if s4_hash == 0x91E616D5CD0E5D35 // corpus variant
                || s4_hash
                    == const {
                        fnv1a64(
                            b"event_type|file_event_type|direction|file_id|local_path|timestamp|other_user",
                        )
                    }
                || s4_hash
                    == const {
                        fnv1a64(
                            b"event_type|file_event_type|direction|file_id|local_path|other_user|timestamp",
                        )
                    }
            {
                return Some(&SUB_DROPBOX_SYNC_HISTORY);
            }
            None
        }
        S1_APPLICATION_USAGE => {
            if s4_hash
                == const { fnv1a64(b"event|bundle_id|app_version|app_path|last_time|number_times") }
            {
                return Some(&SUB_MACOS_APP_USAGE);
            }
            None
        }
        S1_DATA_SNAPSHOTS => {
            if s4_hash
                == const { fnv1a64(b"_id|_date_created|file\n_id|_date_created|uuid|label|file") }
            {
                return Some(&SUB_LOGITECH_GHUB);
            }
            None
        }
        S1_ITEMS_TEXTS => {
            if s4_hash == 0x1A8AB686B74B00DE {
                // corpus variant
                return Some(&SUB_QUICK_MACROS_2);
            }
            None
        }
        S1_GLOBAL_CONFIG => {
            if s4_hash == const { fnv1a64(b"name|value") } {
                return Some(&SUB_FOSSIL_GLOBAL_CFG);
            }
            None
        }
        S1_CAT_CATALOGS => {
            if matches!(
                s4_hash,
                0xBDCB06F068450A32 | 0xBDB36E6D143200E2 // corpus variants
            ) {
                return Some(&SUB_KDE_KSTARS);
            }
            None
        }
        S1_CONFIG_RESULTS_UNMATCHED => {
            if s4_hash
                == const {
                    fnv1a64(
                        b"main_db|diff_db|version|date\ntype|line|address|name\ntype|line|address|name|address2|name2|ratio|nodes1|nodes2|description",
                    )
                }
            {
                return Some(&SUB_DIAPHORA_DB);
            }
            None
        }
        S1_KINE => {
            if s4_hash
                == const {
                    fnv1a64(
                        b"id|name|created|deleted|create_revision|prev_revision|lease|value|old_value",
                    )
                }
            {
                return Some(&SUB_K3S_KINE_DB);
            }
            None
        }
        S1_REP_CACHE => {
            if s4_hash == const { fnv1a64(b"hash|revision|offset|size|expanded_size") } {
                return Some(&SUB_SVN_REP_CACHE);
            }
            None
        }
        S1_GROUPS_PREFS_SETTINGS => {
            if s4_hash == const { fnv1a64(b"id|groupid|settingid|value\nid|name\nid|name") } {
                return Some(&SUB_FIREFOX_CONTENT_PREFS);
            }
            None
        }
        S1_DATABASES_EVENTS_PROJECTS => {
            if s4_hash
                == const {
                    fnv1a64(
                        b"name|hash|file|type|date\nproject|database|tick|dict\nproject|name|date",
                    )
                }
            {
                return Some(&SUB_IDARLING_DB);
            }
            None
        }
        S1_ACTIVE_REFINDEX => {
            if s4_hash
                == const { fnv1a64(b"uid|classname|xmldata|blobdata\nuid|refedorowneduid|owns") }
            {
                return Some(&SUB_ADOBE_MUSE);
            }
            None
        }
        S1_DIFFS_METADATA => {
            if s4_hash == const { fnv1a64(b"id|path\nversion") } {
                return Some(&SUB_BINDIFF_WORKSPACE);
            }
            None
        }
        _ => None,
    }
}

// ============================================================================
// Tier 2A: Exact normalized table-set (`S1`) FNV-1a64 matching
// ============================================================================

const fn sort_s1_table<const N: usize>(
    mut arr: [(u64, &'static Subformat); N],
) -> [(u64, &'static Subformat); N] {
    let mut i = 1;
    while i < N {
        let mut j = i;
        while j > 0 && arr[j - 1].0 > arr[j].0 {
            arr.swap(j - 1, j);
            j -= 1;
        }
        i += 1;
    }
    let mut k = 1;
    while k < N {
        assert!(arr[k - 1].0 < arr[k].0, "duplicate S1 hash in S1_EXACT");
        k += 1;
    }
    arr
}

const S1_EXACT: [(u64, &Subformat); 74] = sort_s1_table([
    (fnv1a64(b"cookies\nmeta"), &SUB_CHROMIUM_COOKIES),
    (fnv1a64(b"logins\nmeta"), &SUB_CHROMIUM_LOGIN_DATA),
    (fnv1a64(b"autofill\nmeta"), &SUB_CHROMIUM_WEB_DATA),
    (fnv1a64(b"meta\nthumbnails"), &SUB_CHROMIUM_TOP_SITES),
    (fnv1a64(b"meta\ntop_sites"), &SUB_CHROMIUM_TOP_SITES),
    (fnv1a64(b"buckets\nmeta\nquota"), &SUB_CHROMIUM_QUOTA_MANAGER),
    (fnv1a64(b"caches\ndeletableresponseids\nentries\ngroups\nmeta\nnamespaces\nonlinewhitelists"), &SUB_CHROMIUM_APP_CACHE),
    (fnv1a64(b"metrics\numa_metrics\nurls"), &SUB_CHROMIUM_UKM),
    (fnv1a64(b"channel_id\nmeta"), &SUB_CHROMIUM_ORIGIN_CERTS),
    (fnv1a64(b"info\nmeta\npages\npages_content\npages_segdir\npages_segments"), &SUB_CHROMIUM_HISTORY_INDEX),
    (fnv1a64(b"meta\nrecords\nsync_metadata"), &SUB_YANDEX_AUTOFILL),
    (fnv1a64(b"add_chunks\nadd_chunks_data\nlists\nstatus\nsub_chunks"), &SUB_GOOGLE_SAFE_BROWSING),
    (fnv1a64(b"metadata\nnssprivate"), &SUB_MOZILLA_NSS_KEY4),
    (fnv1a64(b"nssprivate"), &SUB_MOZILLA_NSS_KEY4),
    (fnv1a64(b"metadata\nnsspublic"), &SUB_MOZILLA_NSS_CERT9),
    (fnv1a64(b"nsspublic"), &SUB_MOZILLA_NSS_CERT9),
    (fnv1a64(b"cache\ndatabase\norigin\nrepository"), &SUB_FIREFOX_STORAGE),
    (fnv1a64(b"moz_cookies"), &SUB_FIREFOX_COOKIES),
    (fnv1a64(b"moz_formhistory"), &SUB_FIREFOX_FORM_HISTORY),
    (fnv1a64(b"moz_deleted_formhistory\nmoz_formhistory"), &SUB_FIREFOX_FORM_HISTORY),
    (fnv1a64(b"moz_hosts"), &SUB_FIREFOX_PERMISSIONS),
    (fnv1a64(b"moz_hosts\nmoz_perms"), &SUB_FIREFOX_PERMISSIONS),
    (0xFD945D07B0AF2EEC, &SUB_FIREFOX_PERMISSIONS), // corpus variant
    (fnv1a64(b"webappsstore2"), &SUB_FIREFOX_WEBAPPSSTORE),
    (fnv1a64(b"webappsstore"), &SUB_FIREFOX_WEBAPPSSTORE),
    (fnv1a64(b"collection_data\ncollection_metadata"), &SUB_FIREFOX_REMOTE_SETTINGS),
    (fnv1a64(b"moz_cache\nmoz_cache_groups\nmoz_cache_namespaces"), &SUB_FIREFOX_OFFLINE_CACHE),
    (fnv1a64(b"moz_classifier\nmoz_subs\nmoz_tables"), &SUB_FIREFOX_URL_CLASSIFIER),
    (fnv1a64(b"meta\nwindow_attrs\nwindows"), &SUB_OPERA_SESSION),
    (fnv1a64(b"accounts\ncalendar\nevent_type\nevents\ninvite\nmeta\nnotifications\nrecurring_exceptions"), &SUB_VIVALDI_CALENDAR),
    (fnv1a64(b"image_attributes\nlayer_attributes\nlayers"), &SUB_ACORN_IMAGE),
    (fnv1a64(b"autosave\nproject\nsampleblocks"), &SUB_AUDACITY_3),
    (fnv1a64(b"project\nsampleblocks"), &SUB_AUDACITY_3),
    (0xE31003883F914C8E, &SUB_BEEREF_SCENE), // corpus variant
    (fnv1a64(b"bblob\nbconfig"), &SUB_FOSSIL_BUNDLE),
    (0x955AC41C0E74D8D2, &SUB_TEXNICARD_DB), // corpus variant
    (fnv1a64(b"branches\ninfo\nresources\nthumbnails"), &SUB_BALSAMIQ_BMPR),
    (0xCA4D0746D3F20FFD, &SUB_BALSAMIQ_BMPR), // corpus variant
    (fnv1a64(b"pref_events\nversion_table"), &SUB_ADOBE_SHARED_DATA_EVENTS),
    (fnv1a64(b"domain_data\npcd_meta"), &SUB_ADOBE_PCD_CACHE),
    (fnv1a64(b"opm_data\nopm_data_v2\nopm_meta"), &SUB_ADOBE_OPM_DB),
    (fnv1a64(b"cards\ncol\ngraves\nnotes\nrevlog"), &SUB_ANKI_2_DECK),
    (fnv1a64(b"bookmark\nchildren\ncodebox\ngrid\nimage\nnode"), &SUB_CHERRYTREE_NOTE),
    (fnv1a64(b"assetversion\nchangeset\nconfiguration\nparentfolders\nrow_counts"), &SUB_UNITY_ASSET_VERSIONING),
    (fnv1a64(b"shadererrors"), &SUB_UNITY_SHADER_CACHE),
    (0x3B05E3163085E11D, &SUB_AMD_DXCACHE), // corpus variant
    (0x533D5568338E97D6, &SUB_AMD_DXCACHE), // corpus variant
    (fnv1a64(b"documentdata1\nprojectdata1\nsolutiondata1\nstringinfo1"), &SUB_VISUAL_STUDIO_STORAGE_IDE),
    (fnv1a64(b"documentdata2\nprojectdata2\nsolutiondata2\nstringinfo2"), &SUB_VISUAL_STUDIO_STORAGE_IDE),
    (0xD553EE3807E09851, &SUB_VISUAL_STUDIO_STORAGE_IDE), // corpus variant
    (fnv1a64(b"conflicts\ndb_info\nfiles\nobsoletes\npackages\nprovides\nrequires"), &SUB_RPM_REPO_METADATA),
    (fnv1a64(b"db_info\nfilelist\npackages"), &SUB_RPM_REPO_METADATA),
    (fnv1a64(b"_sqlitedatabaseproperties\nincoming_message\noutgoing_message"), &SUB_APPLE_APS_DB),
    (fnv1a64(b"rootpixels\nstoreinfo"), &SUB_APPLE_IPHOTO_ROOTPIXELS),
    (fnv1a64(b"cddb\nuits"), &SUB_APPLE_ITUNES_EXTRAS),
    (0xAD7E3D19EBFD1E4D, &SUB_SUPERANTISPYWARE_DB), // corpus variant
    (fnv1a64(b"hits2\nproperties"), &SUB_GOOGLE_ANALYTICS_V4),
    (fnv1a64(b"filterattributetable\nfilternametable\nfiltertable\nfoldertable\nnamespacetable\nsettingstable"), &SUB_QT_HELP_COLLECTION),
    (fnv1a64(b"profiles\nprofiletable"), &SUB_TANGO_ANDROID),
    (0xA4EC888AE5601A47, &SUB_PAESSLER_PRTG), // corpus variant
    (0xD81254624B772135, &SUB_XKLB_MEDIA), // corpus variant
    (fnv1a64(b"diagram_info\ndiagrams\ninfo\nitems\nstate\ntree_nodes"), &SUB_DRAKON_DIAGRAM),
    (fnv1a64(b"_checkpoints\n_initialconditions\n_messages\n_simulations\n_units\nreport"), &SUB_APSIM_DB),
    (fnv1a64(b"design\nprojects\nresources\nslides"), &SUB_ACTIVEPRESENTER),
    (fnv1a64(b"metadata\ntiles"), &SUB_MBTILES_SCHEMA),
    (fnv1a64(b"metadata\ntiles_data\ntiles_shallow"), &SUB_MBTILES_SCHEMA),
    (0x76C7FB40D68CF75B, &SUB_MBTILES_SCHEMA), // corpus variant
    (fnv1a64(b"table_keys\ntable_values"), &SUB_FAR_MANAGER_CONFIG),
    (fnv1a64(b"ga_events\nga_progression\nga_session\nga_state"), &SUB_GAMEANALYTICS_CACHE),
    (0xCF52ABFE92AD4559, &SUB_SKYPE_CONFIG_DB), // corpus variant
    (fnv1a64(b"appschemaversion\nbupdate\ndbmeta\ninstall\nitemkeys"), &SUB_SKYPE_CONFIG_DB),
    (fnv1a64(b"plotmeallowed\nplotmedenied\nplotmemetadata\nplotmeplots"), &SUB_MINECRAFT_PLOTME),
    (fnv1a64(b"lwc_history\nlwc_internal\nlwc_protections"), &SUB_MINECRAFT_LWC),
    (fnv1a64(b"raw\nsnapshots"), &SUB_BINARY_NINJA),
]);

pub(super) fn match_exact_s1_hash(s1_hash: u64, enc: TextEncoding) -> Option<&'static Subformat> {
    if s1_hash == const { fnv1a64(b"db_version\nmeta\nrecent_play") } {
        return matches!(enc, TextEncoding::Utf16Be).then_some(&SUB_EMBEDDED_RECENT_PLAY);
    }
    S1_EXACT.binary_search_by_key(&s1_hash, |&(h, _)| h).ok().map(|i| S1_EXACT[i].1)
}

// ============================================================================
// Tier 2B: Sorted-span anchor-table matching
// ============================================================================

pub(super) fn match_anchor_tables(
    arena: &[u8], spans: &[(u16, u16)], enc: TextEncoding,
) -> Option<&'static Subformat> {
    let has = |needle: &[u8]| -> bool {
        spans.binary_search_by(|&(s, e)| arena[s as usize..e as usize].cmp(needle)).is_ok()
    };

    if has(b"gpkg_contents") && (has(b"gpkg_spatial_ref_sys") || has(b"gpkg_geometry_columns")) {
        return Some(&SUB_GEOPACKAGE_SCHEMA);
    }
    if has(b"geometry_columns") && has(b"spatial_ref_sys") {
        return Some(&SUB_SPATIALITE);
    }
    if has(b"geodetic_crs") && has(b"projected_crs") && has(b"prime_meridian") {
        return Some(&SUB_OSGEO_PROJ);
    }
    if has(b"gdb_columnregistry") && has(b"gdb_itemrelationships") {
        return Some(&SUB_ESRI_ST_GEOMETRY);
    }
    if has(b"be_local") && has(b"be_prop") {
        return Some(&SUB_BENTLEY_BESQLITE);
    }
    if has(b"fdo_master") && has(b"schema") {
        return Some(&SUB_AUTOCAD_FDO);
    }
    if has(b"tblantennamodels") && has(b"tblcodedefs") {
        return Some(&SUB_TOPCON_SURVEY_JOB);
    }
    if has(b"cameras") && has(b"keypoints") && has(b"two_view_geometries") {
        return Some(&SUB_COLMAP_DB);
    }
    if has(b"objecttodatadependencies") && has(b"projectinfo") {
        return Some(&SUB_TWINMOTION_PROJECT);
    }
    if has(b"objecttodatadependencies") && has(b"libraryiteminfo") {
        return Some(&SUB_TWINMOTION_ITEM);
    }
    if has(b"moz_places") || (has(b"moz_bookmarks") && has(b"moz_historyvisits")) {
        return Some(&SUB_FIREFOX_PLACES);
    }
    if has(b"moz_cookies") {
        return Some(&SUB_FIREFOX_COOKIES);
    }
    if has(b"moz_formhistory") {
        return Some(&SUB_FIREFOX_FORM_HISTORY);
    }
    if has(b"moz_perms") || has(b"moz_hosts") {
        return Some(&SUB_FIREFOX_PERMISSIONS);
    }
    if has(b"moz_icons") && has(b"moz_pages_w_icons") {
        return Some(&SUB_FIREFOX_FAVICONS);
    }
    if has(b"moz_logins") && has(b"moz_disabledhosts") {
        return Some(&SUB_FIREFOX_SIGNONS);
    }
    if has(b"moz_downloads") {
        return Some(&SUB_FIREFOX_DOWNLOADS);
    }
    if has(b"addon") && has(b"addon_locale") && has(b"locale") && has(b"targetapplication") {
        return Some(&SUB_FIREFOX_EXTENSIONS);
    }
    if has(b"addon") && has(b"developer") && has(b"screenshot") {
        return Some(&SUB_FIREFOX_ADDONS);
    }
    if has(b"daily_counters") && has(b"daily_discrete_numeric") {
        return Some(&SUB_FIREFOX_HEALTH_REPORT);
    }
    if has(b"object_data") && has(b"object_store") {
        return Some(&SUB_FIREFOX_INDEXEDDB);
    }
    if has(b"nssprivate") {
        return Some(&SUB_MOZILLA_NSS_KEY4);
    }
    if has(b"nsspublic") {
        return Some(&SUB_MOZILLA_NSS_CERT9);
    }
    if has(b"attributedefinitions") && has(b"conversationstext") {
        return Some(&SUB_THUNDERBIRD_GLOBAL_MSGS);
    }
    if has(b"urls")
        && has(b"visits")
        && (has(b"keyword_search_terms") || has(b"downloads") || has(b"segments"))
    {
        return Some(&SUB_CHROMIUM_HISTORY);
    }
    if has(b"logins")
        && has(b"meta")
        && (has(b"ie7_logins") || has(b"stats") || has(b"insecure_credentials"))
    {
        return Some(&SUB_CHROMIUM_LOGIN_DATA);
    }
    if has(b"autofill") && has(b"meta") {
        return Some(&SUB_CHROMIUM_WEB_DATA);
    }
    if has(b"cookies") && has(b"meta") {
        return Some(&SUB_CHROMIUM_COOKIES);
    }
    if has(b"favicons") && has(b"icon_mapping") && (has(b"favicon_bitmaps") || has(b"meta")) {
        return Some(&SUB_CHROMIUM_FAVICONS);
    }
    if has(b"thumbnails") && has(b"meta") {
        return Some(&SUB_CHROMIUM_TOP_SITES);
    }
    if has(b"evictioninfotable") && has(b"origininfotable") {
        return Some(&SUB_CHROMIUM_QUOTA_MANAGER);
    }
    if has(b"omni_box_shortcuts") {
        return Some(&SUB_CHROMIUM_SHORTCUTS);
    }
    if has(b"network_action_predictor") {
        return Some(&SUB_CHROMIUM_NET_PREDICTOR);
    }
    if has(b"nel_policies") {
        return Some(&SUB_CHROMIUM_NEL);
    }
    if has(b"trust_tokens_issuer_config") {
        return Some(&SUB_CHROMIUM_TRUST_TOKENS);
    }
    if has(b"origin_bound_certs") {
        return Some(&SUB_CHROMIUM_ORIGIN_CERTS);
    }
    if has(b"bounces") && has(b"meta") {
        return Some(&SUB_CHROMIUM_DIPS);
    }
    if has(b"browser_context_sets_version") && has(b"browser_context_sites_to_clear") {
        return Some(&SUB_CHROMIUM_FPS);
    }
    if has(b"sources") && has(b"rate_limits") && (has(b"reports") || has(b"dedup_keys")) {
        return Some(&SUB_CHROMIUM_ATTRIBUTION);
    }
    if has(b"interest_groups") && has(b"join_history") && has(b"bid_history") {
        return Some(&SUB_CHROMIUM_FLEDGE);
    }
    if has(b"values_mapping") && has(b"per_origin_mapping") && has(b"budget_mapping") {
        return Some(&SUB_CHROMIUM_SHARED_STORAGE);
    }
    if has(b"browsing_topics_api_usages") {
        return Some(&SUB_CHROMIUM_TOPICS);
    }
    if has(b"passages") && has(b"embeddings") && has(b"meta") {
        return Some(&SUB_CHROMIUM_HISTORY_EMBEDDINGS);
    }
    if has(b"saves") && has(b"blobs") && has(b"sync_metadata") {
        return Some(&SUB_CHROMIUM_POWER_BOOKMARKS);
    }
    if has(b"indexed_db_metadata") && has(b"object_stores") && has(b"overflow_blob_chunks") {
        return Some(&SUB_CHROMIUM_INDEXEDDB);
    }
    if has(b"eq_classes") && has(b"eq_class_members") {
        return Some(&SUB_CHROMIUM_AFFILIATION);
    }
    if has(b"activitylog_compressed") && has(b"string_ids") && has(b"url_ids") {
        return Some(&SUB_CHROMIUM_EXT_ACTIVITY);
    }
    if has(b"load_statistics") && has(b"redirect_statistics") {
        return Some(&SUB_OPERA_LOAD_STATS);
    }
    if has(b"history_items")
        && has(b"history_visits")
        && (has(b"history_tombstones") || has(b"history_client_versions"))
    {
        return Some(&SUB_SAFARI_HISTORY);
    }
    if has(b"icondatabaseinfo") && has(b"pageurl") {
        return Some(&SUB_SAFARI_WEBPAGE_ICONS);
    }
    if has(b"__webkitdatabaseinfotable__") {
        return Some(&SUB_APPLE_WEBKIT_DB);
    }
    if (has(b"chat_message_join") && has(b"message_attachment_join"))
        || (has(b"msg_group") && has(b"msg_pieces"))
        || (has(b"chat")
            && has(b"chat_handle_join")
            && has(b"chat_message_join")
            && has(b"handle")
            && has(b"message"))
    {
        return Some(&SUB_APPLE_IMESSAGE);
    }
    if has(b"abperson") && has(b"abmultivalue") {
        return Some(&SUB_APPLE_ADDRESSBOOK);
    }
    if has(b"calendaritem") && has(b"calendar") && has(b"location") {
        return Some(&SUB_APPLE_CALENDAR);
    }
    if has(b"addresses")
        && has(b"attachments")
        && has(b"mailboxes")
        && (has(b"duplicates_unread_count") || has(b"ews_folders"))
    {
        return Some(&SUB_APPLE_MAIL_ENVELOPE);
    }
    if has(b"cfurl_cache_response") && has(b"cfurl_cache_blob_data") {
        return Some(&SUB_APPLE_CFURLCACHE);
    }
    if has(b"access") && has(b"access_overrides") && (has(b"active_policy") || has(b"policies")) {
        return Some(&SUB_APPLE_TCC);
    }
    if has(b"lsquarantineevent") {
        return Some(&SUB_APPLE_QUARANTINE);
    }
    if (has(b"dbinfo") && has(b"delivered") && has(b"displayed") && has(b"snoozed"))
        || ((has(b"app_info") || has(b"app"))
            && (has(b"notifications")
                || has(b"presented_alerts")
                || has(b"delivered")
                || has(b"displayed"))
            && has(b"record"))
    {
        return Some(&SUB_APPLE_NOTIF_CENTER);
    }
    if has(b"files") && has(b"generations") && has(b"storage") {
        return Some(&SUB_APPLE_DOC_REVISIONS);
    }
    if (has(b"quantity_samples")
        && has(b"workouts")
        && (has(b"activity_caches") || has(b"key_value_secure") || has(b"clinical_accounts")))
        || (has(b"workout_sessions") && has(b"source_devices") && has(b"logical_sources"))
        || (has(b"alarm_events") && has(b"datatype_source_order") && has(b"cloud_sync_stores"))
    {
        return Some(&SUB_APPLE_HEALTHKIT);
    }
    if spans.iter().any(|&(s, e)| {
        let t = &arena[s as usize..e as usize];
        t.starts_with(b"placcountingoperator_")
            || t.starts_with(b"plbatteryagent_")
            || t.starts_with(b"plprocessmonitoragent_")
            || t.starts_with(b"plapplicationagent_")
    }) {
        return Some(&SUB_APPLE_IOS_POWERLOG);
    }
    if (has(b"array_virtualreader") && has(b"ridlist_virtualreader"))
        || has(b"rkalbumchange")
        || has(b"rkdetectedface")
    {
        return Some(&SUB_APPLE_IPHOTO_LIB);
    }
    if has(b"deletedfacepreview") && has(b"facepreview") {
        return Some(&SUB_APPLE_PHOTOS_PREVIEW);
    }
    if has(b"zcallrecord") && has(b"zcalldbproperties") {
        return Some(&SUB_APPLE_CALL_HISTORY);
    }
    if has(b"zwaaxolotlidentity") && has(b"zwaaxolotlsession") {
        return Some(&SUB_WHATSAPP_AXOLOTL);
    }
    if has(b"zkikmessage") && has(b"zkikchat") && has(b"zkikuser") {
        return Some(&SUB_IOS_KIK_MESSENGER);
    }
    if has(b"zimochatmsg") && has(b"zimocontact") {
        return Some(&SUB_IOS_IMO_HD);
    }
    if has(b"zicnotedata") && has(b"ziccloudsyncingobject") {
        return Some(&SUB_APPLE_NOTES_MODERN);
    }
    if has(b"znotebody") && (has(b"zofflineaction") || (has(b"znote") && has(b"zfolder"))) {
        return Some(&SUB_APPLE_NOTES_LEGACY);
    }
    if (has(b"zcontextualkeypath") && has(b"zstructuredmetadata"))
        || (has(b"zobject") && has(b"zsource") && has(b"zstructuredmetadata"))
    {
        return Some(&SUB_APPLE_KNOWLEDGEC);
    }
    if has(b"zcredentialitem")
        && (has(b"zaccountproperty") || (has(b"zaccount") && has(b"zaccounttype")))
    {
        return Some(&SUB_APPLE_ACCOUNTS3);
    }
    if (has(b"zblueprint") && has(b"zblueprintconfiguration"))
        || (has(b"zusageblock") && has(b"zusagetimeditem"))
        || has(b"zrmcloudactivation")
    {
        return Some(&SUB_APPLE_SCREENTIME);
    }
    if has(b"znetworkattachment")
        && (has(b"zliverouteperf") || (has(b"zliveusage") && has(b"zprocess")))
    {
        return Some(&SUB_APPLE_NETUSAGE);
    }
    if has(b"zliveusage") && has(b"zprocess") {
        return Some(&SUB_APPLE_DATAUSAGE);
    }
    if has(b"zcatalogroot") && has(b"zcollectionmd") {
        return Some(&SUB_APPLE_FCP_EVENT);
    }
    if has(b"workspec") && has(b"worktag") && has(b"workname") {
        return Some(&SUB_ANDROID_WORKMANAGER);
    }
    if has(b"echoapplaunchmetricsevents")
        || (has(b"pecanconversationthreadevents") && has(b"livetranslatechipevents"))
        || (has(b"safecommsentities") && has(b"room_master_table"))
    {
        return Some(&SUB_ANDROID_SIMPLESTORAGE);
    }
    if has(b"app_usage_periods") && has(b"app_usage_period_time_blocks") && has(b"component_events")
    {
        return Some(&SUB_ANDROID_DIGITAL_WELLBEING);
    }
    if has(b"beacon") && has(b"device") && has(b"feedback") && has(b"notification") && has(b"scan")
    {
        return Some(&SUB_ANDROID_AIRGUARD);
    }
    if has(b"files_master_table")
        && has(b"files_metadata_table")
        && has(b"files_classification_table")
    {
        return Some(&SUB_FILES_BY_GOOGLE);
    }
    if has(b"battery_event") && has(b"charging_places") {
        return Some(&SUB_ANDROID_TURBO_BATTERY);
    }
    if has(b"raw_events") && has(b"raw_events_metadata") && has(b"event_filters") {
        return Some(&SUB_FIREBASE_APP_MEASUREMENT);
    }
    if (has(b"agg_exceptions") && has(b"contacts") && has(b"calls"))
        || (has(b"contacts") && has(b"data") && has(b"mimetypes") && has(b"raw_contacts"))
    {
        return Some(&SUB_ANDROID_CONTACTS);
    }
    if has(b"canonical_addresses") && has(b"pdu") && has(b"sms") {
        return Some(&SUB_ANDROID_MMSSMS);
    }
    if has(b"carriers") && has(b"siminfo") {
        return Some(&SUB_ANDROID_TELEPHONY);
    }
    if has(b"downloads") && has(b"request_headers") {
        return Some(&SUB_ANDROID_DOWNLOADS);
    }
    if has(b"attendees") && has(b"calendaralerts") && has(b"calendars") {
        return Some(&SUB_ANDROID_CALENDAR);
    }
    if has(b"bluetooth_devices") && has(b"bookmarks") && has(b"secure") && has(b"system") {
        return Some(&SUB_ANDROID_SETTINGS);
    }
    if has(b"accounts") && has(b"authtokens") && has(b"grants") {
        return Some(&SUB_ANDROID_ACCOUNTS);
    }
    if has(b"formdata") && has(b"formurl") && has(b"httpauth") {
        return Some(&SUB_ANDROID_WEBVIEW_CREDS);
    }
    if has(b"blobentry") && has(b"keyentry") && has(b"keyparameter") {
        return Some(&SUB_ANDROID_KEYSTORE);
    }
    if has(b"album_art") && has(b"audio_playlists_map") && has(b"files") {
        return Some(&SUB_ANDROID_MEDIA);
    }
    if has(b"channels") && has(b"programs") && has(b"watched_programs") {
        return Some(&SUB_ANDROID_TV);
    }
    if has(b"activity") && has(b"activityoperation") {
        return Some(&SUB_WINDOWS_TIMELINE);
    }
    if has(b"events_persisted") && (has(b"provider_groups") || has(b"producers")) {
        return Some(&SUB_WINDOWS_EVENTTRANSCRIPT);
    }
    if has(b"handlerassets") && has(b"notificationhandler") && has(b"wnspushchannel") {
        return Some(&SUB_WINDOWS_WPN);
    }
    if (has(b"application") && (has(b"appexecutionalias") || has(b"applicationfamilypolicy")))
        || (has(b"appxmanifest") && has(b"contentgroup") && has(b"packagesourceuri"))
    {
        return Some(&SUB_WINDOWS_STATEREPOSITORY);
    }
    if has(b"algorithms") && has(b"appstoskus") && has(b"blocksource") {
        return Some(&SUB_OFFICE_C2R);
    }
    if has(b"actionrecords") && has(b"completedupdates") {
        return Some(&SUB_WINDOWS_UPDATE_STORE);
    }
    if has(b"asimovevents") {
        return Some(&SUB_WINDOWS_ASIMOV);
    }
    if has(b"filescannercache") && has(b"filesystementity") && has(b"providerentity") {
        return Some(&SUB_VS_SLNX_INDEX);
    }
    if has(b"assoc_spans") && has(b"base_class_parents") && has(b"code_items") {
        return Some(&SUB_VS_CPP_BROWSE);
    }
    if has(b"actual_node") && has(b"nodes") && has(b"wcroot") {
        return Some(&SUB_SVN_WC);
    }
    if has(b"blob") && has(b"delta") && has(b"rcvfrom") {
        return Some(&SUB_FOSSIL_REPO);
    }
    if has(b"vfile") && has(b"vmerge") && has(b"vvar") {
        return Some(&SUB_FOSSIL_CHECKOUT);
    }
    if has(b"revision_ancestry") && has(b"revision_certs") && has(b"rosters") {
        return Some(&SUB_MONOTONE_REPO);
    }
    if has(b"analysis_cache") && has(b"file_section") {
        return Some(&SUB_BINARY_NINJA);
    }
    if has(b"metadata")
        && has(b"file")
        && has(b"function")
        && has(b"basicblock")
        && has(b"instruction")
    {
        return Some(&SUB_BINDIFF_DB);
    }
    if has(b"functions")
        && has(b"basic_blocks")
        && has(b"bb_instructions")
        && has(b"function_bblocks")
    {
        return Some(&SUB_DIAPHORA_DB);
    }
    if (has(b"ida_info") || has(b"ida_config"))
        && has(b"funcs")
        && has(b"segments")
        && (has(b"xrefs")
            || has(b"netnode_kv")
            || has(b"fchunks")
            || has(b"function_chunks")
            || has(b"instructions"))
    {
        return Some(&SUB_IDASQL_EXPORT);
    }
    if has(b"funcs")
        && has(b"blocks")
        && (has(b"pcode_ops")
            || has(b"pcode_varnodes")
            || (has(b"decomp_lvars") && has(b"decomp_tokens"))
            || (has(b"memory_blocks") && has(b"analysis_passes")))
    {
        return Some(&SUB_GHIDRASQL_EXPORT);
    }
    if has(b"funcs")
        && has(b"blocks")
        && has(b"cfg_edges")
        && (has(b"mlil")
            || has(b"mlil_operands")
            || has(b"hlil_vars")
            || (has(b"byte_search") && has(b"binary")))
    {
        return Some(&SUB_BNSQL_EXPORT);
    }
    if has(b"compilands")
        && has(b"udts")
        && has(b"udt_records")
        && (has(b"udt_fields")
            || has(b"udt_methods")
            || has(b"enum_records")
            || has(b"line_numbers"))
    {
        return Some(&SUB_PDBSQL_EXPORT);
    }
    if has(b"symbol_hashes") && has(b"source_libs") && has(b"hash_types") {
        return Some(&SUB_FLARE_SHELLCODE_HASHES);
    }
    if has(b"info") && has(b"lib") && has(b"bbl") && has(b"ins") && has(b"mem") && has(b"thread") {
        return Some(&SUB_SIDECHANNELMARVELS_TRACER);
    }
    if has(b"element")
        && has(b"element_component")
        && has(b"edge")
        && has(b"node")
        && has(b"symbol")
        && has(b"source_location")
        && has(b"occurrence")
    {
        return Some(&SUB_SOURCETRAIL_DB);
    }
    if has(b"information")
        && has(b"objects")
        && has(b"knowledgebases")
        && has(b"cfgs")
        && has(b"functions")
        && (has(b"callgraphs") || has(b"structured_code") || has(b"decompilation_caches"))
    {
        return Some(&SUB_ANGR_DB);
    }
    if has(b"steps")
        && has(b"trajectory_meta")
        && (has(b"trajectory_metadata_blob") || has(b"gen_metadata") || has(b"executor_metadata"))
    {
        return Some(&SUB_ANTIGRAVITY_CLI_SESSION);
    }
    if has(b"session")
        && has(b"message")
        && has(b"part")
        && has(b"project")
        && (has(b"todo") || has(b"session_share") || has(b"permission"))
    {
        return Some(&SUB_OPENCODE_SESSION);
    }
    if has(b"contentsfiltertable") && has(b"filedatatable") && has(b"namespacetable") {
        return Some(&SUB_QT_COMPRESSED_HELP);
    }
    if has(b"filterattributetable")
        && has(b"filternametable")
        && has(b"filtertable")
        && has(b"foldertable")
        && has(b"namespacetable")
        && has(b"settingstable")
    {
        return Some(&SUB_QT_HELP_COLLECTION);
    }
    if has(b"s3api_per_key_metadata") && has(b"s3item_history") {
        return Some(&SUB_INTERNET_ARCHIVE_META);
    }
    if has(b"validpaths") && has(b"refs") && has(b"derivationoutputs") {
        return Some(&SUB_NIX_STORE);
    }
    if has(b"binarycaches") && has(b"nars") && has(b"realisations") {
        return Some(&SUB_NIX_BINARY_CACHE);
    }
    if has(b"buildids10_buildids") && has(b"buildids10_fileparts") {
        return Some(&SUB_DEBUGINFOD_DB);
    }
    if has(b"selected_events") && has(b"comm_threads") && has(b"dsos") {
        return Some(&SUB_LINUX_PERF_DB);
    }
    if has(b"ultimately_trusted_keys") && has(b"bindings") && has(b"signatures") {
        return Some(&SUB_GNUPG_TOFU);
    }
    if has(b"pubkey") && has(b"fingerprint") && has(b"userid") && (has(b"ublob") || has(b"issuer"))
    {
        return Some(&SUB_GNUPG_KEYBOX);
    }
    if has(b"master") && has(b"caches") && has(b"credentials") {
        return Some(&SUB_HEIMDAL_KRB5);
    }
    if has(b"test_programs") && has(b"test_cases") && has(b"test_results") {
        return Some(&SUB_KYUA_RESULTS);
    }
    if has(b"mandb") && has(b"mandb_meta") && has(b"mandb_links") {
        return Some(&SUB_MAKEMANDB);
    }
    if has(b"mpages") && has(b"mlinks") {
        return Some(&SUB_MANDOC_DB);
    }
    if has(b"nbsignatures") {
        return Some(&SUB_JUPYTER_NBSIG);
    }
    if has(b"sessions") && has(b"history") && has(b"output_history") {
        return Some(&SUB_IPYTHON_HISTORY);
    }
    if has(b"tsk_db_info") && has(b"tsk_objects") && has(b"tsk_image_info") {
        return Some(&SUB_AUTOPSY_TSK);
    }
    if (has(b"winevtrc_eventlog_provider")
        && (has(b"winevtrc_message_string")
            || (has(b"winevtrc_message_file") && has(b"winevtrc_message_table"))))
        || (has(b"event_log_providers") && has(b"message_files") && has(b"message_tables"))
    {
        return Some(&SUB_PLASO_WINEVT_RC);
    }
    if has(b"event_data")
        && has(b"metadata")
        && (has(b"session_start")
            || has(b"event_tag")
            || (has(b"event_source") && has(b"parser_count")))
    {
        return Some(&SUB_PLASO_STORAGE);
    }
    if has(b"alerts") && has(b"datasources") && has(b"devices") && has(b"kismet") && has(b"packets")
    {
        return Some(&SUB_KISMET_CAPTURE);
    }
    if has(b"dashboard") && has(b"data_source") && has(b"org_user") {
        return Some(&SUB_GRAFANA_DB);
    }
    if has(b"states") && has(b"state_attributes") && has(b"event_data") {
        return Some(&SUB_HOME_ASSISTANT_DB);
    }
    if has(b"dag") && has(b"dag_run") && has(b"task_instance") && has(b"xcom") {
        return Some(&SUB_AIRFLOW_DB);
    }
    if has(b"fail2bandb") && has(b"jails") && has(b"bans") {
        return Some(&SUB_FAIL2BAN_DB);
    }
    if has(b"sys_osinfo") && has(b"sys_hwinfo") && has(b"sys_programs") {
        return Some(&SUB_WAZUH_INVENTORY);
    }
    if has(b"tensors") && has(b"tensorstrings") && has(b"runs") && has(b"experiments") {
        return Some(&SUB_TENSORBOARD_DB);
    }
    if has(b"experiments") && has(b"runs") && has(b"latest_metrics") && has(b"params") {
        return Some(&SUB_MLFLOW_DB);
    }
    if has(b"studies") && has(b"trials") && has(b"trial_params") && has(b"trial_values") {
        return Some(&SUB_OPTUNA_DB);
    }
    if has(b"full_llm_cache") || has(b"full_md5_llm_cache") {
        return Some(&SUB_LANGCHAIN_CACHE);
    }
    if has(b"acquire_write") && has(b"embedding_fulltext_search") && has(b"tenants") {
        return Some(&SUB_CHROMADB);
    }
    if (has(b"taginventory_table") && has(b"coral_sqlite_fk"))
        || (has(b"payload")
            && has(b"iov")
            && has(b"tag")
            && has(b"global_tag")
            && has(b"global_tag_map"))
    {
        return Some(&SUB_CERN_CMS_CONDDB);
    }
    if has(b"actor") && has(b"interpretation") && has(b"manifestation") {
        return Some(&SUB_GNOME_ZEITGEIST);
    }
    if has(b"adobe_imagedevelopsettings") && has(b"aglibraryfile") {
        return Some(&SUB_ADOBE_LIGHTROOM);
    }
    if has(b"adobe_variables") && has(b"filespecsneedingmetadata") {
        return Some(&SUB_ADOBE_LIGHTROOM_TEMP);
    }
    if has(b"applet_registration_info") && has(b"package_installation_info") {
        return Some(&SUB_ADOBE_CC_PIM);
    }
    if has(b"collection_data") && has(b"pcd_meta") && has(b"ribs_collection") {
        return Some(&SUB_ADOBE_CC_PCD_MASTER);
    }
    if has(b"payloaddata") && has(b"payloads") && has(b"suitepayloads") && has(b"suites") {
        return Some(&SUB_ADOBE_MEDIA_DB);
    }
    if has(b"resource_group_nodes") && has(b"resource_request_operations") {
        return Some(&SUB_ADOBE_ACROBAT_SYNC);
    }
    if has(b"controlmessages") && has(b"ipmmessage") {
        return Some(&SUB_ADOBE_READER_MSGS);
    }
    if has(b"canvaspreview") && has(b"layerthumbnail") && has(b"mipmap") {
        return Some(&SUB_CLIP_STUDIO_PAINT);
    }
    if has(b"maplecode") && has(b"workbookmodel") {
        return Some(&SUB_MAPLE_WORKBOOK);
    }
    if has(b"billsdeposits") && has(b"budgetsplittransactions") {
        return Some(&SUB_MONEY_MANAGER_EX);
    }
    if (has(b"books_authors_link") && has(b"books_tags_link"))
        || (has(b"annotations_dirtied") && has(b"annotations_fts"))
    {
        return Some(&SUB_CALIBRE_LIBRARY);
    }
    if has(b"cardmodels") && has(b"deckvars") {
        return Some(&SUB_ANKI_1_DECK);
    }
    if has(b"film_rolls") && has(b"images") && has(b"history") {
        return Some(&SUB_DARKTABLE_LIB);
    }
    if has(b"style_items") && has(b"styles") && has(b"presets") {
        return Some(&SUB_DARKTABLE_DATA);
    }
    if has(b"albumroots") && has(b"albums") && has(b"imagetags") {
        return Some(&SUB_DIGIKAM_DB);
    }
    if has(b"library_sections") && has(b"metadata_items") && has(b"media_parts") {
        return Some(&SUB_PLEX_LIBRARY);
    }
    if (has(b"typedbaseitems") || has(b"baseitems")) && has(b"ancestorids") && has(b"itemvalues") {
        return Some(&SUB_JELLYFIN_LIBRARY);
    }
    if (has(b"actor_link") && has(b"director_link") && has(b"movielinktvshow"))
        || (has(b"movie")
            && has(b"episode")
            && has(b"tvshow")
            && has(b"streamdetails")
            && has(b"movielinktvshow"))
    {
        return Some(&SUB_KODI_VIDEOS);
    }
    if has(b"conversations") && has(b"messages") && has(b"unprocessed") && has(b"identitykeys") {
        return Some(&SUB_SIGNAL_DESKTOP);
    }
    if has(b"identities") && has(b"prekeys") && has(b"sender_keys") && has(b"signed_prekeys") {
        return Some(&SUB_WHATSAPP_AXOLOTL);
    }
    if has(b"olm_sessions") && has(b"inbound_group_sessions") && has(b"tracked_users") {
        return Some(&SUB_MATRIX_RUST_SDK);
    }
    if has(b"appschemaversion") && has(b"callmembers") && has(b"chatmembers") {
        return Some(&SUB_SKYPE_MAIN_DB);
    }
    if (has(b"chat") && has(b"message") && has(b"message_media"))
        || (has(b"chat_list")
            && has(b"messages")
            && (has(b"media_refs") || has(b"message_thumbnails") || has(b"receipts")))
    {
        return Some(&SUB_WHATSAPP_MSGSTORE);
    }
    if has(b"wa_contacts")
        && (has(b"wa_contact_capabilities") || has(b"wa_vnames") || has(b"wa_biz_profiles"))
    {
        return Some(&SUB_WHATSAPP_CONTACTS);
    }
    if has(b"conversations")
        && has(b"conversation_participants")
        && has(b"messages")
        && (has(b"mms_notification_inds") || has(b"sticker_albums") || has(b"merged_contacts"))
    {
        return Some(&SUB_GOOGLE_HANGOUTS);
    }
    if has(b"burners")
        && has(b"connections")
        && has(b"contacts")
        && has(b"messages")
        && has(b"subscriptions")
    {
        return Some(&SUB_ANDROID_BURNER);
    }
    if has(b"conversations")
        && has(b"games")
        && has(b"likes")
        && has(b"messages")
        && has(b"profiles")
        && has(b"receipts")
        && has(b"sms")
    {
        return Some(&SUB_TANGO_ANDROID);
    }
    if has(b"statuses")
        && has(b"status_groups")
        && has(b"timeline")
        && has(b"users")
        && (has(b"moments_guide") || has(b"user_groups") || has(b"business_profiles"))
    {
        return Some(&SUB_ANDROID_TWITTER);
    }
    if has(b"statuses")
        && has(b"statusesshadow")
        && has(b"users")
        && has(b"usersshadow")
        && (has(b"myretweets") || has(b"listsshadow"))
    {
        return Some(&SUB_IOS_TWITTER);
    }
    if has(b"vibernumbers") && has(b"phonebookcontact") && has(b"phonebookdata") && has(b"calls") {
        return Some(&SUB_ANDROID_VIBER);
    }
    if has(b"inbox_metadata")
        && has(b"messages")
        && has(b"mutations")
        && has(b"quick_reply")
        && has(b"thread_client_state")
        && has(b"threads")
    {
        return Some(&SUB_IOS_INSTAGRAM_DIRECT);
    }
    if has(b"cloud_entry")
        && has(b"local_entry")
        && (has(b"overlay_status") || (has(b"cloud_relations") && has(b"local_relations")))
    {
        return Some(&SUB_GOOGLE_DRIVE_SNAPSHOT);
    }
    if has(b"fuzzy_data") && has(b"date_attributes") && has(b"picklist_values") {
        return Some(&SUB_SDL_TRADOS);
    }
    if has(b"diagram") && has(b"diagram_element") && has(b"project_info") {
        return Some(&SUB_VISUAL_PARADIGM);
    }
    if has(b"appcodes") && has(b"computercodes") && has(b"eventlog") {
        return Some(&SUB_ONE_C_EVENTLOG);
    }
    if has(b"postponed_pkg_operations") && has(b"registry_meta") {
        return Some(&SUB_CORSAIR_ICUE);
    }
    if has(b"items") && has(b"texts") && (has(b"xsett") || has(b"xremoved")) {
        return Some(&SUB_QUICK_MACROS_2);
    }
    if has(b"co_block") && has(b"co_chat") && has(b"co_container") {
        return Some(&SUB_MINECRAFT_COREPROTECT);
    }
    if has(b"audio_manuals") && has(b"editions_manuals") {
        return Some(&SUB_DENON_MARANTZ_DMU);
    }
    if has(b"album_artwork") && has(b"genre") && has(b"audio") {
        return Some(&SUB_EMBEDDED_MEDIA_LIB);
    }
    if matches!(enc, TextEncoding::Utf16Le | TextEncoding::Utf16Be) && has(b"cachedplugins") {
        return Some(&SUB_DAW_VST_CACHE);
    }

    // Generic framework catch-alls last so they never shadow specific apps using CoreData or Room.
    if has(b"z_metadata") && has(b"z_primarykey") {
        return Some(&SUB_APPLE_COREDATA);
    }
    if has(b"room_master_table") {
        return Some(&SUB_ANDROID_ROOM);
    }

    None
}
