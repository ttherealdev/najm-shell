//! How loud each pitch is right now, from cava. It runs only while somebody looks at it.

use super::{Helper, News};
use crate::act::Act;
use crate::player::Do;
use najm_core::paths;
use std::process::{Command, Stdio};

pub const BARS: usize = 48;

pub fn start(news: News) -> Option<Helper> {
    let file = paths::cache().join("cava-shell.conf");
    let conf = format!(
        "[general]\nbars = {BARS}\nframerate = 60\nautosens = 1\nsleep_timer = 2\n[output]\nmethod = raw\nraw_target = /dev/stdout\n\
         data_format = ascii\nascii_max_range = 1000\nbar_delimiter = 59\nframe_delimiter = 10\nchannels = mono\n[smoothing]\nnoise_reduction = 70\n"
    );
    std::fs::create_dir_all(file.parent()?).ok()?;
    najm_core::files::write_if_changed(&file, conf.as_bytes()).ok()?;
    let mut cava = Helper::start(Command::new("cava").arg("-p").arg(&file).stdout(Stdio::piped()))?;
    cava.lines(move |line| {
        let levels: Vec<f32> = line.split(';').filter_map(|v| v.parse::<f32>().ok()).map(|v| v / 1000.0).collect();
        levels.len() < BARS || news.send(Act::Player(Do::Levels(levels.into())))
    });
    Some(cava)
}
