#![expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "a failing test helper should panic"
)]

mod fixture;
mod imports;
mod occurrences;
mod order;
mod reminders;
mod search;
