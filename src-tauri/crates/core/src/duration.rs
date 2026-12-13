//! Parses timer durations typed in Spotlight or the island:
//! "5m", "1h 30m", "90s", "2:30", "1:00:00", "25" (minutes), "5 min".

pub fn parse_duration_secs(input: &str) -> Option<u64> {
    let s = input.trim().to_lowercase();
    if s.is_empty() {
        return None;
    }
    if s.contains(':') {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() > 3 || parts.iter().any(|p| p.is_empty()) {
            return None;
        }
        let mut total = 0u64;
        for p in &parts {
            total = total * 60 + p.trim().parse::<u64>().ok()?;
        }
        return (total > 0).then_some(total);
    }
    if let Ok(n) = s.parse::<f64>() {
        return (n > 0.0 && n <= 24.0 * 60.0).then(|| (n * 60.0).round() as u64);
    }
    let mut total = 0f64;
    let mut num = String::new();
    let mut unit = String::new();
    let mut any = false;
    let flush =
        |num: &mut String, unit: &mut String, total: &mut f64, any: &mut bool| -> Option<()> {
            if num.is_empty() {
                return if unit.is_empty() { Some(()) } else { None };
            }
            let n: f64 = num.parse().ok()?;
            let mult = match unit.as_str() {
                "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
                "m" | "min" | "mins" | "minute" | "minutes" | "" => 60.0,
                "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
                _ => return None,
            };
            *total += n * mult;
            *any = true;
            num.clear();
            unit.clear();
            Some(())
        };
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            if !unit.is_empty() {
                flush(&mut num, &mut unit, &mut total, &mut any)?;
            }
            num.push(c);
        } else if c.is_alphabetic() {
            unit.push(c);
        } else if c.is_whitespace() {
            continue;
        } else {
            return None;
        }
    }
    flush(&mut num, &mut unit, &mut total, &mut any)?;
    (any && (1.0..=86_400.0 * 2.0).contains(&total)).then(|| total.round() as u64)
}

pub fn format_clock(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_duration_secs("5m"), Some(300));
        assert_eq!(parse_duration_secs("1h 30m"), Some(5400));
        assert_eq!(parse_duration_secs("1h30m15s"), Some(5415));
        assert_eq!(parse_duration_secs("90s"), Some(90));
        assert_eq!(parse_duration_secs("2:30"), Some(150));
        assert_eq!(parse_duration_secs("1:00:00"), Some(3600));
        assert_eq!(parse_duration_secs("25"), Some(1500));
        assert_eq!(parse_duration_secs("5 min"), Some(300));
        assert_eq!(parse_duration_secs("1.5h"), Some(5400));
        for bad in ["", "abc", "5x", "0", ":", "1::2", "-5m", "m"] {
            assert_eq!(parse_duration_secs(bad), None, "{bad}");
        }
    }

    #[test]
    fn formats() {
        assert_eq!(format_clock(65), "1:05");
        assert_eq!(format_clock(3725), "1:02:05");
    }
}
