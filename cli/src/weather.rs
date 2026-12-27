use crate::paths;
use anyhow::{Context, Result, anyhow};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const FRESH_SECS: u64 = 15 * 60;

fn config_file() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"));
    base.join("najm/config.json")
}

pub fn guess_city() -> Option<String> {
    let zone = std::env::var("TZ").ok().filter(|z| z.contains('/')).or_else(|| {
        let target = std::fs::read_link("/etc/localtime").ok()?;
        let t = std::fs::canonicalize(&target).unwrap_or(target).to_string_lossy().to_string();
        t.split("zoneinfo/").nth(1).map(|s| s.to_string())
    })?;
    let zone = zone.trim_start_matches(':');
    if zone.starts_with("Etc") || zone.starts_with("UTC") || !zone.contains('/') {
        return None;
    }
    Some(zone.rsplit('/').next()?.replace('_', " "))
}

pub fn guess() -> Result<()> {
    println!("{}", json!({ "city": guess_city() }));
    Ok(())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b' ' => "+".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn fetch(url: &str) -> Result<Value> {
    let out = Command::new("curl").args(["-sfL", "--max-time", "12", "-A", "najm-shell", url]).output().context("curl isn't installed")?;
    if !out.status.success() {
        return Err(anyhow!("couldn't reach Open-Meteo"));
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

fn place(city: &str) -> Result<Value> {
    let dir = paths::cache("weather");
    let key = format!("{:x}", md5_like(city.trim().to_lowercase().as_bytes()));
    let file = dir.join(format!("place-{key}.json"));
    if let Ok(text) = std::fs::read_to_string(&file)
        && let Ok(v) = serde_json::from_str::<Value>(&text) {
            return Ok(v);
        }
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json", encode(city.trim()));
    let r = fetch(&url)?;
    let hit = r["results"].get(0).cloned().ok_or_else(|| anyhow!("couldn't find “{}”", city.trim()))?;
    let v = json!({
        "name": hit["name"],
        "country": hit["country"],
        "admin": hit["admin1"],
        "lat": hit["latitude"],
        "lon": hit["longitude"],
    });
    paths::write_atomic(&file, v.to_string().as_bytes())?;
    Ok(v)
}

fn md5_like(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn code_info(code: i64, day: bool) -> (&'static str, &'static str) {
    match code {
        0 => ("Clear", if day { "sunny" } else { "clear_night" }),
        1 => ("Mostly clear", if day { "sunny" } else { "clear_night" }),
        2 => ("Partly cloudy", if day { "partly_cloudy_day" } else { "partly_cloudy_night" }),
        3 => ("Overcast", "cloud"),
        45 | 48 => ("Fog", "foggy"),
        51 | 53 | 55 => ("Drizzle", "rainy"),
        56 | 57 => ("Freezing drizzle", "ac_unit"),
        61 => ("Light rain", "rainy"),
        63 => ("Rain", "rainy"),
        65 => ("Heavy rain", "rainy"),
        66 | 67 => ("Freezing rain", "ac_unit"),
        71 => ("Light snow", "weather_snowy"),
        73 => ("Snow", "weather_snowy"),
        75 => ("Heavy snow", "ac_unit"),
        77 => ("Snow grains", "weather_snowy"),
        80 => ("Showers", "rainy"),
        81 => ("Showers", "rainy"),
        82 => ("Violent showers", "rainy"),
        85 | 86 => ("Snow showers", "weather_snowy"),
        95 => ("Thunderstorm", "thunderstorm"),
        96 | 99 => ("Thunderstorm, hail", "thunderstorm"),
        _ => ("Unknown", "cloud"),
    }
}

fn sky(code: i64) -> &'static str {
    match code {
        0 | 1 => "clear",
        2 => "partly",
        3 => "cloudy",
        45 | 48 => "fog",
        51..=67 | 80..=82 => "rain",
        71..=77 | 85 | 86 => "snow",
        95..=99 => "storm",
        _ => "cloudy",
    }
}

fn weekday(date: &str) -> &'static str {
    let p: Vec<i64> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 {
        return "";
    }
    let (mut y, m, d) = (p[0], p[1], p[2]);
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    if m < 3 {
        y -= 1;
    }
    let w = (y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] + d) % 7;
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][w as usize]
}

fn hhmm(iso: &str) -> String {
    iso.split('T').nth(1).unwrap_or("").chars().take(5).collect()
}

fn num(v: &Value) -> Value {
    match v.as_f64() {
        Some(f) => json!((f * 10.0).round() / 10.0),
        None => Value::Null,
    }
}

