//! Unit conversion for Spotlight: "5 km to mi", "100f in c", "3.5 gb to mb",
//! "2h 30m in minutes". Offline and exact factors; currencies are not
//! included (they need live rates).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dim {
    Length,
    Mass,
    Volume,
    Data,
    Time,
    Speed,
    Area,
    Energy,
    Pressure,
}

/// (names, dimension, factor to the base unit). Temperatures are handled
/// separately because they have offsets.
const UNITS: &[(&[&str], Dim, f64)] = &[
    (
        &[
            "mm",
            "millimeter",
            "millimeters",
            "millimetre",
            "millimetres",
        ],
        Dim::Length,
        0.001,
    ),
    (
        &[
            "cm",
            "centimeter",
            "centimeters",
            "centimetre",
            "centimetres",
        ],
        Dim::Length,
        0.01,
    ),
    (
        &["m", "meter", "meters", "metre", "metres"],
        Dim::Length,
        1.0,
    ),
    (
        &["km", "kilometer", "kilometers", "kilometre", "kilometres"],
        Dim::Length,
        1000.0,
    ),
    (&["in", "inch", "inches", "\""], Dim::Length, 0.0254),
    (&["ft", "foot", "feet", "'"], Dim::Length, 0.3048),
    (&["yd", "yard", "yards"], Dim::Length, 0.9144),
    (&["mi", "mile", "miles"], Dim::Length, 1609.344),
    (
        &["nmi", "nautical mile", "nautical miles"],
        Dim::Length,
        1852.0,
    ),
    (&["mg", "milligram", "milligrams"], Dim::Mass, 0.001),
    (&["g", "gram", "grams"], Dim::Mass, 1.0),
    (
        &["kg", "kilogram", "kilograms", "kilo", "kilos"],
        Dim::Mass,
        1000.0,
    ),
    (
        &["t", "tonne", "tonnes", "ton", "tons"],
        Dim::Mass,
        1_000_000.0,
    ),
    (&["oz", "ounce", "ounces"], Dim::Mass, 28.349523125),
    (&["lb", "lbs", "pound", "pounds"], Dim::Mass, 453.59237),
    (&["st", "stone", "stones"], Dim::Mass, 6350.29318),
    (
        &[
            "ml",
            "milliliter",
            "milliliters",
            "millilitre",
            "millilitres",
        ],
        Dim::Volume,
        0.001,
    ),
    (&["cl", "centiliter", "centiliters"], Dim::Volume, 0.01),
    (
        &["l", "liter", "liters", "litre", "litres"],
        Dim::Volume,
        1.0,
    ),
    (&["m3", "cubic meter", "cubic meters"], Dim::Volume, 1000.0),
    (
        &["tsp", "teaspoon", "teaspoons"],
        Dim::Volume,
        0.00492892159375,
    ),
    (
        &["tbsp", "tablespoon", "tablespoons"],
        Dim::Volume,
        0.01478676478125,
    ),
    (
        &["floz", "fl oz", "fluid ounce", "fluid ounces"],
        Dim::Volume,
        0.0295735295625,
    ),
    (&["cup", "cups"], Dim::Volume, 0.2365882365),
    (&["pt", "pint", "pints"], Dim::Volume, 0.473176473),
    (&["qt", "quart", "quarts"], Dim::Volume, 0.946352946),
    (&["gal", "gallon", "gallons"], Dim::Volume, 3.785411784),
    (&["bit", "bits"], Dim::Data, 0.125),
    (&["b", "byte", "bytes"], Dim::Data, 1.0),
    (&["kb", "kilobyte", "kilobytes"], Dim::Data, 1e3),
    (&["mb", "megabyte", "megabytes"], Dim::Data, 1e6),
    (&["gb", "gigabyte", "gigabytes"], Dim::Data, 1e9),
    (&["tb", "terabyte", "terabytes"], Dim::Data, 1e12),
    (&["kib", "kibibyte", "kibibytes"], Dim::Data, 1024.0),
    (&["mib", "mebibyte", "mebibytes"], Dim::Data, 1048576.0),
    (&["gib", "gibibyte", "gibibytes"], Dim::Data, 1073741824.0),
    (
        &["tib", "tebibyte", "tebibytes"],
        Dim::Data,
        1099511627776.0,
    ),
    (&["ms", "millisecond", "milliseconds"], Dim::Time, 0.001),
    (&["s", "sec", "secs", "second", "seconds"], Dim::Time, 1.0),
    (&["min", "mins", "minute", "minutes"], Dim::Time, 60.0),
    (&["h", "hr", "hrs", "hour", "hours"], Dim::Time, 3600.0),
    (&["d", "day", "days"], Dim::Time, 86400.0),
    (&["wk", "week", "weeks"], Dim::Time, 604800.0),
    (&["yr", "year", "years"], Dim::Time, 31557600.0),
    (&["m/s", "mps"], Dim::Speed, 1.0),
    (&["km/h", "kmh", "kph"], Dim::Speed, 1.0 / 3.6),
    (&["mph"], Dim::Speed, 0.44704),
    (&["kn", "knot", "knots"], Dim::Speed, 1852.0 / 3600.0),
    (
        &["m2", "sq m", "square meter", "square meters"],
        Dim::Area,
        1.0,
    ),
    (
        &["km2", "sq km", "square kilometer", "square kilometers"],
        Dim::Area,
        1e6,
    ),
    (
        &["ft2", "sq ft", "square foot", "square feet"],
        Dim::Area,
        0.09290304,
    ),
    (&["ha", "hectare", "hectares"], Dim::Area, 10000.0),
    (&["acre", "acres"], Dim::Area, 4046.8564224),
    (&["j", "joule", "joules"], Dim::Energy, 1.0),
    (&["kj", "kilojoule", "kilojoules"], Dim::Energy, 1000.0),
    (&["cal", "calorie", "calories"], Dim::Energy, 4.184),
    (
        &["kcal", "kilocalorie", "kilocalories"],
        Dim::Energy,
        4184.0,
    ),
    (&["wh", "watt hour", "watt hours"], Dim::Energy, 3600.0),
    (
        &["kwh", "kilowatt hour", "kilowatt hours"],
        Dim::Energy,
        3.6e6,
    ),
    (&["pa", "pascal", "pascals"], Dim::Pressure, 1.0),
    (&["kpa"], Dim::Pressure, 1000.0),
    (&["bar", "bars"], Dim::Pressure, 100000.0),
    (&["psi"], Dim::Pressure, 6894.757293168),
    (&["atm"], Dim::Pressure, 101325.0),
];

