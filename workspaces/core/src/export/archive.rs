//! The zip file: each section in its own entry, with its checksum in the manifest.

use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{
    EXPORT_SCHEMA_VERSION, ExportError, Section,
    records::{MANIFEST, Manifest},
};

/// A larger entry is refused rather than read into memory: no real export comes near it.
const MOST_BYTES: u64 = 512 * 1024 * 1024;

pub(crate) struct ArchiveWriter {
    /// None once finished.
    zip: Option<ZipWriter<BufWriter<File>>>,
    partial: PathBuf,
    target: PathBuf,
    checksums: BTreeMap<String, String>,
    sections: Vec<Section>,
}

impl ArchiveWriter {
    /// Writes beside the target and renames at the end, so a failure leaves no half archive.
    pub fn create(target: &Path) -> Result<Self, ExportError> {
        let mut partial = target.as_os_str().to_owned();
        partial.push(".part");
        let partial = PathBuf::from(partial);
        let file = File::create(&partial)?;
        Ok(Self {
            zip: Some(ZipWriter::new(BufWriter::new(file))),
            partial,
            target: target.to_owned(),
            checksums: BTreeMap::new(),
            sections: Vec::new(),
        })
    }

    pub fn add_json(
        &mut self,
        section: Section,
        value: &impl Serialize,
    ) -> Result<(), ExportError> {
        self.add_lines(section, |out| {
            serde_json::to_writer_pretty(&mut *out, value)?;
            Ok(())
        })
    }

    /// The content comes from `write`, which may stream it.
    pub fn add_lines(
        &mut self,
        section: Section,
        write: impl FnOnce(&mut dyn Write) -> Result<(), ExportError>,
    ) -> Result<(), ExportError> {
        let zip = self
            .zip
            .as_mut()
            .expect("an archive is written until finished");
        zip.start_file(section.file(), options())?;
        let mut hashing = Hashing {
            out: zip,
            hash: Sha256::new(),
        };
        write(&mut hashing)?;
        let checksum = hex(hashing.hash);
        self.checksums.insert(section.file().to_owned(), checksum);
        self.sections.push(section);
        Ok(())
    }

    pub fn finish(mut self, app_version: &str, created_at: i64) -> Result<(), ExportError> {
        let manifest = Manifest {
            schema_version: EXPORT_SCHEMA_VERSION,
            app_version: app_version.to_owned(),
            created_at,
            sections: std::mem::take(&mut self.sections),
            checksums: std::mem::take(&mut self.checksums),
        };
        let mut zip = self.zip.take().expect("an archive is finished once");
        zip.start_file(MANIFEST, options())?;
        serde_json::to_writer_pretty(&mut zip, &manifest)?;
        zip.finish()?.flush()?;
        fs::rename(&self.partial, &self.target)?;
        Ok(())
    }
}

impl Drop for ArchiveWriter {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.partial);
    }
}

fn options() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)
}

struct Hashing<'a, W: Write> {
    out: &'a mut W,
    hash: Sha256,
}

impl<W: Write> Write for Hashing<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let written = self.out.write(bytes)?;
        self.hash.update(&bytes[..written]);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

fn hex(hash: Sha256) -> String {
    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) struct ArchiveReader {
    zip: ZipArchive<File>,
    pub manifest: Manifest,
}

impl ArchiveReader {
    pub fn open(path: &Path) -> Result<Self, ExportError> {
        let mut zip = ZipArchive::new(File::open(path)?).map_err(|_| ExportError::NotAnExport)?;
        let bytes = read_entry(&mut zip, MANIFEST).map_err(|_| ExportError::NotAnExport)?;
        let manifest: Manifest =
            serde_json::from_slice(&bytes).map_err(|_| ExportError::NotAnExport)?;
        if manifest.schema_version > EXPORT_SCHEMA_VERSION {
            return Err(ExportError::NewerVersion);
        }
        Ok(Self { zip, manifest })
    }

    /// None for a section the file leaves out.
    pub fn read<T: DeserializeOwned>(
        &mut self,
        section: Section,
    ) -> Result<Option<T>, ExportError> {
        if !self.manifest.sections.contains(&section) {
            return Ok(None);
        }
        let name = section.file();
        let damaged = || ExportError::Damaged(name.to_owned());
        let bytes = read_entry(&mut self.zip, name).map_err(|_| damaged())?;
        let mut hash = Sha256::new();
        hash.update(&bytes);
        if self.manifest.checksums.get(name) != Some(&hex(hash)) {
            return Err(damaged());
        }
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| damaged())
    }
}

fn read_entry(zip: &mut ZipArchive<File>, name: &str) -> Result<Vec<u8>, ExportError> {
    let entry = zip.by_name(name)?;
    let mut bytes = Vec::new();
    entry.take(MOST_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST_BYTES {
        return Err(ExportError::Damaged(name.to_owned()));
    }
    Ok(bytes)
}
