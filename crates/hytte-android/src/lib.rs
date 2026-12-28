mod admin;
mod calendars;
#[cfg(target_os = "android")]
mod certificates;
mod editing;
mod failure;
mod google;
mod hytte;
mod inbox;
mod projects;
mod search;
mod settings;
mod subscriptions;
mod types;
mod views;

uniffi::setup_scaffolding!();
