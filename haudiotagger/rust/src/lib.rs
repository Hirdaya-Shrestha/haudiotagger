mod api;
mod frb_generated;
mod remote; /* AUTO INJECTED BY flutter_rust_bridge. This line may not be accurate, and you can change it according to your needs. */

#[cfg(test)]
mod tests {
    use crate::api::api;
    use crate::api::picture;
    use crate::api::tag::Tag;
    use crate::api::tag_changes;
    use crate::api::tag_field;
    use anyhow::Context;
    use std::io::Read;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SCRATCH_COUNTER: AtomicU64 = AtomicU64::new(0);

    /// Copies a sample file into a unique temp path so concurrent tests don't
    /// clobber each other's fixtures.
    fn scratch(src: &str) -> String {
        let n = SCRATCH_COUNTER.fetch_add(1, Ordering::SeqCst);
        let ext = std::path::Path::new(src)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        let name = if ext.is_empty() {
            format!("haudiotagger_test_{}_{}", std::process::id(), n)
        } else {
            format!("haudiotagger_test_{}_{}.{}", std::process::id(), n, ext)
        };
        let dst = std::env::temp_dir().join(name);
        std::fs::copy(src, &dst).expect("Could not copy sample to scratch file.");
        dst.to_string_lossy().into_owned()
    }

    fn read_tag(path: &str) -> anyhow::Result<()> {
        let tag = api::read(path.to_string()).context("Could not read tag.")?;

        println!("{:?}", tag.title);
        println!("{:?}", tag.track_artist);
        println!("{:?}", tag.album);
        println!("{:?}", tag.album_artist);
        println!("{:?}", tag.year);
        println!("{:?}", tag.track_number);
        println!("{:?}", tag.track_total);
        println!("{:?}", tag.disc_number);
        println!("{:?}", tag.disc_total);
        println!("{:?}", tag.genre);
        println!("{:?}", tag.lyrics);
        println!("{:?}", tag.duration);
        println!("{:?}", tag.bpm);
        println!("{:?}", tag.pictures);

        Ok(())
    }

    fn empty_tag() -> Tag {
        Tag {
            title: None,
            track_artist: None,
            album: None,
            album_artist: None,
            year: None,
            genre: None,
            track_number: None,
            track_total: None,
            disc_number: None,
            disc_total: None,
            lyrics: None,
            comment: None,
            duration: None,
            pictures: Vec::new(),
            bpm: None,
            replay_gain_track_gain: None,
            replay_gain_track_peak: None,
            replay_gain_album_gain: None,
            replay_gain_album_peak: None,
        }
    }

    fn full_tag() -> Tag {
        let picture1 = picture::Picture::new(
            picture::PictureType::CoverFront,
            Some(picture::MimeType::Jpeg),
            std::fs::File::open("samples/picture1.jpg")
                .unwrap()
                .bytes()
                .map(|b| b.unwrap())
                .collect(),
        );

        let picture2 = picture::Picture::new(
            picture::PictureType::CoverBack,
            Some(picture::MimeType::Jpeg),
            std::fs::File::open("samples/picture2.jpg")
                .unwrap()
                .bytes()
                .map(|b| b.unwrap())
                .collect(),
        );

        Tag {
            title: Some("Title".to_string()),
            track_artist: Some("Track Artist".to_string()),
            album: Some("Album".to_string()),
            album_artist: Some("Album Artist".to_string()),
            year: Some(2022),
            track_number: Some(1),
            track_total: Some(2),
            disc_number: Some(1),
            disc_total: Some(3),
            genre: Some("Genre".to_string()),
            lyrics: Some("Lyrics - test string".to_string()),
            bpm: Some(140.0),
            pictures: vec![picture1, picture2],
            ..Default::default()
        }
    }

    #[test]
    fn clear_tag_mp3() {
        let path = scratch("samples/test.mp3");
        api::write(path.clone(), empty_tag()).expect("Could not write tag.");

        assert!(read_tag(&path).is_err());
    }

    #[test]
    fn write_tag_mp3() {
        let path = scratch("samples/test.mp3");
        api::write(path.clone(), full_tag()).expect("Failed to write tag.");

        assert!(read_tag(&path).is_ok());
    }

