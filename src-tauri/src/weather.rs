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
         &current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m,relative_humidity_2m,pressure_msl,uv_index\
         &hourly=temperature_2m,weather_code,is_day,precipitation_probability\
         &daily=temperature_2m_max,temperature_2m_min,weather_code,sunrise,sunset,uv_index_max,precipitation_probability_max\
         &forecast_days=7&forecast_hours=24&timezone=auto{unit}"
    );
    let raw: Value =
        serde_json::from_str(&win::http::get_string(&url)?).map_err(|e| e.to_string())?;
    let cur = &raw["current"];
    let day = cur["is_day"].as_i64().unwrap_or(1) == 1;
    let (desc, icon) = describe(cur["weather_code"].as_i64().unwrap_or(0), day);
    let hourly: Vec<Value> = (0..24)
        .filter_map(|i| {
            let t = raw["hourly"]["time"][i].as_str()?;
            let code = raw["hourly"]["weather_code"][i].as_i64().unwrap_or(0);
            let d = raw["hourly"]["is_day"][i].as_i64().unwrap_or(1) == 1;
            Some(json!({
                "time": t.get(11..16).unwrap_or(t),
                "temp": raw["hourly"]["temperature_2m"][i].as_f64()?.round(),
                "icon": describe(code, d).1,
                "rain": raw["hourly"]["precipitation_probability"][i].as_f64(),
            }))
        })
        .collect();
    let daily: Vec<Value> = (0..7)
        .filter_map(|i| {
            let code = raw["daily"]["weather_code"][i].as_i64().unwrap_or(0);
            Some(json!({
                "date": raw["daily"]["time"][i].as_str()?,
                "max": raw["daily"]["temperature_2m_max"][i].as_f64()?.round(),
                "min": raw["daily"]["temperature_2m_min"][i].as_f64()?.round(),
                "icon": describe(code, true).1,
                "desc": describe(code, true).0,
                "sunrise": raw["daily"]["sunrise"][i].as_str().and_then(|s| s.get(11..16)),
                "sunset": raw["daily"]["sunset"][i].as_str().and_then(|s| s.get(11..16)),
                "uv": raw["daily"]["uv_index_max"][i].as_f64(),
                "rain": raw["daily"]["precipitation_probability_max"][i].as_f64(),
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
        "pressure": cur["pressure_msl"].as_f64().map(f64::round),
        "uv": cur["uv_index"].as_f64(),
        "sunrise": daily.first().map(|d| d["sunrise"].clone()),
        "sunset": daily.first().map(|d| d["sunset"].clone()),
        "now": cur["time"].as_str().and_then(|s| s.get(11..16)),
        "latitude": lat,
        "longitude": lon,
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

static AIR: LazyLock<Mutex<Option<(String, Instant, Value)>>> = LazyLock::new(Default::default);

/// Air quality from Open-Meteo's free air-quality service (European and US
/// AQI, PM2.5, PM10, ozone, pollen where measured). Cached for 30 minutes.
pub fn air(s: &Settings) -> Result<Value, String> {
    let (Some(lat), Some(lon)) = (s.weather.latitude, s.weather.longitude) else {
        return Ok(json!({"configured": false}));
    };
    let key = format!("{lat:.3},{lon:.3}");
    if let Some((k, t, v)) = AIR.lock().as_ref() {
        if *k == key && t.elapsed() < Duration::from_secs(1800) {
            return Ok(v.clone());
        }
    }
    win::com_init_mta();
    let url = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={lat}&longitude={lon}\
         &current=european_aqi,us_aqi,pm2_5,pm10,ozone,nitrogen_dioxide,grass_pollen,birch_pollen&timezone=auto"
    );
    let raw: Value =
        serde_json::from_str(&win::http::get_string(&url)?).map_err(|e| e.to_string())?;
    let c = &raw["current"];
    let v = json!({
        "configured": true,
        "city": s.weather.city,
        "eu": c["european_aqi"].as_f64(),
        "us": c["us_aqi"].as_f64(),
        "pm25": c["pm2_5"].as_f64(),
        "pm10": c["pm10"].as_f64(),
        "ozone": c["ozone"].as_f64(),
        "no2": c["nitrogen_dioxide"].as_f64(),
        "grass": c["grass_pollen"].as_f64(),
        "birch": c["birch_pollen"].as_f64(),
    });
    *AIR.lock() = Some((key, Instant::now(), v.clone()));
    Ok(v)
}
