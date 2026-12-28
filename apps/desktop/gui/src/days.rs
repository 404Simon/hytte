use hytte_client::core::Date;
use hytte_texts::start_of_week;
use jiff::ToSpan;

pub const WEEK: i32 = 7;

pub fn days(first: Date, count: i32) -> impl Iterator<Item = Date> {
    (0..count).map(move |index| first + index.days())
}

pub fn is_same_month(a: Date, b: Date) -> bool {
    (a.year(), a.month()) == (b.year(), b.month())
}

pub fn weeks_of_month(day: Date) -> Vec<Date> {
    let last = day.last_of_month();
    std::iter::successors(Some(start_of_week(day.first_of_month())), |week| {
        Some(*week + 1.week())
    })
    .take_while(|week| *week <= last)
    .collect()
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn a_month_is_shown_in_whole_weeks() {
        let weeks = weeks_of_month(date(2026, 3, 15));

        assert_eq!(weeks.first(), Some(&date(2026, 2, 23)));
        assert_eq!(weeks.last(), Some(&date(2026, 3, 30)));
        assert_eq!(weeks.len(), 6);
    }
}
