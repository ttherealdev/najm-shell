//! The calendar: a month, what the weather will be, and notes on days

use crate::act::Act;
use crate::app::{Look, Shape};
use crate::clock;
use crate::controls::small_pill;
use crate::services::stored::Notes;
use crate::services::weather::{self, Day};
use crate::theme::{BODY, SMALL};
use crate::widgets::{IconButton, input};
use jiff::ToSpan;
use jiff::civil::{Date, Weekday};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, FieldLook, Side, Ui, col, icon, row, stack, text};
use najm_ui::text::{BLACK, BOLD, Type};
use std::sync::{Arc, LazyLock};

#[derive(Clone, Debug)]
pub enum Do {
    Step(i32),
    /// Show the months of a year to pick from
    Months,
    Jump(i16, i8),
    Today,
    Pick(Date),
    Draft(String),
    Add,
    Remove(usize),
}

pub struct Calendar {
    /// The first of the month on screen
    month: Date,
    picked: Option<Date>,
    /// The year whose months are shown to pick from
    year: Option<i16>,
    /// The way the last month came in, and which one it was
    slide: f32,
    turn: u32,
    draft: String,
    pub notes: Arc<Notes>,
    /// Without having read them, writing would lose the ones there are
    pub loaded: bool,
}
impl Default for Calendar {
    fn default() -> Self {
        Self { month: today().first_of_month(), picked: None, year: None, slide: 0.0, turn: 0, draft: String::new(), notes: Arc::default(), loaded: false }
    }
}

fn today() -> Date {
    jiff::Zoned::now().date()
}

impl Calendar {
    /// Start at this month
    pub fn today(&mut self) {
        (self.month, self.picked, self.year, self.slide) = (today().first_of_month(), None, None, 0.0);
        self.draft.clear();
    }
    /// The day's note can be typed
    pub fn writing(&self) -> bool {
        self.picked.is_some() && self.year.is_none()
    }
    fn show(&mut self, month: Date) {
        if month != self.month {
            self.slide = if month > self.month { 1.0 } else { -1.0 };
            self.turn += 1;
            self.month = month;
        }
    }

    /// The notes, if they changed
    pub fn act(&mut self, what: Do) -> Option<Arc<Notes>> {
        match what {
            Do::Step(by) => match &mut self.year {
                Some(y) => *y = (*y + by as i16).clamp(1, 9998),
                None => {
                    if let Ok(m) = self.month.checked_add(by.months()) {
                        self.show(m);
                    }
                }
            },
            Do::Months => self.year = if self.year.is_some() { None } else { Some(self.month.year()) },
            Do::Jump(y, m) => {
                self.year = None;
                if let Ok(to) = Date::new(y, m, 1) {
                    self.show(to);
                }
            }
            Do::Today => {
                self.picked = None;
                self.show(today().first_of_month());
            }
            Do::Pick(d) => {
                self.picked = if self.picked == Some(d) { None } else { Some(d) };
                self.draft.clear();
                self.show(d.first_of_month());
            }
            Do::Draft(t) => self.draft = t,
            Do::Add => {
                let (d, t) = (self.picked?, std::mem::take(&mut self.draft));
                if self.loaded && !t.trim().is_empty() {
                    Arc::make_mut(&mut self.notes).entry(d.to_string()).or_default().push(t.trim().into());
                    return Some(self.notes.clone());
                }
            }
            Do::Remove(i) => {
                let day = self.picked?.to_string();
                let all = Arc::make_mut(&mut self.notes);
                let list = all.get_mut(&day).filter(|l| i < l.len())?;
                list.remove(i);
                if list.is_empty() {
                    all.remove(&day);
                }
                return Some(self.notes.clone());
            }
        }
        None
    }
}

