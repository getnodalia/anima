//! The `.ani` native format: a versioned JSON envelope around the document.

use crate::EngineError;
use anima_doc::{Document, path_table};
use anima_geom::Path;
use nodalia_anima_format::PayloadDecoder;
pub use nodalia_anima_format::{FORMAT_NAME, MAX_FILE_BYTES};

/// The extension Ánima saves its documents with.
pub const EXTENSION: &str = "ani";
/// The extensions earlier documents carry. They are the same format and keep opening, from the
/// file dialog, a drop or a template folder.
pub const OLDER_EXTENSIONS: [&str; 2] = ["anima", "anicraft"];

/// Whether `ext` names a native document, `.ani` or an older one, in any case.
pub fn is_native_extension(ext: &str) -> bool {
    std::iter::once(EXTENSION).chain(OLDER_EXTENSIONS).any(|native| ext.eq_ignore_ascii_case(native))
}
use serde::Deserialize;
use std::sync::Arc;

/// The newest envelope version this build reads (v1 inline paths; v2 shared path table; v3
/// named scene timelines; v4 mixed armatures, ADR 0098).
pub const FORMAT_VERSION: u32 = 4;
/// The version a document is written as unless it needs a later one: the shared envelope's.
/// Builds from before ADR 0098 read up to this.
pub const BASE_VERSION: u32 = nodalia_anima_format::FORMAT_VERSION;
/// The first version that may hold mixed armatures.
pub const MIXED_ARMATURES_VERSION: u32 = 4;

/// The version `doc` is written as: the lowest that can say everything in it, so a document
/// that uses nothing new still opens in earlier builds, and one that does is refused by them
/// with a message naming the version instead of opening with parts missing.
pub fn version_for(doc: &Document) -> u32 {
    if doc.has_mixed_armatures() { MIXED_ARMATURES_VERSION } else { BASE_VERSION }
}

/// Ánima document deserialization uses its own path-table scope while the shared format crate
/// controls when a payload is decoded in the envelope stream.
struct DocumentDecoder;

impl PayloadDecoder<Arc<Path>> for DocumentDecoder {
    type Document = Document;

    fn decode<'de, D>(&mut self, deserializer: D, paths: Option<Vec<Arc<Path>>>) -> Result<Self::Document, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let _scope = paths.map(path_table::begin_read);
        Document::deserialize(deserializer)
    }
}

pub fn to_json(doc: &Document) -> Result<String, EngineError> {
    let paths = path_table::build_table(doc);
    let generator = format!("Ánima {}", env!("CARGO_PKG_VERSION"));
    let version = version_for(doc);
    path_table::write_with_paths(&paths, || nodalia_anima_format::write_version(version, &generator, &paths, doc))
        .map_err(|e| EngineError::Format(e.to_string()))
}

pub fn from_json(text: &str) -> Result<Document, EngineError> {
    let env = nodalia_anima_format::read::<Arc<Path>, _>(text, &mut DocumentDecoder)
        .map_err(|e| EngineError::Format(format!("not a valid .ani file: {e}")))?;
    if env.format != FORMAT_NAME {
        return Err(EngineError::Format(format!("unexpected format '{}'", env.format)));
    }
    if env.version > FORMAT_VERSION {
        return Err(EngineError::Format(format!(
            "file version {} is newer than this Ánima (supports {FORMAT_VERSION}): open it with the Ánima that saved it, or a newer one",
            env.version
        )));
    }
    let mut doc = env.document.ok_or_else(|| EngineError::Format("the file has no document".into()))?;
    doc.sanitize();
    Ok(doc)
}

pub fn load(path: &std::path::Path) -> Result<Document, EngineError> {
    let len = crate::vfs::len(path)?;
    if len > MAX_FILE_BYTES {
        return Err(EngineError::Format(format!("file is {len} bytes; the limit is {MAX_FILE_BYTES}")));
    }
    from_json(&crate::vfs::read_to_string(path)?)
}

