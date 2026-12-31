#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    reason = "a failing test helper should panic"
)]

mod auth;
mod band;
mod calendars;
mod changes;
mod client;
mod contract;
mod event_exceptions;
mod event_people;
mod events;
mod feed;
mod gateway;
mod google;
mod inbox;
mod invite_email;
mod invites;
mod login_limit;
mod monitoring;
mod origin;
mod password_reset;
mod preferences;
mod project_invites;
mod project_members;
mod projects;
mod push;
mod serve;
mod server;
mod sidebar;
mod smtp;
mod subscriptions;
mod trash;
mod users;
mod web;
