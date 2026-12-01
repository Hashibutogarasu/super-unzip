use std::fs::{self, File};
use std::io;
use std::path::Path;

use zip::ZipArchive;

use crate::encoding::NameDecoder;
use crate::error::{Error, Result};
use crate::path::sanitize;

pub fn extract(file: &Path, destination: &Path, password: Option<&str>) -> Result<()> {
    let mut archive = ZipArchive::new(File::open(file).map_err(|e| Error::io(file, e))?)?;

    let mut raw_names = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        raw_names.push(archive.by_index_raw(index)?.name_raw().to_vec());
    }
    let decoder = NameDecoder::detect(raw_names.iter().map(Vec::as_slice));

    for (index, raw_name) in raw_names.iter().enumerate() {
        let Some(relative) = sanitize(&decoder.decode(raw_name)) else {
            continue;
        };
        let target = destination.join(relative);

        let mut entry = match password {
            Some(password) => archive.by_index_decrypt(index, password.as_bytes())?,
            None => archive.by_index(index)?,
        };

        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|e| Error::io(&target, e))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        let mut output = File::create(&target).map_err(|e| Error::io(&target, e))?;
        io::copy(&mut entry, &mut output).map_err(|e| Error::io(&target, e))?;
    }

    Ok(())
}