pub fn save(doc: &Document, path: &std::path::Path) -> Result<(), EngineError> {
    let json = to_json(doc)?;
    // Write next to the target, then rename: a crash mid-write never corrupts the old file.
    // The temp name is unguessable and created exclusively, so a planted file or symlink can't redirect the write.
    let tmp = path.with_extension(format!("anima.{}.tmp", crate::vfs::random_suffix()));
    crate::vfs::write_new(&tmp, json)?;
    if let Err(e) = crate::vfs::rename(&tmp, path) {
        let _ = crate::vfs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anima_doc::sample;

    #[test]
    fn documents_saved_before_the_rename_are_native_documents() {
        let older = ["anima", "ANIMA", "anicraft", "AniCraft"];
        for ext in ["ani", "ANI"].into_iter().chain(older) {
            assert!(is_native_extension(ext), "{ext}");
        }
        for ext in ["fla", "xfl", "json", "", "anim"] {
            assert!(!is_native_extension(ext), "{ext}");
        }
        let old = std::path::Path::new("walk cycle.anicraft");
        assert_eq!(crate::cmds_drop::kind_of(old), crate::cmds_drop::DropKind::Document);
        // The file carries the same signature under either extension.
        let doc = sample::demo();
        assert!(from_json(&to_json(&doc).expect("save")).is_ok());
        assert_eq!(FORMAT_NAME, "anicraft", "renaming the signature would make every saved document unreadable");
    }

    #[test]
    fn round_trip_is_lossless() {
        let d = sample::demo();
        let back = from_json(&to_json(&d).unwrap()).unwrap();
        assert_eq!(d, back);
    }

    #[test]
    fn gimp_swatches_and_shared_paths_round_trip_together() {
        let palette = "\u{feff}GIMP Palette\r\nName: Mar\r\n3 29 53 Azul   noche\r\n999 0 0 Invalid\r\n255 201 107 Untitled\r\n19 183 170 Río\r\n";
        let (_, colors) = anima_doc::swatch::parse_gpl(palette).unwrap();
        let mut doc = from_json(include_str!("../tests/fixtures/armature-v3-shape.anima")).unwrap();
        doc.swatches = Arc::new(colors);
        let wire = to_json(&doc).unwrap();
        let envelope: serde_json::Value = serde_json::from_str(&wire).unwrap();
        assert_eq!(envelope["version"], 3);
        assert_eq!(envelope["paths"].as_array().unwrap().len(), 2);
        let reopened = from_json(&wire).unwrap();
        assert_eq!(reopened, doc);
        let names: Vec<_> = reopened.swatches.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Azul noche", "", "Río"]);
        assert_eq!(reopened.swatches[2].paint.primary_color().to_hex(), "#13b7aa");
    }

    #[test]
    fn shared_paths_are_written_once_and_shared_again_on_load() {
        let d = anima_doc::sample::stress(2, 40, 48); // 4 keyframes per element share a path
        let json = to_json(&d).unwrap();
        let env: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(env["version"], 3);
        assert_eq!(env["paths"].as_array().unwrap().len(), 80, "one entry per distinct path");
        let back = from_json(&json).unwrap();
        assert_eq!(d, back);
        let l = &back.timeline(0).layers[0];
        let (anima_doc::ElementKind::Shape(a), anima_doc::ElementKind::Shape(b)) =
            (&l.keyframes[0].elements[0].kind, &l.keyframes[3].elements[0].kind)
        else {
            panic!()
        };
        assert!(Arc::ptr_eq(&a.path, &b.path), "sharing restored on load");
    }

    #[test]
    fn duplicate_envelope_keys_keep_last_values_and_path_table_scope() {
        let doc = sample::stress(2, 40, 48);
        let wire: serde_json::Value = serde_json::from_str(&to_json(&doc).unwrap()).unwrap();
        let paths = wire["paths"].as_array().unwrap();
        let mut earlier_paths = paths.clone();
        earlier_paths.reverse();
        assert_ne!(earlier_paths.as_slice(), paths.as_slice());
        let json = format!(
            "{{\"format\":\"other\",\"format\":\"anicraft\",\"version\":99,\"version\":3,\"paths\":{},\"paths\":{},\"document\":{},\"ignored\":true}}",
            serde_json::to_string(&earlier_paths).unwrap(),
            serde_json::to_string(paths).unwrap(),
            serde_json::to_string(&wire["document"]).unwrap(),
        );
        assert_eq!(from_json(&json).unwrap(), doc);
    }

    #[test]
    fn malformed_earlier_duplicate_document_keeps_error_precedence_and_location() {
        let doc = sample::demo();
        let wire: serde_json::Value = serde_json::from_str(&to_json(&doc).unwrap()).unwrap();
        let later_document = serde_json::to_string(&wire["document"]).unwrap();
        let json = format!("{{\n  \"format\":\"anicraft\",\n  \"version\":3,\n  \"document\":null,\n  \"document\":{later_document}\n}}");
        let error = from_json(&json).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(error.contains("not a valid .ani file: invalid type: null"), "{error}");
        assert!(error.contains("line 4"), "payload diagnostics keep source locations: {error}");
    }

    #[test]
    fn absent_document_keeps_the_native_format_error() {
        let error = from_json(r#"{"format":"anicraft","version":3}"#).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(error.contains("the file has no document"), "{error}");
    }

    #[test]
    fn version_1_files_still_load() {
        let v1 = r#"{"format":"anicraft","version":1,"document":{"timeline":{"layers":[{"id":1,"name":"L","keyframes":[{"start":0,"duration":2,"elements":[
            {"id":2,"kind":{"Shape":{"path":{"cmds":[{"MoveTo":{"x":0.0,"y":0.0}},{"LineTo":{"x":10.0,"y":0.0}},{"LineTo":{"x":10.0,"y":10.0}},"Close"]},"fill":{"Solid":{"r":1.0,"g":0.0,"b":0.0,"a":1.0}}}}}]}]}]},"next_id":3}}"#;
        let d = from_json(v1).unwrap();
        assert_eq!(d.frame_count(), 2);
        assert_eq!(anima_doc::evaluate(&d, 1).items.len(), 1);
    }

    #[test]
    fn bad_path_references_are_errors() {
        let bad = r#"{"format":"anicraft","version":2,"paths":["M0 0L1 1Z"],"document":{"timeline":{"layers":[{"id":1,"name":"L","keyframes":[{"start":0,"duration":1,"elements":[
            {"id":2,"kind":{"Shape":{"path":7}}}]}]}]}}}"#;
        assert!(from_json(bad).is_err());
        assert!(from_json(r#"{"format":"anicraft","version":2,"paths":["M0 0 Q"],"document":{}}"#).is_err());
    }

    #[test]
    fn rejects_garbage_and_future_versions() {
        assert!(from_json("{").is_err());
        assert!(from_json(r#"{"format":"other","version":1,"document":{}}"#).is_err());
        assert!(from_json(r#"{"format":"anicraft","version":99,"document":{}}"#).is_err());
    }

    #[test]
    fn missing_fields_default() {
        let d = from_json(
            r#"{"format":"anicraft","version":1,"document":{"stage":{"width":0,"height":50,"fps":-3,"background":{"r":2,"g":0,"b":0,"a":1}}}}"#,
        )
        .unwrap();
        assert_eq!(d.stage.width, 1);
        assert_eq!(d.stage.fps, 24.0);
        assert_eq!(d.stage.background.r, 1.0);
    }
}