    #[test]
    fn clear_tag_mp4() {
        let path = scratch("samples/test.mp4");
        api::write(path.clone(), empty_tag()).expect("Could not write tag.");

        assert!(read_tag(&path).is_err());
    }

    #[test]
    fn write_tag_mp4() {
        let path = scratch("samples/test.mp4");
        api::write(path.clone(), full_tag()).expect("Failed to write tag.");

        assert!(read_tag(&path).is_ok());
    }

    #[test]
    fn lyrics_roundtrip_mp3() {
        let path = scratch("samples/test.mp3");
        let mut tag = full_tag();
        tag.lyrics = Some("My Lyrics Line".to_string());
        api::write(path.clone(), tag).expect("Failed to write tag.");
        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert_eq!(read.lyrics.as_deref(), Some("My Lyrics Line"));
    }

    #[test]
    fn lyrics_roundtrip_mp4() {
        let path = scratch("samples/test.mp4");
        let mut tag = full_tag();
        tag.lyrics = Some("My Lyrics Line".to_string());
        api::write(path.clone(), tag).expect("Failed to write tag.");
        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert_eq!(read.lyrics.as_deref(), Some("My Lyrics Line"));
    }

    #[test]
    fn write_replaces_existing_tags_mp3() {
        let path = scratch("samples/test.mp3");
        api::write(path.clone(), full_tag()).expect("Failed to write full tag.");

        // Overwrite with a minimal tag (only a title).
        let mut minimal = Tag::default();
        minimal.title = Some("REPLACED_TITLE_XYZ".to_string());
        api::write(path.clone(), minimal).expect("Failed to write minimal tag.");

        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert_eq!(read.title.as_deref(), Some("REPLACED_TITLE_XYZ"));
        // Old values must be gone, proving replacement rather than appending.
        assert!(read.track_artist.is_none(), "old artist should be removed");
        assert!(read.album.is_none(), "old album should be removed");
        assert!(read.pictures.is_empty(), "old pictures should be removed");
    }

    #[test]
    fn write_mp3_extension_routes_to_byte_path() {
        // A file whose content lofty cannot content-sniff, but which carries a
        // `.mp3` extension. This is exactly the class of file that previously hit
        // `FileEncodingError { format: None }`, because detection relied solely on
        // lofty's probe (it would skip the byte path and call `save_to_path`).
        // The extension-based check must route it to the byte-level writer.
        let dir = std::env::temp_dir();
        let n = SCRATCH_COUNTER.fetch_add(1, Ordering::SeqCst);
        let name = format!("haudiotagger_ext_{}_{}.mp3", std::process::id(), n);
        let path = dir.join(name);
        std::fs::write(&path, b"not real audio, no frame sync here \xFF\xFF").unwrap();

        let mut tag = Tag::default();
        tag.title = Some("EXT_TITLE".to_string());
        api::write(path.to_string_lossy().into_owned(), tag)
            .expect("write must route .mp3 by extension, not lofty probe");

        // The byte-level writer prepends a fresh ID3v2 tag and never goes through
        // lofty's Mpeg parser, so the result must be ID3v2-prefixed.
        let out = std::fs::read(&path).unwrap();
        assert!(out.starts_with(b"ID3"), "expected ID3v2-prefixed output");
    }

    #[test]
    fn write_replaces_existing_tags_mp4() {
        let path = scratch("samples/test.mp4");
        api::write(path.clone(), full_tag()).expect("Failed to write full tag.");

        let mut minimal = Tag::default();
        minimal.title = Some("REPLACED_TITLE_XYZ".to_string());
        api::write(path.clone(), minimal).expect("Failed to write minimal tag.");

        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert_eq!(read.title.as_deref(), Some("REPLACED_TITLE_XYZ"));
        assert!(read.track_artist.is_none(), "old artist should be removed");
        assert!(read.album.is_none(), "old album should be removed");
        assert!(read.pictures.is_empty(), "old pictures should be removed");
    }

