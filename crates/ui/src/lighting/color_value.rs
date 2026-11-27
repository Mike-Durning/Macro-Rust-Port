#[derive(Clone, Copy)]
pub enum ColorFormat {
    Rgb,
    Hex,
}

impl ColorFormat {
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Rgb => "R,G,B",
            Self::Hex => "#RRGGBB",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Rgb => "RGB color",
            Self::Hex => "Hex color",
        }
    }

    pub fn copy_label(self) -> &'static str {
        match self {
            Self::Rgb => "Copy RGB color",
            Self::Hex => "Copy hex color",
        }
    }

    pub fn validation(self) -> &'static str {
        match self {
            Self::Rgb => "Use RGB values from 0 to 255, such as 111, 168, 255.",
            Self::Hex => "Use a hex color such as #6FA8FF.",
        }
    }

    pub fn display(self, hex: &str) -> String {
        match self {
            Self::Hex => hex.to_ascii_uppercase(),
            Self::Rgb => {
                let rgb = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
                format!("{},{},{}", (rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255)
            }
        }
    }

    pub fn clipboard(self, hex: &str) -> String {
        match self {
            Self::Rgb => format!("rgb({})", self.display(hex).replace(',', ", ")),
            Self::Hex => self.display(hex),
        }
    }

    pub fn normalize(self, text: &str) -> Option<String> {
        match self {
            Self::Hex => normalize_hex(text),
            Self::Rgb => normalize_rgb(text),
        }
    }
}

fn normalize_hex(text: &str) -> Option<String> {
    let text = text.trim();
    let digits = text.strip_prefix('#').unwrap_or(text);
    if !matches!(digits.len(), 3 | 6) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let digits = if digits.len() == 3 {
        digits.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        digits.to_string()
    };
    Some(format!("#{}", digits.to_ascii_uppercase()))
}

fn normalize_rgb(text: &str) -> Option<String> {
    let text = text.trim().to_ascii_lowercase();
    let text = if text.starts_with("rgb(") {
        text.strip_prefix("rgb(")?.strip_suffix(')')?.trim()
    } else {
        &text
    };
    let channels: Vec<_> = if text.contains(',') {
        text.split(',').map(str::trim).collect()
    } else {
        text.split_whitespace().collect()
    };
    if channels.len() != 3 {
        return None;
    }
    let mut rgb = [0u8; 3];
    for (value, channel) in rgb.iter_mut().zip(channels) {
        if channel.is_empty() || !channel.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *value = channel.parse().ok()?;
    }
    Some(format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]))
}

#[cfg(test)]
mod tests {
    use super::ColorFormat::{Hex, Rgb};

    #[test]
    fn copied_and_pasted_hex_codes_have_one_canonical_form() {
        for (text, expected) in [
            ("#aBcDeF", "#ABCDEF"),
            ("  00ff00\n", "#00FF00"),
            ("#f0a", "#FF00AA"),
            ("fff", "#FFFFFF"),
        ] {
            assert_eq!(Hex.normalize(text).as_deref(), Some(expected));
        }
    }

    #[test]
    fn partial_or_invalid_hex_colors_cannot_be_applied() {
        for text in [
            "",
            "#",
            "#12",
            "#1234",
            "#12345678",
            "##FFFFFF",
            "#GG0000",
            "red",
            "#ＦＦＦ",
        ] {
            assert_eq!(Hex.normalize(text), None);
        }
    }

    #[test]
    fn rgb_clipboard_text_round_trips_with_hex() {
        assert_eq!(Rgb.display("#6FA8FF"), "111,168,255");
        assert_eq!(Rgb.clipboard("#6FA8FF"), "rgb(111, 168, 255)");
        assert_eq!(Hex.clipboard("#6fa8ff"), "#6FA8FF");
        for text in [
            "111, 168, 255",
            "rgb(111, 168, 255)",
            "RGB(111,168,255)",
            " 111 168 255 ",
        ] {
            assert_eq!(Rgb.normalize(text).as_deref(), Some("#6FA8FF"));
        }
        assert_eq!(Rgb.normalize("0, 0, 0").as_deref(), Some("#000000"));
    }

    #[test]
    fn incomplete_or_out_of_range_rgb_cannot_be_applied() {
        for text in [
            "",
            "1,2",
            "1,,2,3",
            "1,2,3,4",
            "-1,0,0",
            "256,0,0",
            "0.5,0,0",
            "rgb(1,2,3",
            "rgba(1,2,3,1)",
            "1%,2%,3%",
        ] {
            assert_eq!(Rgb.normalize(text), None);
        }
    }
}
