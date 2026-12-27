//! The weather, from the CLI (it asks Open-Meteo and keeps the answer for a quarter of an hour)

use super::{News, cli, screen::minutes};
use crate::act::Act;
use serde::{Deserialize, Deserializer};
use std::sync::Arc;

/// Open-Meteo says `null` for what it doesn't know
fn known<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default>(d: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

macro_rules! forecast {
    ($($(#[$doc:meta])* $name:ident { $($(#[$about:meta])* $key:ident: $ty:ty),* $(,)? })*) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
        #[serde(rename_all = "camelCase", default)]
        pub struct $name { $($(#[$about])* #[serde(deserialize_with = "known")] pub $key: $ty),* }
    )*};
}
forecast! {
    Weather {
        error: String, place: String, units: String, speed: String, local_time: String,
        /// Seconds since 1970
        updated: i64,
        /// Why this is an old forecast, if it is
        stale: String,
        now: Option<Now>, hours: Vec<Hour>, days: Vec<Day>,
    }
    Now {
        temp: f32, feels: f32, icon: String, text: String, sky: String, day: bool,
        humidity: f32, wind: f32, wind_dir: f32, gusts: f32, pressure: f32, visibility: Option<f32>,
    }
    Hour { time: String, temp: f32, icon: String, pop: f32, day: bool }
    Day { date: String, name: String, icon: String, min: f32, max: f32, pop: f32, uv: f32, sunrise: String, sunset: String }
}

impl Weather {
    /// The weather now, if this is a forecast and not an excuse
    pub fn now(&self) -> Option<&Now> {
        self.now.as_ref().filter(|_| self.error.is_empty() && !self.days.is_empty())
    }
    pub fn day(&self, date: &str) -> Option<&Day> {
        self.days.iter().find(|d| d.date == date)
    }
    /// Today's sunset and sunrise, in minutes
    pub fn sun(&self) -> Option<(i32, i32)> {
        let d = self.days.first()?;
        Some((minutes(&d.sunset)?, minutes(&d.sunrise)?))
    }
}

/// Icons come by name from outside; only names the app knows can be drawn
pub fn icon(name: &str) -> &'static str {
    const KNOWN: [&str; 9] =
        ["sunny", "clear_night", "partly_cloudy_day", "partly_cloudy_night", "foggy", "rainy", "ac_unit", "weather_snowy", "thunderstorm"];
    KNOWN.into_iter().find(|k| *k == name).unwrap_or("cloud")
}

pub fn fetch(news: News, now: bool) {
    std::thread::spawn(move || {
        let args: &[&str] = if now { &["weather", "--refresh"] } else { &["weather"] };
        let w = cli::ask(args, None).and_then(|t| serde_json::from_str(&t).ok());
        news.send(Act::Weather(Arc::new(w.unwrap_or_else(|| Weather { error: "The weather couldn't be read".into(), ..Default::default() }))));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_values_cost_nothing_else() {
        let text = r#"{"place":"Cairo","stale":null,"now":{"temp":18.8,"windDir":313,"gusts":null,"visibility":null,"code":1},
            "hours":[{"time":"11:00","temp":18.5,"pop":null,"icon":"sunny","day":true}],
            "days":[{"date":"2026-12-26","min":12.6,"max":20.9,"sunrise":"06:49","sunset":"17:02"}]}"#;
        let w: Weather = serde_json::from_str(text).unwrap();
        let now = w.now().unwrap();
        assert_eq!((now.temp, now.wind_dir, now.gusts, now.visibility), (18.8, 313.0, 0.0, None));
        assert_eq!((w.sun(), w.day("2026-12-26").map(|d| d.max)), (Some((1022, 409)), Some(20.9)));
        assert!(serde_json::from_str::<Weather>(r#"{"error":"No such city"}"#).unwrap().now().is_none());
    }
}