    #[test]
    fn update_preserves_existing_fields_mp3() {
        let path = scratch("samples/test.mp3");
        api::write(path.clone(), full_tag()).expect("Failed to write full tag.");

        let mut changes = tag_changes::TagChanges::default();
        changes.title = Some("UPDATED_TITLE".to_string());
        changes.comment = Some("UPDATED_COMMENT".to_string());
        tag_changes::update(path.clone(), changes).expect("Failed to update tag.");

        let read = api::read(path.clone()).expect("Failed to read tag.");
        // Changed fields
        assert_eq!(read.title.as_deref(), Some("UPDATED_TITLE"));
        assert_eq!(read.comment.as_deref(), Some("UPDATED_COMMENT"));
        // Untouched fields must be preserved
        assert_eq!(
            read.track_artist.as_deref(),
            full_tag().track_artist.as_deref()
        );
        assert_eq!(read.album.as_deref(), full_tag().album.as_deref());
        assert_eq!(read.year, full_tag().year);
        assert!(!read.pictures.is_empty(), "pictures should be preserved");
    }

    #[test]
    fn update_from_bytes_preserves_existing_fields_mp3() {
        let bytes = std::fs::read(scratch("samples/test.mp3")).unwrap();
        let written = api::write_to_bytes(bytes, full_tag()).expect("Failed to write tag.");

        let mut changes = tag_changes::TagChanges::default();
        changes.genre = Some("UPDATED_GENRE".to_string());
        let out =
            tag_changes::update_from_bytes(written, changes).expect("Failed to update bytes.");

        let path = scratch("samples/test.mp3");
        std::fs::write(&path, &out).unwrap();
        let read = api::read(path).expect("Failed to read tag.");
        assert_eq!(read.genre.as_deref(), Some("UPDATED_GENRE"));
        assert_eq!(read.title.as_deref(), full_tag().title.as_deref());
    }

    #[test]
    fn remove_clears_only_named_fields_mp3() {
        let path = scratch("samples/test.mp3");
        api::write(path.clone(), full_tag()).expect("Failed to write full tag.");

        api::remove(
            path.clone(),
            vec![tag_field::TagField::Lyrics, tag_field::TagField::Comment],
        )
        .expect("Failed to remove fields.");

        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert!(read.lyrics.is_none(), "lyrics should be removed");
        assert!(read.comment.is_none(), "comment should be removed");
        // Everything else preserved
        assert_eq!(read.title.as_deref(), full_tag().title.as_deref());
        assert_eq!(read.album.as_deref(), full_tag().album.as_deref());
    }

    #[test]
    fn clear_removes_all_metadata_mp3() {
        let path = scratch("samples/test.mp3");
        api::write(path.clone(), full_tag()).expect("Failed to write full tag.");

        api::clear(path.clone()).expect("Failed to clear tag.");

        // After clearing, reading yields no tags.
        assert!(
            api::read(path.clone()).is_err(),
            "cleared file should have no tags"
        );
    }

    #[test]
    fn update_creates_tags_when_none_exist_mp3() {
        let path = scratch("samples/test.mp3");
        api::clear(path.clone()).expect("Could not clear tag.");

        let mut changes = tag_changes::TagChanges::default();
        changes.title = Some("FRESH_TITLE".to_string());
        changes.track_artist = Some("FRESH_ARTIST".to_string());
        tag_changes::update(path.clone(), changes).expect("Failed to update tag.");

        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert_eq!(read.title.as_deref(), Some("FRESH_TITLE"));
        assert_eq!(read.track_artist.as_deref(), Some("FRESH_ARTIST"));
    }

    // ============================================================
    // MP4 trak.udta regression (lofty-rs#816): stale tags inside
    // `trak.udta` must never override `moov.udta`.
    // ============================================================

