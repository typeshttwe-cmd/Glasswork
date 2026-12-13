//! Weather from Open-Meteo (free, no API key). Only the coordinates of the
//! city the user typed are sent. Results are cached for 15 minutes.

use glasswork_core::extensions::url_encode;
use glasswork_core::Settings;
use glasswork_win as win;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

static CACHE: LazyLock<Mutex<Option<(String, Instant, Value)>>> = LazyLock::new(Default::default);

/// WMO weather code → (description, icon key).
pub fn describe(code: i64, day: bool) -> (&'static str, &'static str) {
    match code {
        0 => ("Clear", if day { "sun" } else { "moon" }),
        1 => ("Mostly Clear", if day { "sun" } else { "moon" }),
        2 => (
            "Partly Cloudy",
            if day { "cloud-sun" } else { "cloud-moon" },
        ),
        3 => ("Cloudy", "cloud"),
        45 | 48 => ("Fog", "fog"),
        51 | 53 | 55 | 56 | 57 => ("Drizzle", "drizzle"),
        61 | 63 | 80 | 81 => ("Rain", "rain"),
        65 | 82 => ("Heavy Rain", "rain"),
        66 | 67 => ("Freezing Rain", "sleet"),
        71 | 73 | 75 | 77 | 85 | 86 => ("Snow", "snow"),
        95 | 96 | 99 => ("Thunderstorm", "storm"),
        _ => ("—", "cloud"),
    }
}

pub fn current(s: &Settings, force: bool) -> Result<Value, String> {
    let (Some(lat), Some(lon)) = (s.weather.latitude, s.weather.longitude) else {
        return Ok(json!({"configured": false}));
    };
    let key = format!("{lat:.3},{lon:.3},{}", s.weather.fahrenheit);
    if !force {
        if let Some((k, t, v)) = CACHE.lock().as_ref() {
            if *k == key && t.elapsed() < Duration::from_secs(900) {
                return Ok(v.clone());
            }
        }
    }
    win::com_init_mta();
    let unit = if s.weather.fahrenheit {
        "&temperature_unit=fahrenheit&wind_speed_unit=mph"
    } else {
        ""
    };
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m,relative_humidity_2m\
         &hourly=temperature_2m,weather_code,is_day&daily=temperature_2m_max,temperature_2m_min,weather_code\
         &forecast_days=6&forecast_hours=12&timezone=auto{unit}"
    );
    let raw: Value =
        serde_json::from_str(&win::http::get_string(&url)?).map_err(|e| e.to_string())?;
    let cur = &raw["current"];
    let day = cur["is_day"].as_i64().unwrap_or(1) == 1;
    let (desc, icon) = describe(cur["weather_code"].as_i64().unwrap_or(0), day);
    let hourly: Vec<Value> = (0..12)
        .filter_map(|i| {
            let t = raw["hourly"]["time"][i].as_str()?;
            let code = raw["hourly"]["weather_code"][i].as_i64().unwrap_or(0);
            let d = raw["hourly"]["is_day"][i].as_i64().unwrap_or(1) == 1;
            Some(json!({
                "time": t.get(11..16).unwrap_or(t),
                "temp": raw["hourly"]["temperature_2m"][i].as_f64()?.round(),
                "icon": describe(code, d).1,
            }))
        })
        .collect();
    let daily: Vec<Value> = (0..6)
        .filter_map(|i| {
            let code = raw["daily"]["weather_code"][i].as_i64().unwrap_or(0);
            Some(json!({
                "date": raw["daily"]["time"][i].as_str()?,
                "max": raw["daily"]["temperature_2m_max"][i].as_f64()?.round(),
                "min": raw["daily"]["temperature_2m_min"][i].as_f64()?.round(),
                "icon": describe(code, true).1,
                "desc": describe(code, true).0,
            }))
        })
        .collect();
    let v = json!({
        "configured": true,
        "city": s.weather.city,
        "temp": cur["temperature_2m"].as_f64().map(f64::round),
        "feels": cur["apparent_temperature"].as_f64().map(f64::round),
        "humidity": cur["relative_humidity_2m"].as_f64(),
        "wind": cur["wind_speed_10m"].as_f64().map(f64::round),
        "desc": desc,
        "icon": icon,
        "unit": if s.weather.fahrenheit { "°F" } else { "°C" },
        "high": daily.first().map(|d| d["max"].clone()),
        "low": daily.first().map(|d| d["min"].clone()),
        "hourly": hourly,
        "daily": daily,
    });
    *CACHE.lock() = Some((key, Instant::now(), v.clone()));
    Ok(v)
}

pub fn geocode(name: &str) -> Result<Value, String> {
    if name.trim().len() < 2 {
        return Ok(json!([]));
    }
    win::com_init_mta();
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=6&language=en&format=json",
        url_encode(name.trim())
    );
    let raw: Value =
        serde_json::from_str(&win::http::get_string(&url)?).map_err(|e| e.to_string())?;
    let list: Vec<Value> = raw["results"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| {
            json!({
                "name": r["name"],
                "region": r["admin1"],
                "country": r["country"],
                "latitude": r["latitude"],
                "longitude": r["longitude"],
            })
        })
        .collect();
    Ok(Value::Array(list))
}
