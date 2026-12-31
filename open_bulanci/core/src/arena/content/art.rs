use super::format::Entries;
use anyhow::{ensure, Context, Result};

pub(super) const MAX_EDGE: u32 = 8192;

fn check_image(data: &[u8]) -> Result<()> {
    let mut decoder = png::Decoder::new(data);
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.ignore_checksums(false);
    let mut reader = decoder.read_info()?;
    let info = reader.info();
    ensure!(
        info.width <= MAX_EDGE && info.height <= MAX_EDGE,
        "arena texture exceeds {MAX_EDGE} pixels on an axis"
    );
    ensure!(
        info.animation_control.is_none(),
        "expected a static texture"
    );
    while reader.next_interlaced_row()?.is_some() {}
    reader.finish()?;
    Ok(())
}

pub(super) fn validate(files: &Entries) -> Result<()> {
    for (name, data) in files {
        if name.ends_with(".png") || data.starts_with(b"\x89PNG\r\n\x1a\n") {
            check_image(data).with_context(|| format!("invalid PNG {name}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::content::{active, format, Library};

    #[test]
    fn malformed_pixels_are_rejected_after_a_valid_pack_checksum() -> Result<()> {
        let path = "studio/actors.png";
        let mut files = active().assets.clone();
        let data = &files[path];
        check_image(data)?;
        assert!(check_image(&data[..data.len() - 12]).is_err());
        let mut bad = data.to_vec();
        let idat = bad.windows(4).position(|w| w == b"IDAT").unwrap();
        bad[idat + 8] ^= 0x80;
        assert!(check_image(&bad).is_err());
        files.insert(path.into(), bad.into());
        let bytes = format::encode(&files)?;
        let error = Library::open(bytes.into(), true).err().unwrap();
        assert!(error.to_string().contains(path), "{error:#}");
        Ok(())
    }
}
