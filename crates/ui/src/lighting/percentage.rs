pub fn format(value: u8) -> String {
    format!("{:.2}", f64::from(value) * 100.0 / 255.0)
}

pub fn parse(text: &str) -> Option<u8> {
    let percent = text.trim().parse::<f64>().ok()?;
    if !percent.is_finite() || !(0.0..=100.0).contains(&percent) {
        return None;
    }
    Some(if percent == 0.0 {
        0
    } else {
        (percent * 255.0 / 100.0).round().max(1.0) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_entry_preserves_every_hardware_level() {
        for value in 0..=255 {
            assert_eq!(parse(&format(value)), Some(value));
        }
    }

    #[test]
    fn only_zero_is_off_and_low_percentages_keep_the_first_nonzero_level() {
        assert_eq!(parse("0.00"), Some(0));
        assert_eq!(parse("0.01"), Some(1));
        assert_eq!(parse("0.39"), Some(1));
        assert_eq!(parse("0.78"), Some(2));
        assert_eq!(parse("100.00"), Some(255));
    }

    #[test]
    fn incomplete_and_out_of_range_entries_are_not_brightness_edits() {
        for text in ["", ".", "-1", "100.01", "NaN", "inf", "1e999"] {
            assert_eq!(parse(text), None);
        }
    }
}
