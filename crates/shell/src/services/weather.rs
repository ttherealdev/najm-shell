use super::{News, cli, screen::minutes};
use crate::act::Act;
use serde::{Deserialize, Deserializer};
use std::sync::Arc;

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
        updated: i64,
        stale: String,
        now: Option<Now>, hour: usize, week: Vec<Hour>, days: Vec<Day>,
    }
    Now {
        temp: f32, feels: f32, icon: String, text: String, sky: String, day: bool,
        humidity: f32, wind: f32, wind_dir: f32, gusts: f32, pressure: f32, visibility: Option<f32>,
    }
    Hour { time: String, temp: f32, icon: String, text: String, sky: String, pop: f32, day: bool, cloud: f32, rain: f32, wind: f32 }
    Day { date: String, name: String, icon: String, text: String, sky: String, min: f32, max: f32, pop: f32, rain: f32, uv: f32, wind: f32, sunrise: String, sunset: String }
}

impl Weather {
    pub fn now(&self) -> Option<&Now> {
        self.now.as_ref().filter(|_| self.error.is_empty() && !self.days.is_empty() && self.week.len() >= 24)
    }
    pub fn day(&self, date: &str) -> Option<&Day> {
        self.days.iter().find(|d| d.date == date)
    }
    pub fn sun(&self) -> Option<(i32, i32)> {
        let d = self.days.first()?;
        Some((minutes(&d.sunset)?, minutes(&d.sunrise)?))
    }
}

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
            "week":[{"time":"11:00","temp":18.5,"pop":null,"icon":"sunny","day":true}],
            "days":[{"date":"2026-12-26","min":12.6,"max":20.9,"sunrise":"06:49","sunset":"17:02"}]}"#;
        let mut w: Weather = serde_json::from_str(text).unwrap();
        assert!(w.now().is_none(), "an hour is no forecast");
        w.week = vec![w.week[0].clone(); 24];
        let now = w.now().unwrap();
        assert_eq!((now.temp, now.wind_dir, now.gusts, now.visibility), (18.8, 313.0, 0.0, None));
        assert_eq!((w.sun(), w.day("2026-12-26").map(|d| d.max)), (Some((1022, 409)), Some(20.9)));
        assert!(serde_json::from_str::<Weather>(r#"{"error":"No such city"}"#).unwrap().now().is_none());
    }
}
