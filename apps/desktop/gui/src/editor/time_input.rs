use jiff::civil::Time;
use rune::TextEdit;

pub struct TimeInput {
    pub edit: TextEdit,
    read: String,
}

impl TimeInput {
    pub fn new(shown: String) -> Self {
        Self {
            edit: TextEdit::new(shown.as_str()),
            read: shown,
        }
    }

    pub fn is_valid(&self) -> bool {
        parse_time(&self.edit.text).is_some()
    }

    pub fn typed(&mut self) -> Option<Time> {
        if self.edit.text == self.read {
            return None;
        }
        self.read.clone_from(&self.edit.text);
        parse_time(&self.read)
    }
}

fn parse_time(typed: &str) -> Option<Time> {
    let typed = typed.trim();
    let (hour, minute) = match typed.split_once([':', '.']) {
        Some(parts) => parts,
        None if typed.len() > 2 => typed.split_at_checked(typed.len() - 2)?,
        None => (typed, "0"),
    };
    Time::new(hour.parse().ok()?, minute.parse().ok()?, 0, 0).ok()
}

#[cfg(test)]
mod tests {
    use jiff::civil::time;

    use super::*;

    #[test]
    fn times_can_be_typed_in_short_forms() {
        for (typed, hour, minute) in [
            ("9", 9, 0),
            ("09:30", 9, 30),
            ("9.30", 9, 30),
            ("930", 9, 30),
            (" 1745 ", 17, 45),
        ] {
            assert_eq!(parse_time(typed), Some(time(hour, minute, 0, 0)), "{typed}");
        }
        for typed in ["", "25", "9:75", "noon", ":", "é1"] {
            assert_eq!(parse_time(typed), None, "{typed}");
        }
    }
}