/// The day a week starts with, where this computer thinks it is
static FIRST: LazyLock<Weekday> = LazyLock::new(|| {
    let locale = ["LC_ALL", "LC_TIME", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default();
    first_weekday(&locale)
});
fn first_weekday(locale: &str) -> Weekday {
    const SUNDAY: &str = "AG AS BD BR BS BT BW BZ CA CO DM DO ET GT GU HK HN ID IL IN JM JP KE KH KR LA MH MM MO MT MX MZ NI NP PA PE PH PK PR PT PY SA SG SV TH TT TW UM US VE VI WS YE ZA ZW";
    const SATURDAY: &str = "AE AF BH DJ DZ EG IQ IR JO KW LY OM QA SD SY";
    let country = locale.split_once('_').map_or("", |(_, c)| c.get(..2).unwrap_or(""));
    let one_of = |list: &str| list.split(' ').any(|c| c == country);
    if one_of(SUNDAY) {
        Weekday::Sunday
    } else if one_of(SATURDAY) {
        Weekday::Saturday
    } else {
        Weekday::Monday
    }
}

fn moon(d: Date) -> (&'static str, &'static str) {
    const MONTH: f64 = 29.530588853;
    // noon, counted from the new moon of 6 January 2000, 18:14
    let days = (d - Date::constant(2000, 1, 6)).get_days() as f64 + (12.0 - 18.0 - 14.0 / 60.0) / 24.0;
    let p = days.rem_euclid(MONTH) / MONTH;
    let phases = [
        (0.03, "🌑", "New moon"),
        (0.22, "🌒", "Waxing crescent"),
        (0.28, "🌓", "First quarter"),
        (0.47, "🌔", "Waxing gibbous"),
        (0.53, "🌕", "Full moon"),
        (0.72, "🌖", "Waning gibbous"),
        (0.78, "🌗", "Last quarter"),
        (0.97, "🌘", "Waning crescent"),
    ];
    phases.iter().find(|x| p < x.0).map_or(("🌑", "New moon"), |x| (x.1, x.2))
}
fn relative(d: Date, today: Date) -> String {
    match (d - today).get_days() {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        -1 => "Yesterday".into(),
        n if n > 0 => format!("In {n} days"),
        n => format!("{} days ago", -n),
    }
}
fn date(d: Date, pattern: &str) -> String {
    d.to_zoned(jiff::tz::TimeZone::UTC).map(|z| clock::format(&z, pattern)).unwrap_or_default()
}
fn week(d: Date) -> i8 {
    d.iso_week_date().week()
}

fn act(d: Do) -> Act {
    super::act(super::Do::Calendar(d))
}

pub fn field(id: Id) -> Id {
    id.with("note")
}

pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id, width: f32) -> El<Act> {
    let (cal, today) = (&look.s.quick.calendar, look.s.now.date());
    let inner = width - 32.0;
    let mut page = col().fill_w().pad_all(16.0).gap(12.0).id(id).scroll(|steps| act(Do::Step(if steps > 0.0 { -1 } else { 1 }))).kid(head(look, ui, id, today));
    match (cal.year, cal.picked) {
        (Some(year), _) => page = page.kid(months(look, ui, id, year, today, inner)),
        (None, picked) => {
            page = page.kid(month(look, ui, id, today, inner));
            if let Some(d) = picked {
                page = page.kid(detail(look, ui, id, d, today));
            }
        }
    }
    page.kid(foot(look, ui, id, today))
}

fn head(look: &Look, ui: &mut Ui<Act>, id: Id, today: Date) -> El<Act> {
    let (cal, c, m) = (&look.s.quick.calendar, &look.c, &look.m);
    let home = cal.month == today.first_of_month() && cal.picked.is_none();
    let turn = ui.glide(id.with("turn"), if home { 0.0 } else { 40.0 }, m.island());
    let plate = ui.shape(id.with("today"), Shape::Cookie9Sided, 52.0, c.primary, m.island()).turn(turn);
    let day = text(today.day().to_string(), Type { size: 22.0, weight: BLACK, ..BODY }, c.on_primary);
    let badge = stack().sized(52.0, 52.0).centered().id(id.with("badge")).click(act(Do::Today)).kid(plate).kid(day);

    let title = id.with("title");
    let bg = ui.tint(title.with("bg"), c.surface_container_high.fade(if ui.hot(title) { 1.0 } else { 0.0 }), m.fast_ms());
    let name = cal.year.map_or_else(|| date(cal.month, "MMMM yyyy"), |y| y.to_string());
    let name = row().gap(4.0).middle().kid(text(name, Type { size: 16.0, weight: BOLD, ..BODY }, c.text)).kid(icon(
        if cal.year.is_some() { "expand_less" } else { "expand_more" },
        18.0,
        0.0,
        c.text_quiet,
    ));
    let (face, phase) = moon(today);
    let about = text(format!("{}  ·  {face} {phase}", date(today, "dddd")), SMALL, c.text_quiet).fill_w();
    let words = col().fill_w().pad([6.0, 4.0, 0.0, 4.0]).gap(1.0).round(12.0).bg(bg).id(title).click(act(Do::Months)).kid(name).kid(about);

    let mut arrow = |name, by| IconButton { size: 32.0, ..IconButton::new(id.with(name), name) }.build(look, ui).click(act(Do::Step(by)));
    row().fill_w().gap(12.0).middle().kid(badge).kid(words).kid(arrow("chevron_left", -1)).kid(arrow("chevron_right", 1))
}

