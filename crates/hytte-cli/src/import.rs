use std::path::PathBuf;

use anyhow::Context;
use hytte_desktop_core::window;

pub fn open(files: &[PathBuf]) -> anyhow::Result<()> {
    let files = files.iter().map(|file| {
        file.canonicalize()
            .with_context(|| file.display().to_string())
    });
    let files = files.collect::<Result<Vec<_>, _>>()?;
    window()?
        .args(files)
        .spawn()
        .context("the window cannot be opened")?;
    Ok(())
}