pub fn run(refresh: bool) -> Result<()> {
    let cfg: Value = std::fs::read_to_string(config_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let typed = cfg["weather"]["city"].as_str().unwrap_or("").trim().to_string();
    let imperial = cfg["weather"]["units"].as_str() == Some("imperial");
    let auto = typed.is_empty();
    let city = if auto {
        match guess_city() {
            Some(c) => c,
            None => {
                println!("{}", json!({ "error": "Couldn't tell your city from the time zone: type it in Settings" }));
                return Ok(());
            }
        }
    } else {
        typed
    };

    let cache = paths::cache("weather").join("now.json");
    let tag = format!("{}|{}|2", city.trim().to_lowercase(), imperial);
    if !refresh
        && let Ok(text) = std::fs::read_to_string(&cache)
            && let Ok(v) = serde_json::from_str::<Value>(&text)
                && v["tag"] == tag.as_str() && now().saturating_sub(v["updated"].as_u64().unwrap_or(0)) < FRESH_SECS {
                    println!("{v}");
                    return Ok(());
                }

    let result = (|| -> Result<Value> {
        let p = place(&city)?;
        let mut url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&timezone=auto&forecast_days=7\
             &current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m,wind_direction_10m,wind_gusts_10m,pressure_msl,cloud_cover,precipitation\
             &hourly=temperature_2m,weather_code,precipitation_probability,is_day,uv_index,visibility,cloud_cover,precipitation,wind_speed_10m\
             &daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_probability_max,precipitation_sum,wind_speed_10m_max",
            p["lat"], p["lon"]
        );
        if imperial {
            url.push_str("&temperature_unit=fahrenheit&wind_speed_unit=mph&precipitation_unit=inch");
        }
        let f = fetch(&url)?;
        let c = &f["current"];
        let day = c["is_day"].as_i64() == Some(1);
        let code = c["weather_code"].as_i64().unwrap_or(3);
        let (text, icon) = code_info(code, day);

        let h = &f["hourly"];
        let times = h["time"].as_array().cloned().unwrap_or_default();
        let cur_hour: String = c["time"].as_str().unwrap_or("").chars().take(13).collect();
        let start = times.iter().position(|t| t.as_str().map(|s| s.starts_with(&cur_hour)).unwrap_or(false)).unwrap_or(0);
        let mut hours = vec![];
        for i in start..(start + 24).min(times.len()) {
            let hc = h["weather_code"][i].as_i64().unwrap_or(3);
            let hd = h["is_day"][i].as_i64() == Some(1);
            hours.push(json!({
                "time": hhmm(times[i].as_str().unwrap_or("")),
                "temp": num(&h["temperature_2m"][i]),
                "pop": h["precipitation_probability"][i],
                "icon": code_info(hc, hd).1,
                "day": hd,
            }));
        }

        let whole_week: Vec<Value> = (0..times.len())
            .map(|i| {
                let (hc, hd) = (h["weather_code"][i].as_i64().unwrap_or(3), h["is_day"][i].as_i64() == Some(1));
                json!({
                    "time": hhmm(times[i].as_str().unwrap_or("")),
                    "temp": num(&h["temperature_2m"][i]),
                    "pop": h["precipitation_probability"][i],
                    "icon": code_info(hc, hd).1,
                    "text": code_info(hc, hd).0,
                    "sky": sky(hc),
                    "day": hd,
                    "cloud": h["cloud_cover"][i],
                    "rain": h["precipitation"][i],
                    "wind": num(&h["wind_speed_10m"][i]),
                })
            })
            .collect();

        let d = &f["daily"];
        let dates = d["time"].as_array().cloned().unwrap_or_default();
        let mut days = vec![];
        for (i, date) in dates.iter().enumerate() {
            let ds = date.as_str().unwrap_or("");
            let dc = d["weather_code"][i].as_i64().unwrap_or(3);
            let (dt, di) = code_info(dc, true);
            days.push(json!({
                "date": ds,
                "name": if i == 0 { "Today" } else { weekday(ds) },
                "min": num(&d["temperature_2m_min"][i]),
                "max": num(&d["temperature_2m_max"][i]),
                "text": dt,
                "icon": di,
                "pop": d["precipitation_probability_max"][i],
                "rain": num(&d["precipitation_sum"][i]),
                "uv": num(&d["uv_index_max"][i]),
                "wind": num(&d["wind_speed_10m_max"][i]),
                "sky": sky(dc),
                "sunrise": hhmm(d["sunrise"][i].as_str().unwrap_or("")),
                "sunset": hhmm(d["sunset"][i].as_str().unwrap_or("")),
            }));
        }

        let place_name = [p["name"].as_str(), p["country"].as_str()].iter().flatten().cloned().collect::<Vec<_>>().join(", ");
        Ok(json!({
            "tag": tag,
            "updated": now(),
            "place": place_name,
            "auto": auto,
            "units": if imperial { "imperial" } else { "metric" },
            "deg": if imperial { "°F" } else { "°C" },
            "speed": if imperial { "mph" } else { "km/h" },
            "localTime": hhmm(c["time"].as_str().unwrap_or("")),
            "now": {
                "temp": num(&c["temperature_2m"]),
                "feels": num(&c["apparent_temperature"]),
                "humidity": c["relative_humidity_2m"],
                "day": day,
                "code": code,
                "sky": sky(code),
                "text": text,
                "icon": icon,
                "wind": num(&c["wind_speed_10m"]),
                "windDir": c["wind_direction_10m"],
                "gusts": num(&c["wind_gusts_10m"]),
                "pressure": num(&c["pressure_msl"]),
                "clouds": c["cloud_cover"],
                "precip": num(&c["precipitation"]),
                "uv": num(&h["uv_index"][start]),
                "visibility": h["visibility"][start].as_f64().map(|v| (v / if imperial { 1609.34 } else { 1000.0 } * 10.0).round() / 10.0),
            },
            "hours": hours,
            "week": whole_week,
            "hour": start,
            "days": days,
        }))
    })();

    match result {
        Ok(v) => {
            let _ = paths::write_atomic(&cache, v.to_string().as_bytes());
            println!("{v}");
        }
        Err(e) => {
            if let Ok(text) = std::fs::read_to_string(&cache)
                && let Ok(mut v) = serde_json::from_str::<Value>(&text)
                    && v["tag"] == tag.as_str() {
                        v["stale"] = json!(e.to_string());
                        println!("{v}");
                        return Ok(());
                    }
            println!("{}", json!({ "error": e.to_string() }));
        }
    }
    Ok(())
}
