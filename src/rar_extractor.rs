use std::path::Path;

use unrar::Archive;

use crate::error::Result;

pub fn extract(file: &Path, destination: &Path, password: Option<&str>) -> Result<()> {
    let archive = match password {
        Some(password) => Archive::with_password(file, password),
        None => Archive::new(file),
    };
    let mut cursor = archive.open_for_processing()?;

    while let Some(header) = cursor.read_header()? {
        cursor = if header.entry().is_file() {
            header.extract_with_base(destination)?
        } else {
            header.skip()?
        };
    }

    Ok(())
}
