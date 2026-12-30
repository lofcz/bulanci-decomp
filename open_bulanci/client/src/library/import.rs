use super::{MapLibrary, CZECH};
use anyhow::{ensure, Context, Result};
use bulanci_core::eap::{Archive, MAX_ARCHIVE};
use bulanci_core::levels::LevelDescriptor;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::Arc;

impl MapLibrary {
    pub(crate) fn import_map(
        &mut self,
        mut file: impl Read,
        folder: &Path,
    ) -> Result<LevelDescriptor> {
        let mut bytes = Vec::new();
        file.by_ref()
            .take(MAX_ARCHIVE as u64)
            .read_to_end(&mut bytes)?;
        ensure!(file.read(&mut [0])? == 0, "Mapa je příliš velká.");
        let bytes = Arc::new(bytes);
        let (archive, _) = Archive::parse_shared(&bytes).context("Neplatný soubor mapy.")?;
        let level = archive.describe_level(CZECH)?;
        archive.level_source()?;
        let path = self
            .paths
            .get(&level.key)
            .filter(|path| path.is_file())
            .cloned()
            .unwrap_or_else(|| folder.join(format!("{:08x}.eap", level.key)));
        if path.exists() {
            ensure!(
                identical(&bytes, &path)?,
                "Jiná mapa má stejný identifikátor."
            );
        } else {
            fs::create_dir_all(folder)?;
            let mut destination = File::create_new(&path)?;
            if let Err(error) = destination
                .write_all(&bytes)
                .and_then(|_| destination.sync_all())
            {
                drop(destination);
                let _ = fs::remove_file(&path);
                return Err(error.into());
            }
        }
        self.paths.insert(level.key, path);
        Ok(level)
    }
}

fn identical(mut bytes: &[u8], path: &Path) -> Result<bool> {
    let mut existing = BufReader::new(File::open(path)?);
    loop {
        let buf = existing.fill_buf()?;
        if buf.is_empty() {
            return Ok(bytes.is_empty());
        }
        let Some(rest) = bytes.strip_prefix(buf) else {
            return Ok(false);
        };
        bytes = rest;
        let consumed = buf.len();
        existing.consume(consumed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn importing_a_damaged_map_cannot_replace_a_file_or_create_a_catalog_entry() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "bulanci-import-{}-{}",
            std::process::id(),
            fastrand::u32(..)
        ));
        fs::create_dir(&dir)?;
        let mut maps = MapLibrary::default();
        for bytes in [&b""[..], &b"GZIP"[..], &b"unknown"[..]] {
            assert!(maps.import_map(bytes, &dir).is_err());
        }
        assert!(maps.paths.is_empty() && fs::read_dir(&dir)?.next().is_none());
        let installed = dir.join("level.eap");
        let mut data = vec![1; 16384];
        fs::write(&installed, &data)?;
        assert!(identical(&data, &installed)?);
        assert!(!identical(&data[1..], &installed)?);
        data.push(1);
        assert!(!identical(&data, &installed)?);
        data.remove(0);
        data[8192] = 0;
        assert!(!identical(&data, &installed)?);
        fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
