use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use super::{ComposeError, OutgoingFile};

/// Copies a file the user chose into the outgoing folder, so that the draft keeps it even when the
/// original moves, and so that sending reads only files from there.
pub fn attach(outgoing: &Path, source: &Path) -> Result<OutgoingFile, ComposeError> {
    fs::create_dir_all(outgoing)?;
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let id = format!("{stamp}");
    let size_bytes = fs::copy(source, outgoing.join(&id))?;
    Ok(OutgoingFile {
        id,
        name,
        size_bytes,
    })
}

/// Removes the copy of a file; one already gone is fine.
pub fn detach(outgoing: &Path, id: &str) -> Result<(), ComposeError> {
    let Some(path) = copy_path(outgoing, id) else {
        return Ok(());
    };
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// The copy of a file in the outgoing folder; None for an id that would lead out of it.
pub(crate) fn copy_path(outgoing: &Path, id: &str) -> Option<PathBuf> {
    (!id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())).then(|| outgoing.join(id))
}
