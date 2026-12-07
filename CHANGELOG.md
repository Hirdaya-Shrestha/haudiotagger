## 3.2.1-dev.1

### Bug Fixes

- **MP4:** stale `trak.udta` tags no longer override `moov.udta` tags on read — `Tag::get` now returns the authoritative `moov.udta` values (fixes lofty-rs#816)

### Dependencies

- `lofty` temporarily points at the patched fork (`fix/816-trak-udta-overrides-moov`) until an official release containing the fix is published

### Tests

- Rust and Dart regression tests for the trak.udta override (stale, swapped, and no-trak control fixtures), plus an MP4 write round-trip check

## 3.2.0

### Migration
- `material_ui` package used in example.

## 3.1.0

### Features

- `Haudiotagger.contains(haystack, clip)` for clip lookup: scores how much of a short excerpt is inside a longer recording (`1.0` present, `0.0` absent), via the installed fingerprint backend. Requires `haudiotagger_interface ^0.3.0`

## 3.0.0

### Bug Fixes

- **Breaking:** no longer re-exports `CancellationToken` from `haudiotagger_interface`, so importing `haudiotagger` and `haudiotagger_fingerprint` together no longer collides with `ambiguous_import`. The token parameter on `fingerprint`/`fingerprintFromBytes` is unaffected — create tokens via `haudiotagger_fingerprint` as before, and import the interface package directly only if you need to name the type

## 2.2.1

### Features

- `Haudiotagger.fingerprint` and `fingerprintFromBytes` accept an optional `CancellationToken` for aborting long scans (re-exported from the interface package)

### Dependencies

- `haudiotagger_interface ^0.2.0` for the cancellation token contract

## 2.2.0

### Features

- New `Haudiotagger.fingerprint(path)` / `fingerprintFromBytes(bytes)` / `similarity(a, b)` API for perceptual audio fingerprinting by content
- Registry-backed: calls delegate to `FingerprintRegistry`, provided by the `haudiotagger_fingerprint` package when installed; pure metadata users pay nothing
- New exports: `AudioFingerprint`, `FingerprintBackend`, `FingerprintRegistry`

### Dependencies

- `haudiotagger_fingerprint_interface ^0.1.0` for the fingerprint contract (pure Dart, zero native weight)

## 2.1.0

### Features

- New `readFromUrl` API for reading audio metadata from remote files via HTTP/HTTPS
- Progressive download support for large files on native (only fetch needed ranges via HTTP range requests)
- Block-based cache with LRU eviction for efficient repeated reads
- Format detection from partial downloads (ID3v2, FLAC, OGG, MP4, WAV, AIFF, APE, WavPack)

### Bug Fixes

- Fixed FRB-generated Tag duplicate class issue

### Dependencies

- lofty-rs upgraded to 0.25.4

### Platform Notes

- On web (WASM), `readFromUrl` downloads the full file before parsing metadata

## 2.0.5

### Bug Fixes

- Proper macOS and iOS package files

### Improvements

- Minor improvements

## 2.0.4

### Improvements

- macOS and iOS packages now use remote target binary directly
- Minor improvements

## 2.0.3

### Bug Fixes

- macOS and iOS podspec fix

### Improvements

- Minor improvements

## 2.0.2

### Bug Fixes

- Windows CMAKE symlink error fixed
- macOS and iOS package fix

### Improvements

- Minor improvements

## 2.0.1

### Improvements

- Performance optimizations: eliminated double file reads, reduced allocations in hot paths
- Pipeline rules now mutate tags in place instead of cloning per rule
- Zero-alloc checks for `is_mp3()` and `is_standard_vorbis_key()`
- Single-pass whitespace collapsing in `format_filename()` and pipeline
- Some other minor improvements

## 2.0.0

### Dependencies

- Upgraded lofty from 0.25.1 to 0.25.2 — UFID/ItemKey preservation, Opus panic fix, MP4 offset fix, WAV JUNK padding fix

### Bug Fixes

- Fixed Rust compiler warnings

## 1.3.5

### Improvements

- Minor improvements

### Documentation

- Documentation fixes

## 1.3.4

### Improvements

- Removed unused `collection` dependency from CLI
- Deduplicated `AudioProperties` construction — `build_file_info` now reuses `AudioProperties::from_file`
- Deduplicated primary tag selection — `tag_from_file` and `extract_custom_tags_from_file` now use shared `primary_tag` helper

## 1.3.3

### Features

- **Read single field**: `readField` / `readFieldFromBytes` — read one tag property without loading full metadata
- **Read pictures**: `readPictures`, `readPictureByType` (+ `FromBytes` variants) — read all embedded artwork or a specific picture by `PictureType`

## 1.3.2

### Features

- **Extended metadata**: read and write 60+ extended fields (MusicBrainz, AcoustID, ISRC, mood, etc.)
- New Dart API: `getExtended`, `setExtended`, `updateExtended`, `removeExtended` (+ `FromBytes` variants)
- New data types: `ExtendedTag`, `ExtendedChanges`

## 1.3.1

### Features

- **Chapter support**: read and write ID3v2 CHAP frames for MP3 files
- New Dart API: `getChapters`, `setChapters`, `getChaptersFromBytes`, `setChaptersFromBytes`
- Handles both ID3v2.3 (big-endian) and ID3v2.4 (syncsafe) frame sizes
- Overwrites existing chapters cleanly (strips old CHAP/CTOC before writing)

## 1.3.0

### Improvements

- Native binary optimizations: LTO, strip, codegen-units=1, panic=abort
- Binary size reduced to ~2.1MB (stripped, optimized)

## 1.2.9

### Improvements

- Removed native binaries from repo — downloaded from GitHub releases at build time
- Package size reduced to ~1MB (only WASM bundled)
- Automated version bumping in CI/CD — single tag push updates all version references

## 1.2.8

### Features

- Moved `copyMetadata`, `processFile`, `processBytes`, `processBatch`, `processBatchBytes` to Rust for single FFI call (was 3+ calls)
- TagPipeline bytes support: `processFromBytes`, `processBatchFromBytes`, `previewFromBytes`

### Improvements

- Code quality audit: removed duplicate `tag_format_name`, inline `type_info`, `apply_pipeline` wrapper
- Extracted `prebuild_tag_bytes` and `collect_batch_result` helpers to deduplicate batch logic
- `extract_tag_formats` uses `sort`+`dedup` instead of `HashSet` roundtrip

## 1.2.7

### Features

- **TagPipeline**: metadata transformation engine with 56 rule variants
- **formatFilename**: format filenames from tag metadata with placeholders
- **rename**: rename files based on metadata patterns
- Builder-pattern API for chaining rules: `TagPipeline()..trimWhitespace()..setGenre('Rock')`
- `preview()`: see changes before writing
- `process()`: batch-transform multiple files
- Rules: setters, remove, normalize, copy, prefix/suffix, case, search/replace, conditional, cleanup, pictures

## 1.2.6

### Improvements

- Performance improved in `batch_update_changes`
- Code quality: added `PartialEq` derives to `Tag`, `TagChanges`, `Picture`, `PictureType`, `MimeType`
- Simplified `is_empty()` on `Tag`, `TagChanges::merge()` with `or_clone!` macro and `TagChanges` — delegates to `PartialEq` against default
- Added rayon parallelism to file-path `batch_write` and `batch_update_changes`
- Updated README benchmarks with both bytes and file-path API results

## 1.2.5

### Improvements

- Performance optimizations: rayon parallelism for batch operations, pre-allocated output buffers, consolidated MP3 byte manipulation
- Added performance benchmarks to README
- Code cleanup: removed duplicated MP3 byte manipulation logic into shared helper

## 1.2.4

### Features

- Added `validate` / `validateFromBytes` / `validateTag` — detect metadata issues (missing fields, invalid track/disc numbers, bad BPM/year)
- Added `NormalizeOptions` and `normalize` / `normalizeBytes` / `normalizeTag` — trim whitespace, normalize Unicode (NFKC), collapse spaces, remove empty values
- Added `copyMetadata` / `copyMetadataFromBytes` — copy metadata between files with options to include/exclude artwork, lyrics, and custom tags
- Added `mergeTags` with `MergeStrategy` — merge two tags with configurable priority (preferFirst, preferSecond, preferFirstNonEmpty, preferSecondNonEmpty)
- Added ReplayGain support: `replayGainTrackGain`, `replayGainTrackPeak`, `replayGainAlbumGain`, `replayGainAlbumPeak` fields on `Tag`
- Added ReplayGain fields to `TagChanges` for partial updates
- Added `copyWith` extensions for `Tag`, `TagChanges`, and `Picture`
- New types: `ValidationResult`, `ValidationIssue`, `ValidationSeverity`, `NormalizeOptions`, `MergeStrategy`

## 1.2.3

### Features

- Added `inspect` / `inspectFromBytes` — get format, tag format, properties, metadata, pictures, and file size in one call
- Added `diff` — compare two tags and get a structured list of changes (added/updated/removed)
- New types: `AudioFileInfo`, `MetadataDiff`, `MetadataChange`, `ChangeType`

## 1.2.2

### Features

- Added custom tag operations for reading, writing, and removing format-specific custom tags:
  - `getCustomTags` / `getCustomTagsFromBytes`: read custom tags (ID3v2 TXXX frames, Vorbis non-standard keys)
  - `setCustomTag` / `setCustomTagFromBytes`: write custom tags
  - `removeCustomTag` / `removeCustomTagFromBytes`: remove custom tags
- Added ID3v2 version control:
  - `getId3v2Version` / `getId3v2VersionFromBytes`: detect current ID3v2 version (v2.2, v2.3, v2.4)
  - `convertId3v2` / `convertId3v2FromBytes`: convert ID3v2 tag to a specific version (v3 or v4)
- Added ID3v1 removal:
  - `removeId3v1` / `removeId3v1FromBytes`: strip ID3v1 tags from files/bytes
- All new features work on both native (file paths) and web (byte arrays)

## 1.2.1

### Features

- Added batch operations for processing multiple files at once:
  - `batchWrite` / `batchWriteFromBytes`: write the same tag to multiple files
  - `batchUpdateChanges` / `batchUpdateChangesFromBytes`: apply the same `TagChanges` to multiple files
  - `batchUpdate` / `batchUpdateFromBytes`: per-file callback-based update with progress tracking
- Added `BatchResult`, `BatchBytesResult`, and `BatchProgress` types for batch operation results
- All batch operations work on both native (file paths) and web (byte arrays)

## 1.2.0

### Features

- Added `getTagFormats()` and `getTagFormatsFromBytes()` to detect which tag formats are present in an audio file (ID3v1, ID3v2, APE, iTunes, VorbisComments, RiffInfo, AiffText).

### Documentation

- Updated README with correct supported formats table.

## 1.1.9

### Improvements

- Minor changes and binary version updates

## 1.1.8

### Bug Fixes

- Fixed a native (and all platform) runtime crash where calls such as `readFromBytes`/`writeToBytes` aborted inside `TagField::sse_decode` with `internal error: entered unreachable code`. The published package was shipping **stale committed prebuilt native binaries** (built from the old `TagField`-based API signatures) against newly generated Dart bindings, so the native binary decoded arguments using the wrong types. The `publish` CI job now overwrites the committed prebuilt native artifacts with the freshly-built ones from `build_and_upload` before publishing, guaranteeing the native binary matches the published Dart/FFI contract. Also rebuilt the committed Linux prebuilt and re-scoped `panic=abort` to the WASM build only.

## 1.1.7

### Bug Fixes

- Fixed a native (Android/iOS/Linux/macOS/Windows) runtime crash where the async FFI dispatcher aborted with `panic cannot unwind`. The threaded web build previously relied on a committed `rust/.cargo/config.toml` with `build-std = ["std","panic_abort"]`, which also rebuilt the *native* `std` with `panic=abort` and broke `flutter_rust_bridge`'s `catch_unwind`-based async dispatcher. The build-std/panic_abort configuration is now scoped to the WASM build only (CI `build_web` job + local build via `CARGO_UNSTABLE_BUILD_STD`/`build-std`), so native builds use the default unwinding `std` again. Web behaviour (threaded shared-memory WASM + cross-origin isolation) is unchanged.

## 1.1.6

### Improvements

- Minor changes with updated logs and docs.

## 1.1.5

### Bug Fixes

- Reverted the 1.1.4 synchronous workaround. Web now runs calls asynchronously through `flutter_rust_bridge` 2.13's Web Worker pool (non-blocking on the main thread), which requires **shared (threaded) WASM memory** plus cross-origin isolation.
- Rebuilt the web WASM with `+atomics,+bulk-memory,+mutable-globals`, a shared/imported memory (`--shared-memory --import-memory`), and the wasm-threads TLS/heap symbols explicitly exported (`--export=__wasm_init_tls --export=__tls_size --export=__tls_align --export=__tls_base --export=__heap_base --export=__stack_pointer`). This is built with `RUSTUP_TOOLCHAIN=nightly` and `-Z build-std=std,panic_abort` so std provides the threads runtime. The exported symbols let wasm-bindgen's threading transform succeed (previously it failed with `failed to find __wasm_init_tls`).
- Native platforms are unaffected in API and now run async on the thread pool again (no main-thread blocking, unlike 1.1.4).

### Platform Notes

- **Web hosts must be cross-origin isolated**: serve the page with `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` (e.g. `flutter run -d chrome --web-header=Cross-Origin-Opener-Policy=same-origin --web-header=Cross-Origin-Embedder-Policy=require-corp`). Without these headers, `RustLib.init()` fails with a `WorkerPool` / shared-memory error.

## 1.1.4

### Bug Fixes

- Fixed a web runtime crash (`fail to create WorkerPool: ... #<Memory> could not be cloned`). `flutter_rust_bridge` 2.13 dispatches async calls through a Web Worker pool that requires *shared* WASM memory plus cross-origin isolation (COOP/COEP headers), which the example host did not provide. Generated all API functions synchronously (`default_dart_async: false`) so web calls run on the main thread with no Worker pool, no shared memory, and no special server headers. The public `Future<T>` API is unchanged; native calls now execute synchronously on the calling isolate instead of via an async worker pool.

## 1.1.3

### Bug Fixes

- Fixed the web platform: the WASM was previously built with `wasm-pack --target web`, producing an ES module that `flutter_rust_bridge` 2.13's classic-script loader could not initialize (the example hung at `RustLib.init()`). Rebuilt with `wasm-pack -t no-modules`, pointed the plugin/example assets and frb's `webPrefix` to `pkg/`, and removed the manual `<script>` tag so frb loads the glue automatically. No API changes.

## 1.1.2

### Features

- Added partial-tag editing that preserves existing metadata:
  - `Haudiotagger.update(path, TagChanges(...))` applies only the fields you specify, leaving the rest untouched (plus `updateFromBytes` for web/native).
  - `Haudiotagger.remove(path, [TagField.lyrics, TagField.comment, ...])` clears specific fields while keeping the rest (plus `removeFromBytes`).
  - `Haudiotagger.clear(path)` removes all metadata (plus `clearFromBytes`).
- Added `comment` field to `Tag` (read/write supported).

## 1.1.1

### Features

- Added read-only `AudioProperties` model exposing technical audio properties (duration, bitrate, sample rate, channels, bits per sample, codec, container format, lossless flag, bitrate mode, file size). Available via `Haudiotagger.readProperties(path)` (native) and `Haudiotagger.readPropertiesFromBytes(bytes)` (web + native). Does not affect existing read/write behavior.

## 1.1.0

### Bug Fixes

- Pointed every platform's prebuilt download at the fixed release. The Android, Linux and Windows `CMakeLists.txt` and the iOS/macOS podspecs all hardcoded `v1.0.1`, so every version still shipped the old buggy native binary. All now download from `v1.1.0`. Also fixed the macOS podscript condition so it actually re-downloads (it previously skipped the download because the committed framework already existed).
- MP3 write fix (byte-level ID3v2 path, robust `.mp3`/ID3 detection) and MP3 lyrics fix included.

## 1.0.9

### Bug Fixes

- Fixed Android never picking up native fixes: `android/CMakeLists.txt` pinned the prebuilt `.so` download to `v1.0.1`, so every version still shipped the old buggy binary. Pointed it at the `v1.0.8` release (which contains the fixed `android.tar.gz`). NOTE: the CMake `Version` must be bumped alongside future releases, or Android will keep using an outdated prebuilt.

## 1.0.8

### Bug Fixes

- Hardened MP3 write detection. `write` previously gated the byte-level ID3v2 path on lofty's content probe (`file.file_type() == Mpeg`), which mis-identifies some real MP3s and routed them through lofty's writer, producing `FileEncodingError { format: None }`. Detection now keys off the `.mp3` extension and a leading `ID3` marker (matching `write_to_bytes`), so MP3s never reach lofty's `save_to_path`/`remove_from`. Added a regression test for an unsniffable-but-`.mp3` file.

## 1.0.7

### Bug Fixes

- Fixed `write` crashing on MP3/ID3v2 files with `FileEncodingError { format: None }`. lofty's `TagType::remove_from` re-probes the file on write and fails for any file it cannot content-sniff (common on Android). MP3 writes now strip the existing tag at the byte level (ID3v2/ID3v1/APE markers) and prepend a freshly serialized ID3v2, so the new tag fully replaces the old one. Other formats replace the in-memory primary tag and let `save_to_path` rewrite the file (also stripping it when the new tag is empty). Add `pictures: []` to `Tag` when clearing all fields.

## 1.0.6

### Bug Fixes

- Fixed lyrics not persisting for MP3 (ID3v2) files. `ItemKey::Lyrics` is unsupported by ID3v2 (lyrics live in the `USLT` frame, addressed by `ItemKey::UnsyncLyrics`). `write` now uses the ID3v2-correct key and `read` falls back to both keys, so lyrics round-trip on MP3 as well as MP4.

## 1.0.5

### Bug Fixes

- Fixed Android build failure (`Inconsistent JVM Target Compatibility`): replaced the removed legacy `kotlinOptions` with a Kotlin JVM toolchain (`jvmToolchain(17)`), aligning the Kotlin and Java compile targets so `flutter build apk` succeeds.

## 1.0.4

### Features

- Added Swift Package Manager support for iOS and macOS: committed `ios/haudiotagger/Package.swift`, `macos/haudiotagger/Package.swift`, and the prebuilt `haudiotagger.xcframework`, clearing the pub.dev SPM warning.

### Bug Fixes

- Removed the legacy `kotlinOptions { jvmTarget = '17' }` block from `android/build.gradle`, clearing the pub.dev legacy Kotlin configuration warning.

## 1.0.3

### Features

- Declared `web` platform support in `pubspec.yaml` (added the `web:` entry under `flutter.plugin.platforms` and `lib/haudiotagger_web.dart` registration shim). pub.dev now lists Web support for the package.

## 1.0.2

### Bug Fixes

- Fixed `write()` failing to replace/remove existing tags (`lofty`'s `remove_from_path` opened a probe without guessing the file type and aborted with `format: None`). Tags are now properly removed from disk before the new tag is written, and clearing a tag fully strips it.
- Fixed reading/writing files by path regardless of file extension — format is now detected from file content instead of the path extension.
- Fixed `writeToBytes()` now correctly removes existing tags before applying the new ones (byte-based I/O on all platforms including web).
- Tests now run against isolated per-test scratch copies of the samples, eliminating the parallel-execution race on shared fixture files.
- Added the `samples/` directory to `.gitignore`/`.pubignore`.

## 1.0.1

### Features

- Add web/WASM support — read and write metadata in the browser
- Add `readFromBytes()` and `writeToBytes()` for byte-based I/O (works on all platforms including web)
- Example app rewritten as cross-platform metadata editor

### Bug Fixes

- Fixed BPM and tag field unwrap panics in Rust
- Fixed Dart init race condition (concurrent `RustLib.init()` calls)
- Improved error messages (human-readable `HaudiotaggerError` display)
- Added `Clone` derive to `PictureType` and `MimeType`

## 1.0.0

### Features

- Initial release
- Read audio metadata (title, artist, album, year, genre, cover art, lyrics, BPM, and more)
- Write audio metadata back to files
- Support for MP3, FLAC, OGG, MP4/M4A, WAV, AIFF, APE, WavPack, Musepack, AAC
- Cross-platform: Android, iOS, Linux, macOS, Windows
- Powered by Rust (lofty) via flutter_rust_bridge
