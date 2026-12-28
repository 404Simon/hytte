mod calendars;
#[cfg(target_os = "android")]
mod certificates;
mod editing;
mod failure;
mod hytte;
mod inbox;
mod projects;
mod search;
mod settings;
mod types;
mod views;

uniffi::setup_scaffolding!();