fn months(look: &Look, ui: &mut Ui<Act>, id: Id, year: i16, today: Date, inner: f32) -> El<Act> {
    let (cal, c, m) = (&look.s.quick.calendar, &look.c, &look.m);
    let mut rows = col().fill_w().gap(8.0);
    for r in 0..4 {
        let mut line = row().gap(8.0);
        for n in r * 3 + 1..=r * 3 + 3 {
            let id = id.with(("month", n));
            let Ok(d) = Date::new(year, n, 1) else { continue };
            let (on, now) = (d == cal.month, d == today.first_of_month());
            let r = ui.glide(id.with("r"), if on { 16.0 } else { 26.0 }, m.island());
            let bg = if on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
            let name = text(date(d, "MMM"), Type { weight: BOLD, ..BODY }, if on { c.on_primary } else { c.text });
            let cell = stack().sized((inner - 16.0) / 3.0, 52.0).round(r).bg(bg).centered().id(id).click(act(Do::Jump(year, n))).kid(name);
            line = line.kid(cell.when(now && !on, |e| e.edge(2.0, c.primary)));
        }
        rows = rows.kid(line);
    }
    rows
}

const ROW: f32 = 44.0;
/// The column of week numbers
const WEEKS: f32 = 26.0;

fn month(look: &Look, ui: &mut Ui<Act>, id: Id, today: Date, inner: f32) -> El<Act> {
    let (cal, c) = (&look.s.quick.calendar, &look.c);
    let across = (inner - WEEKS) / 7.0;
    let lead = FIRST.until(cal.month.weekday());
    let Ok(start) = cal.month.checked_sub((lead as i32).days()) else { return stack() };
    let day = |i: i32| start.checked_add(i.days()).unwrap_or(start);

    let mut names = row().pad([WEEKS, 0.0, 0.0, 0.0]);
    for i in 0..7 {
        let d = day(i);
        let ink = if weekend(d) { c.tertiary } else { c.text_quiet };
        names = names.kid(stack().w(across).centered().kid(text(date(d, "ddd").chars().take(1).collect::<String>(), Type { weight: BOLD, ..SMALL }, ink)));
    }

    let x = ui.glide_in(id.with(("slide", cal.turn)), cal.slide * 60.0, 0.0, Tween::new(320.0 * look.m.pace, Curve::OutCubic));
    let mut grid = stack().fill_w().h(6.0 * ROW).shift(x, 0.0);
    for w in 0..6 {
        let number = text(week(day(w * 7 + 3)).to_string(), Type { size: 10.0, tabular: true, ..BODY }, c.text_quiet.fade(0.55));
        grid = grid.kid(row().w(WEEKS - 4.0).along(Side::Center).float((0.0, 0.0), (0.0, w as f32 * ROW + 13.0)).kid(number));
    }
    for i in 0..42 {
        let at = (WEEKS + (i % 7) as f32 * across, (i / 7) as f32 * ROW);
        grid = grid.kid(cell(look, ui, id.with(("day", i)), day(i), today).sized(across, ROW).float((0.0, 0.0), at));
    }
    col().fill_w().gap(6.0).clip().kid(names).kid(grid)
}