const TEMPS: &[(&[&str], &str)] = &[
    (&["c", "°c", "celsius", "degc"], "°C"),
    (&["f", "°f", "fahrenheit", "degf"], "°F"),
    (&["k", "kelvin"], "K"),
];

enum U {
    Lin(Dim, f64, &'static str),
    Temp(&'static str),
}

fn find(name: &str) -> Option<U> {
    let n = name.trim().to_lowercase();
    for (names, sym) in TEMPS {
        if names.contains(&n.as_str()) {
            return Some(U::Temp(sym));
        }
    }
    for (names, dim, f) in UNITS {
        if names.contains(&n.as_str()) {
            return Some(U::Lin(*dim, *f, names[0]));
        }
    }
    None
}

fn to_kelvin(v: f64, sym: &str) -> f64 {
    match sym {
        "°C" => v + 273.15,
        "°F" => (v - 32.0) * 5.0 / 9.0 + 273.15,
        _ => v,
    }
}

fn from_kelvin(k: f64, sym: &str) -> f64 {
    match sym {
        "°C" => k - 273.15,
        "°F" => (k - 273.15) * 9.0 / 5.0 + 32.0,
        _ => k,
    }
}

/// Splits "5.5km" / "5.5 km" into (5.5, "km").
fn split_amount(s: &str) -> Option<(f64, String)> {
    let s = s.trim();
    let end = s
        .char_indices()
        .find(|(i, c)| {
            !(c.is_ascii_digit() || *c == '.' || *c == ',' || (*i == 0 && (*c == '-' || *c == '+')))
        })
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    if end == 0 {
        return None;
    }
    let num: f64 = s[..end].replace(',', "").parse().ok()?;
    let unit = s[end..].trim().to_string();
    if unit.is_empty() {
        return None;
    }
    Some((num, unit))
}

/// A whole conversion: the number, the target unit symbol and a readable
/// line like "5 km = 3.10686 mi".
#[derive(Debug, Clone, PartialEq)]
pub struct Conversion {
    pub value: f64,
    pub unit: String,
    pub text: String,
}

fn fmt(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    let s = if !(1e-4..1e12).contains(&a) {
        format!("{v:.4e}")
    } else {
        let decimals = if a >= 1000.0 {
            2
        } else if a >= 1.0 {
            4
        } else {
            6
        };
        let s = format!("{v:.decimals$}");
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        s
    };
    s
}

/// Parses "<amount> <unit> (to|in|as|>) <unit>".
pub fn convert(q: &str) -> Option<Conversion> {
    let lower = q.trim().to_lowercase();
    let (left, right) = [" to ", " in ", " as ", " -> ", " > "]
        .iter()
        .find_map(|sep| lower.split_once(sep))?;
    let (amount, from_name) = split_amount(left)?;
    let from = find(&from_name)?;
    let to = find(right)?;
    let (value, unit, from_sym) = match (from, to) {
        (U::Temp(a), U::Temp(b)) => (
            from_kelvin(to_kelvin(amount, a), b),
            b.to_string(),
            a.to_string(),
        ),
        (U::Lin(da, fa, sa), U::Lin(db, fb, sb)) if da == db => {
            (amount * fa / fb, sb.to_string(), sa.to_string())
        }
        _ => return None,
    };
    Some(Conversion {
        value,
        text: format!("{} {} = {} {}", fmt(amount), from_sym, fmt(value), unit),
        unit,
    })
}

/// The number alone, formatted like the readable line.
pub fn format_value(v: f64) -> String {
    fmt(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn val(q: &str) -> f64 {
        convert(q)
            .unwrap_or_else(|| panic!("no conversion for {q}"))
            .value
    }

    #[test]
    fn lengths_and_masses() {
        assert!((val("5 km to mi") - 3.10685596).abs() < 1e-6);
        assert!((val("12in in cm") - 30.48).abs() < 1e-9);
        assert!((val("1 lb to g") - 453.59237).abs() < 1e-9);
    }

    #[test]
    fn temperatures_with_offsets() {
        assert!((val("100 c to f") - 212.0).abs() < 1e-9);
        assert!((val("32f to c")).abs() < 1e-9);
        assert!((val("0 k to c") + 273.15).abs() < 1e-9);
    }

    #[test]
    fn data_sizes_decimal_and_binary() {
        assert!((val("1 gb to mb") - 1000.0).abs() < 1e-9);
        assert!((val("1 gib to mib") - 1024.0).abs() < 1e-9);
        assert!((val("8 bits to bytes") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn mismatched_or_unknown_units_are_rejected() {
        assert!(convert("5 km to kg").is_none());
        assert!(convert("5 apples to pears").is_none());
        assert!(convert("hello to world").is_none());
        assert!(convert("timer 5m").is_none());
    }

    #[test]
    fn readable_line() {
        assert_eq!(convert("2 h in min").unwrap().text, "2 h = 120 min");
    }
}