    /// Returns the first direct child atom carrying `fourcc`.
    /// `children_start` is where the atom's children begin
    /// (8 for regular atoms, 12 for full boxes like `meta`).
    fn find_child_atom<'a>(
        atom: &'a [u8],
        children_start: usize,
        fourcc: &[u8; 4],
    ) -> Option<&'a [u8]> {
        let mut i = children_start;
        while i + 8 <= atom.len() {
            let size = u32::from_be_bytes(atom[i..i + 4].try_into().unwrap()) as usize;
            if size < 8 || i + size > atom.len() {
                return None;
            }
            if &atom[i + 4..i + 8] == fourcc {
                return Some(&atom[i..i + size]);
            }
            i += size;
        }
        None
    }

    #[test]
    fn mp4_trak_udta_does_not_override_moov_udta() {
        // moov.udta.meta.ilst has only ©ART "Foo artist"; trak.udta has
        // ©ART "Trak artist" + ©alb "Trak album" which must be ignored.
        let tag = api::read("../test/fixtures/issue_816_trak_udta.m4a".to_string())
            .expect("Failed to read tag.");
        assert_eq!(tag.track_artist.as_deref(), Some("Foo artist"));
        assert!(tag.album.is_none(), "stale trak album must not surface");
        assert!(
            tag.album_artist.is_none(),
            "stale trak album artist must not surface"
        );
    }

    #[test]
    fn mp4_swapped_trak_udta_does_not_override_moov_values() {
        // moov.udta has album "Correct Album" + album artist
        // "Correct Album Artist"; trak.udta carries the same two values
        // swapped. Unpatched lofty returns the swapped (trak) values.
        let tag = api::read("../test/fixtures/issue_816_swapped_trak_udta.m4a".to_string())
            .expect("Failed to read tag.");
        assert_eq!(tag.album.as_deref(), Some("Correct Album"));
        assert_eq!(tag.album_artist.as_deref(), Some("Correct Album Artist"));
    }

    #[test]
    fn mp4_without_trak_udta_reads_normally() {
        // Control: a normal M4A whose moov.udta carries the only tags.
        let tag = api::read("../test/fixtures/m4a_no_trak_udta.m4a".to_string())
            .expect("Failed to read tag.");
        assert_eq!(tag.track_artist.as_deref(), Some("Foo artist"));
        assert!(tag.album.is_none());
    }

    #[test]
    fn mp4_write_replaces_moov_tags_without_duplicates() {
        let path = scratch("../test/fixtures/issue_816_swapped_trak_udta.m4a");

        let tag = Tag {
            title: Some("Roundtrip Title".to_string()),
            album: Some("Roundtrip Album".to_string()),
            album_artist: Some("Roundtrip Artist".to_string()),
            ..Default::default()
        };
        api::write(path.clone(), tag).expect("Failed to write tag.");

        // Read-back must return the written moov values, never the stale
        // trak values that unpatched lofty would let win.
        let read = api::read(path.clone()).expect("Failed to read tag.");
        assert_eq!(read.title.as_deref(), Some("Roundtrip Title"));
        assert_eq!(read.album.as_deref(), Some("Roundtrip Album"));
        assert_eq!(read.album_artist.as_deref(), Some("Roundtrip Artist"));

        // moov.udta.meta.ilst must hold exactly one album-artist atom
        // carrying the written value — no duplicates, no stale atoms.
        let bytes = std::fs::read(&path).unwrap();
        let moov = find_child_atom(&bytes, 0, b"moov").expect("moov atom");
        let udta = find_child_atom(moov, 8, b"udta").expect("moov udta");
        let meta = find_child_atom(udta, 8, b"meta").expect("meta");
        let ilst = find_child_atom(meta, 12, b"ilst").expect("ilst");

        let mut aart_count = 0;
        let mut aart_value: Option<&[u8]> = None;
        let mut i = 8;
        while i + 8 <= ilst.len() {
            let size = u32::from_be_bytes(ilst[i..i + 4].try_into().unwrap()) as usize;
            if size < 8 || i + size > ilst.len() {
                break;
            }
            if &ilst[i + 4..i + 8] == b"aART" {
                aart_count += 1;
                // data-atom header (8) + type (4) + locale (4) precede the text
                aart_value = Some(&ilst[i + 24..i + size]);
            }
            i += size;
        }
        assert_eq!(
            aart_count, 1,
            "moov udta must contain exactly one album-artist atom"
        );
        assert_eq!(
            aart_value,
            Some(b"Roundtrip Artist".as_slice()),
            "album-artist atom must hold the written value"
        );

        std::fs::remove_file(&path).ok();
    }
}
