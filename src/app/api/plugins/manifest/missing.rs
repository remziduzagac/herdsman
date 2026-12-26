//! The error for a plugin path with no manifest. A plugin written for herdr has
//! a `herdr-plugin.toml` where herdsman looks for `herdsman-plugin.toml`, and
//! herdsman does not support those plugins, so the error says that instead of
//! only "No such file or directory".
//!
//! herdsman's own module, kept out of `upstream/rename` (KEEP) because it names
//! herdr. `manifest.rs` reaches it through a hook marked `// fork: missing manifest`.

use std::path::Path;

const NOT_FOUND: &str = "plugin_manifest_not_found";
const MANIFEST: &str = "herdsman-plugin.toml";
const HERDR_MANIFEST: &str = "herdr-plugin.toml";

/// The error `load_plugin_manifest` returns when `manifest_path` cannot be
/// resolved. The code stays herdr's; the message names what is missing.
pub(super) fn error(manifest_path: &Path, err: std::io::Error) -> (&'static str, String) {
    let message = match folder_without_manifest(manifest_path, &err) {
        Some(dir) if dir.join(HERDR_MANIFEST).is_file() => format!(
            "no {MANIFEST} in {}: its {HERDR_MANIFEST} is a plugin written for herdr, \
             which herdsman does not support",
            dir.display()
        ),
        Some(dir) => format!("no {MANIFEST} in {}", dir.display()),
        None => format!("{}: {err}", manifest_path.display()),
    };
    (NOT_FOUND, message)
}

/// The folder herdsman looked in for its manifest, when the manifest is not there.
fn folder_without_manifest<'a>(manifest_path: &'a Path, err: &std::io::Error) -> Option<&'a Path> {
    if err.kind() != std::io::ErrorKind::NotFound || manifest_path.file_name()? != MANIFEST {
        return None;
    }
    manifest_path.parent()
}

#[cfg(test)]
mod tests {
    use super::super::load_plugin_manifest;
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "herdsman-missing-manifest-{name}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn load_error(path: &Path) -> (&'static str, String) {
        load_plugin_manifest(&path.display().to_string(), true).unwrap_err()
    }

    #[test]
    fn a_herdr_plugin_is_named_as_unsupported() {
        let dir = temp_dir("herdr");
        std::fs::write(
            dir.join(HERDR_MANIFEST),
            "id = 'example.herdr'\nname = 'Example'\nversion = '0.1.0'\n",
        )
        .unwrap();

        let (code, message) = load_error(&dir);
        assert_eq!(code, NOT_FOUND);
        assert!(message.contains(&dir.display().to_string()), "{message}");
        assert!(message.contains(HERDR_MANIFEST), "{message}");
        assert!(message.contains("does not support"), "{message}");

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_folder_without_a_manifest_names_the_missing_file() {
        let dir = temp_dir("empty");

        let (code, message) = load_error(&dir);
        assert_eq!(code, NOT_FOUND);
        assert_eq!(message, format!("no {MANIFEST} in {}", dir.display()));

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_path_is_named() {
        let dir = temp_dir("gone");
        let path = dir.join("nothing-here");

        let (code, message) = load_error(&path);
        assert_eq!(code, NOT_FOUND);
        assert!(
            message.starts_with(&format!("{}: ", path.display())),
            "{message}"
        );

        std::fs::remove_dir_all(dir).unwrap();
    }
}