fn weekend(d: Date) -> bool {
    matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday)
}
fn forecast<'a>(look: &'a Look, d: Date) -> Option<&'a Day> {
    let w = look.s.weather.as_ref()?;
    w.now()?;
    w.day(&d.to_string())
}

fn cell(look: &Look, ui: &mut Ui<Act>, id: Id, d: Date, today: Date) -> El<Act> {
    let (cal, c, m) = (&look.s.quick.calendar, &look.c, &look.m);
    let (now, picked, inside) = (d == today, cal.picked == Some(d), d.month() == cal.month.month());
    let weather = forecast(look, d).filter(|_| inside);
    let (shape, bg) = if now {
        (Shape::Cookie4Sided, c.primary)
    } else if picked {
        (Shape::Square, c.secondary_container)
    } else {
        (Shape::Circle, c.surface_container_highest)
    };
    let seen = ui.glide(id.with("seen"), if now || picked || ui.hot(id) { 1.0 } else { 0.0 }, m.fast());
    let press = ui.glide(id.with("press"), if ui.held(id) { 0.85 } else { 1.0 }, m.fast());
    let ink = if now {
        c.on_primary
    } else if picked {
        c.on_secondary_container
    } else if weekend(d) {
        c.tertiary
    } else {
        c.text
    };
    let mut e = stack().centered().id(id).click(act(Do::Pick(d)));
    if seen > 0.0 {
        e = e.kid(ui.shape(id.with("shape"), shape, 40.0, bg, m.island()).opacity(seen).scale(press));
    }
    let number = Type { weight: if now { BLACK } else { BODY.weight }, tabular: true, ..BODY };
    e = e.kid(text(d.day().to_string(), number, ink.fade(if inside { 1.0 } else { 0.32 })).shift(0.0, if weather.is_some() { -6.0 } else { 0.0 }));
    if let Some(w) = weather {
        e = e.kid(icon(weather::icon(&w.icon), 12.0, 1.0, if now { c.on_primary } else { c.text_quiet }).shift(0.0, 9.0));
    }
    let notes = cal.notes.get(&d.to_string()).map_or(0, Vec::len).min(3);
    if notes > 0 {
        e = e.kid(row().gap(2.0).kids((0..notes).map(|_| stack().sized(4.0, 4.0).round(2.0).bg(c.tertiary))).float((0.5, 1.0), (0.0, -1.0)));
    }
    e
}

/// One day: how far away it is, its weather and its notes
fn detail(look: &Look, ui: &mut Ui<Act>, id: Id, d: Date, today: Date) -> El<Act> {
    let (cal, c, m) = (&look.s.quick.calendar, &look.c, &look.m);
    let (face, phase) = moon(d);
    let words = col()
        .fill_w()
        .kid(text(date(d, "dddd d MMMM"), Type { weight: BOLD, ..BODY }, c.text).fill_w())
        .kid(text(format!("{}  ·  {face} {phase}", relative(d, today)), SMALL, c.text_quiet).fill_w());
    let mut top = row().fill_w().gap(10.0).middle().kid(words);
    if let Some(w) = forecast(look, d) {
        let range = text(format!("{}° / {}°", w.max.round(), w.min.round()), Type { weight: BOLD, ..SMALL }, c.text);
        let chip = row().h(30.0).pad_xy(8.0, 0.0).gap(5.0).middle().round(15.0).bg(c.surface_container_high);
        top = top.kid(chip.kid(icon(weather::icon(&w.icon), 16.0, 1.0, c.text)).kid(range));
    }
    let mut card = col().fill_w().pad_all(12.0).gap(8.0).round(20.0).bg(c.surface_container).kid(top);

    let notes = cal.notes.get(&d.to_string()).map_or(&[][..], Vec::as_slice);
    for (i, note) in notes.iter().enumerate() {
        let id = id.with(("note", d.to_string(), i));
        let hot = ui.hot(id);
        let gone = IconButton { size: 26.0, ..IconButton::new(id.with("close"), "close") }.build(look, ui);
        let words = text(note, Type { lines: 0, ..BODY }, c.text).fill_w();
        let bg = if hot { c.surface_container_highest } else { c.surface_container_high };
        let line = row().fill_w().min_h(34.0).pad([14.0, 7.0, 4.0, 7.0]).gap(6.0).middle().round(12.0).bg(bg).id(id);
        let mark = stack().w(4.0).fill_h().round(2.0).bg(c.tertiary).float((0.0, 0.0), (0.0, 0.0));
        card = card.kid(line.kid(mark).kid(words).kid(gone.opacity(if hot { 1.0 } else { 0.35 }).click(act(Do::Remove(i)))));
    }

    let field = field(id);
    let hint = if notes.is_empty() { "Add a note for this day…" } else { "Add another note…" };
    let ty = FieldLook { text: BODY, ink: c.text, hint: hint.into(), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, field, &cal.draft, ty, |t| act(Do::Draft(t)));
    let edge = ui.glide(field.with("edge"), if ui.focused(field) { 2.0 } else { 0.0 }, m.fast());
    let line = row().fill_w().h(38.0).pad([12.0, 0.0, 14.0, 0.0]).gap(8.0).middle().round(19.0).bg(c.surface_container_highest).edge(edge, c.primary).kid(icon("add", 18.0, 0.0, c.text_quiet)).kid(line);
    card.kid(line)
}

