mod dates;
mod news;
mod people;
mod phrases;
mod texts;

pub use dates::{Dates, start_of_week, week_of};
pub use news::NewsText;
pub use people::Person;
pub use phrases::Phrases;
pub use texts::*;
