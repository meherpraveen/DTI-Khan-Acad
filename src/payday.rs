//! A short cash-flow rehearsal. Keep edits in component memory only.
//! All amounts are whole rupees. Never round up a daily spending limit.
pub const BILL: i64 = 3_000;
pub const DAILY_PURCHASE: i64 = 150;
pub const EXAMPLE: [&str; 4] = ["30000", "18000", "6000", "30"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub cash: i64,
    pub bills: i64,
    pub savings: i64,
    pub days: i64,
    pub repair: i64,
}

// Accept keyboards using the scripts supported by our language picker.
// Reject signs, decimals, invalid grouping and overlong numbers. Never
// silently drop an invalid digit or treat a missing bill as zero.
pub fn amount(value: &str) -> Option<i64> {
    let value = value.trim();
    let raw = value.strip_prefix('₹').unwrap_or(value).trim();
    if raw.len() > 36 {
        return None;
    }
    let mut digits = String::new();
    for ch in raw.chars() {
        if ch == ',' {
            digits.push(',');
            continue;
        }
        let n = [
            0x30, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66,
        ]
        .into_iter()
        .find_map(|zero| (ch as u32).checked_sub(zero).filter(|&v| v < 10))?;
        digits.push(char::from_digit(n, 10)?);
    }
    let plain = digits.replace(',', "");
    if plain.len() > 8 {
        return None;
    }
    let n = plain.parse().ok()?;
    if digits.contains(',') && Some(digits.as_str()) != rupees(n).strip_prefix('₹') {
        return None;
    }
    Some(n)
}

pub fn parse_fields(input: &[String; 4]) -> [Option<i64>; 4] {
    let mut values = input.each_ref().map(|s| amount(s));
    values[3] = values[3].filter(|n| (1..=31).contains(n) && !input[3].contains('₹'));
    values
}

impl Plan {
    pub fn calculate(values: [Option<i64>; 4], surprise: bool) -> Option<Self> {
        let [cash, bills, savings, days] = values;
        Some(Self {
            cash: cash?,
            bills: bills?,
            savings: savings?,
            days: days.filter(|n| (1..=31).contains(n))?,
            repair: if surprise { BILL } else { 0 },
        })
    }
    pub fn left(self) -> i64 {
        self.cash - self.bills - self.savings - self.repair
    }
    pub fn daily(self) -> i64 {
        self.left().max(0) / self.days
    }
    pub fn fits(self) -> bool {
        self.left() >= DAILY_PURCHASE * self.days
    }
    pub fn next(self) -> &'static str {
        if self.left() < 0 {
            "budget"
        } else if self.savings == 0 || self.repair > 0 {
            "investing"
        } else {
            "payments"
        }
    }
}

pub fn rupees(value: i64) -> String {
    let raw = value.unsigned_abs().to_string();
    let mut output = String::from("₹");
    for (i, c) in raw.chars().enumerate() {
        let left = raw.len() - i;
        if i > 0 && left >= 3 && left % 2 == 1 {
            output.push(',')
        }
        output.push(c);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(steps: [&str; 4], surprise: bool) -> Option<Plan> {
        Plan::calculate(parse_fields(&steps.map(String::from)), surprise)
    }
    #[test]
    fn example_surprise_and_boundary() {
        let p = plan(EXAMPLE, false).unwrap();
        assert_eq!((p.left(), p.daily(), p.fits()), (6000, 200, true));
        let other = plan(EXAMPLE, true).unwrap();
        assert_eq!(
            (other.left(), other.daily(), other.fits()),
            (3000, 100, false)
        );
        assert_eq!(p.next(), "payments");
        assert_eq!(other.next(), "investing");
        assert!(plan(["4500", "0", "0", "30"], false).unwrap().fits());
        assert!(!plan(["4499", "0", "0", "30"], false).unwrap().fits());
    }
    #[test]
    fn cash_is_conserved_without_negative_allowances() {
        for d in 1..=31 {
            for balance in [-7000, 0, 1, 499, 500, 30_000, 99_999_999] {
                let p = plan(
                    [
                        &balance.max(0i64).to_string(),
                        &(-balance).max(0).to_string(),
                        "0",
                        &d.to_string(),
                    ],
                    false,
                )
                .unwrap();
                assert_eq!(p.left(), balance);
                let remainder = balance.max(0) - d * p.daily();
                assert!(p.daily() >= 0 && (0..d).contains(&remainder));
            }
        }
    }
    #[test]
    fn indian_script_input_is_unambiguous() {
        for digits in ["१२", "১২", "੧੨", "૧૨", "୧୨", "௧௨", "౧౨", "೧೨", "൧൨"]
        {
            assert_eq!(amount(digits), Some(12))
        }
        assert_eq!(amount("₹ १,००,०००"), Some(100000));
        for invalid in [
            "",
            " ",
            ",200",
            "3,50",
            "₹₹30",
            "-1",
            "2e3",
            "1.2",
            "100000000",
            "abc",
        ] {
            assert!(plan(["25000", invalid, "5000", "30"], false).is_none())
        }
        for invalid in ["0", "32", "₹2", "-7", ""] {
            assert!(plan(["0", "0", "0", invalid], false).is_none())
        }
        let gap = plan(["0", "18000", "0", "10"], true).unwrap();
        assert_eq!((gap.left(), gap.daily(), gap.next()), (-21000, 0, "budget"));
    }
}