fn foot(look: &Look, ui: &mut Ui<Act>, id: Id, today: Date) -> El<Act> {
    let (cal, c) = (&look.s.quick.calendar, &look.c);
    let (day, days) = (today.day_of_year(), today.days_in_year());
    let done = day as f32 / days as f32;
    let mut line = row().fill_w().gap(10.0).middle().kid(text(format!("Week {}  ·  day {day} of {days}", week(today)), SMALL, c.text_quiet).fill_w());
    if cal.month != today.first_of_month() || cal.picked.is_some() {
        line = line.kid(small_pill(look, ui, id.with("go"), "Today").click(act(Do::Today)));
    }
    let bar = stack().sized(64.0, 6.0).round(3.0).bg(c.surface_container_highest).kid(stack().sized(64.0 * done, 6.0).round(3.0).bg(c.primary));
    line.kid(bar).kid(text(format!("{}%", (done * 100.0).round()), Type { weight: BOLD, ..SMALL }, c.text_quiet))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weeks_start_where_people_say() {
        let first = ["en_US.UTF-8", "ar_IQ.UTF-8", "de_DE.UTF-8", "C"].map(first_weekday);
        assert_eq!(first, [Weekday::Sunday, Weekday::Saturday, Weekday::Monday, Weekday::Monday]);
        assert_eq!((week(Date::constant(2026, 12, 26)), week(Date::constant(2027, 1, 1)), week(Date::constant(2024, 12, 30))), (52, 53, 1));
    }

    #[test]
    fn knows_the_moon() {
        // full on 24 December 2026, new on 9 December 2026
        assert_eq!(moon(Date::constant(2026, 12, 24)).1, "Full moon");
        assert_eq!(moon(Date::constant(2026, 12, 9)).1, "New moon");
    }

    #[test]
    fn notes_come_and_go() {
        let day = Date::constant(2026, 12, 26);
        let mut c = Calendar { month: day.first_of_month(), ..Calendar::default() };
        c.act(Do::Pick(day));
        c.act(Do::Draft("  call home ".into()));
        assert!(c.act(Do::Add).is_none(), "not before the others are read");
        c.loaded = true;
        c.act(Do::Draft("  call home ".into()));
        assert_eq!(c.act(Do::Add).unwrap()["2026-12-26"], ["call home"]);
        assert!(c.act(Do::Add).is_none(), "nothing written");
        assert!(c.act(Do::Remove(3)).is_none());
        assert!(c.act(Do::Remove(0)).unwrap().is_empty());
        c.act(Do::Step(1));
        assert_eq!(c.month, Date::constant(2027, 1, 1));
        c.act(Do::Pick(day));
        assert_eq!((c.month, c.picked), (Date::constant(2026, 12, 1), None));
    }
}
