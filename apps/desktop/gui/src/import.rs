use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hytte_client::{Draft, Import, own_zone};
use hytte_texts::{Phrases, fill};
use rune::{El, FileDialogOptions, LaunchArgs, Tx};
use url::Url;

use crate::editor;
use crate::state::State;

const EXTENSIONS: [&str; 3] = ["ics", "ical", "vcs"];

#[derive(Clone)]
pub struct Queue {
    waiting: VecDeque<Draft>,
    count: usize,
    is_complete: bool,
}

impl Queue {
    pub fn next(&mut self) -> Option<Draft> {
        self.waiting.pop_front()
    }

    pub fn has_more(&self) -> bool {
        !self.waiting.is_empty()
    }

    pub fn notes(&self, phrases: &Phrases) -> Vec<String> {
        let texts = &phrases.texts.imports;
        let position = (self.count - self.waiting.len()).to_string();
        let count = self.count.to_string();
        let position = (self.count > 1).then(|| {
            fill(
                texts.position,
                &[("position", &position), ("count", &count)],
            )
        });
        let incomplete = (!self.is_complete).then(|| texts.incomplete.to_owned());
        position.into_iter().chain(incomplete).collect()
    }
}

pub fn read(files: &[PathBuf]) -> Import {
    let files = files.iter().map(|file| {
        let content = fs::read(file).unwrap_or_default();
        String::from_utf8_lossy(&content).into_owned()
    });
    Import::from_files(files, &own_zone())
}

pub fn files_in(args: &[OsString], folder: &Path) -> Vec<PathBuf> {
    let file = |arg: &OsString| match arg.to_str() {
        Some(link) if link.contains("://") => Url::parse(link).ok()?.to_file_path().ok(),
        _ => Some(folder.join(arg)),
    };
    args.iter().filter_map(file).collect()
}

pub fn launch(s: &mut State, launch: &LaunchArgs, _: &mut Tx) {
    let files = files_in(launch.args(), launch.cwd().unwrap_or_else(|| Path::new("")));
    if !files.is_empty() {
        s.import = Some(read(&files));
    }
}

pub fn choose(s: &mut State, tx: &mut Tx) {
    let title = s.phrases.texts.imports.open;
    let options = FileDialogOptions {
        title: title.to_owned(),
        ..Default::default()
    };
    tx.open_files(
        options.filter(title, &EXTENSIONS),
        |s: &mut State, chosen, tx| match chosen {
            Ok(Some(files)) => {
                s.dialog = None;
                s.import = Some(read(&files));
            }
            Ok(None) => {}
            Err(_) => s.toast(s.phrases.texts.errors.unexpected.to_owned(), tx),
        },
    );
}

pub fn accept_drops(root: El) -> El {
    root.on_drop_files(|s: &mut State, files, _| s.import = Some(read(files)))
        .accepts_drag(|s: &State, _| s.dialog.is_none())
        .accepts_extensions(&EXTENSIONS)
}

pub fn start_waiting(s: &mut State, tx: &mut Tx) -> bool {
    let is_ready = s.dialog.is_none() && !s.data.copy.projects.is_empty();
    let Some(import) = s.import.take_if(|_| is_ready) else {
        return false;
    };
    let Some(calendar) = s.data.copy.default_calendar() else {
        s.toast(s.phrases.texts.editor.no_calendar.to_owned(), tx);
        return true;
    };
    let events = import.events.iter();
    let waiting: VecDeque<_> = events
        .map(|event| Draft::imported(event, calendar.id, &s.zone))
        .collect();
    if waiting.is_empty() {
        s.toast(s.phrases.texts.imports.empty.to_owned(), tx);
        return true;
    }
    let queue = Queue {
        count: waiting.len(),
        waiting,
        is_complete: import.is_complete,
    };
    editor::open_next(s, queue, tx);
    true
}
