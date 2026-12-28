use super::Helper;
use crate::player::eq::{BANDS, Curve, FREQS};
use najm_core::paths;
use std::fmt::Write;
use std::process::{Command, Stdio};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

pub const NODE: &str = "najm_eq";

// NOTE: What is raised could go over the top and distort. So everything comes down a little with it.
fn before(g: &Curve) -> f32 {
    let most = g.iter().copied().fold(0.0, f32::max);
    10f32.powf(-0.6 * most / 20.0)
}

// NOTE: A "smart filter" of WirePlumber: it sits between the apps and whatever the output is right now. The
// output itself stays the one you chose, so its volume and changing to headphones work as always, and when
// this ends the sound goes on without it.
fn conf(g: &Curve) -> String {
    let (mut nodes, mut links) = (format!("{{ type = builtin name = pre label = linear control = {{ \"Mult\" = {:.4} \"Add\" = 0.0 }} }}\n", before(g)), String::new());
    let mut last = "pre".to_string();
    for (i, f) in FREQS.iter().enumerate() {
        let (label, q) = match i {
            0 => ("bq_lowshelf", 0.7),
            i if i == BANDS - 1 => ("bq_highshelf", 0.7),
            _ => ("bq_peaking", 1.1),
        };
        let _ = writeln!(nodes, "{{ type = builtin name = b{i} label = {label} control = {{ \"Freq\" = {f:.1} \"Q\" = {q} \"Gain\" = {:.2} }} }}", g[i]);
        let _ = writeln!(links, "{{ output = \"{last}:Out\" input = \"b{i}:In\" }}");
        last = format!("b{i}");
    }
    format!(
        "context.properties = {{ log.level = 0 }}
context.spa-libs = {{ audio.convert.* = audioconvert/libspa-audioconvert support.* = support/libspa-support }}
context.modules = [
{{ name = libpipewire-module-rt args = {{ }} flags = [ ifexists nofail ] }}
{{ name = libpipewire-module-protocol-native }}
{{ name = libpipewire-module-client-node }}
{{ name = libpipewire-module-adapter }}
{{ name = libpipewire-module-filter-chain args = {{
node.description = \"najm Equalizer\" media.name = \"najm Equalizer\"
filter.graph = {{ nodes = [\n{nodes}] links = [\n{links}] }}
audio.channels = 2 audio.position = [ FL FR ]
capture.props = {{ node.name = \"{NODE}\" media.class = Audio/Sink filter.smart = true filter.smart.name = \"najm-eq\" }}
playback.props = {{ node.name = \"{NODE}_out\" node.passive = true }}
}} }}
]
"
    )
}

pub fn start(g: &Curve) -> Option<Helper> {
    let file = paths::cache().join("eq.conf");
    std::fs::create_dir_all(file.parent()?).ok()?;
    najm_core::files::write_if_changed(&file, conf(g).as_bytes()).ok()?;
    let started = Helper::start(Command::new("pipewire").arg("-c").arg(&file).stdout(Stdio::null()));
    if started.is_none() {
        eprintln!("najm: the equalizer needs pipewire");
    }
    // NOTE: It takes a moment to be there, and the curve may have moved since.
    set(g);
    started
}

static WANTED: Mutex<(Option<Curve>, bool)> = Mutex::new((None, false));
static MORE: Condvar = Condvar::new();

pub fn set(g: &Curve) {
    let Ok(mut w) = WANTED.lock() else { return };
    w.0 = Some(*g);
    if !std::mem::replace(&mut w.1, true) {
        std::thread::spawn(carry_out);
    }
    MORE.notify_one();
}
fn carry_out() {
    let mut node: Option<String> = None;
    loop {
        let g = {
            let Ok(mut w) = WANTED.lock() else { return };
            loop {
                if let Some(g) = w.0.take() {
                    break g;
                }
                let Ok(next) = MORE.wait(w) else { return };
                w = next;
            }
        };
        let mut params = format!("\"pre:Mult\" {:.4}", before(&g));
        for (i, v) in g.iter().enumerate() {
            let _ = write!(params, " \"b{i}:Gain\" {v:.2}");
        }
        let tell = |id: &str| {
            let out = Command::new("pw-cli").args(["set-param", id, "Props", &format!("{{ params = [ {params} ] }}")]).stdin(Stdio::null()).output();
            out.is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
        };
        // NOTE: Its number is another one each time it starts.
        if !node.as_deref().is_some_and(tell) {
            node = look_for(Duration::from_secs(3));
            let _ = node.as_deref().is_some_and(tell);
        }
        // NOTE: Dragging asks for more than can be heard.
        std::thread::sleep(Duration::from_millis(35));
    }
}
fn look_for(patience: Duration) -> Option<String> {
    let since = Instant::now();
    loop {
        let all = Command::new("pw-dump").arg("Node").stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        let all: Vec<serde_json::Value> = serde_json::from_slice(&all.stdout).unwrap_or_default();
        if let Some(n) = all.iter().find(|o| o["info"]["props"]["node.name"] == NODE) {
            return Some(n["id"].to_string());
        }
        if since.elapsed() > patience {
            return None;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

pub fn thock() {
    let file = paths::shell_dir().join("assets/sounds/thock.wav");
    super::launch(&["pw-play", "--volume", "0.6", &file.to_string_lossy()]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_every_band_in_one_chain() {
        let mut g = [0.0; BANDS];
        (g[0], g[9]) = (6.0, -3.5);
        let c = conf(&g);
        assert_eq!(c.matches("type = builtin").count(), BANDS + 1);
        assert!(c.contains("name = b0 label = bq_lowshelf control = { \"Freq\" = 31.0 \"Q\" = 0.7 \"Gain\" = 6.00 }"), "{c}");
        assert!(c.contains("output = \"pre:Out\" input = \"b0:In\"") && c.contains("output = \"b8:Out\" input = \"b9:In\""));
        assert_eq!(c.matches('{').count(), c.matches('}').count());
        assert!(before(&g) < 0.7 && before(&[-6.0; BANDS]) == 1.0);
    }
}
