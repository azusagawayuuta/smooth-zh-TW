//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tongue {
    #[default]
    English,
    Polish,
    /// Traditional Chinese, the way it is written in Taiwan.
    Chinese,
}

static TONGUE: AtomicU8 = AtomicU8::new(0);

pub fn set(t: Tongue) {
    TONGUE.store(t as u8, Ordering::Relaxed);
}
pub fn polish() -> bool {
    TONGUE.load(Ordering::Relaxed) == Tongue::Polish as u8
}
pub fn chinese() -> bool {
    TONGUE.load(Ordering::Relaxed) == Tongue::Chinese as u8
}

type Table = HashMap<&'static str, &'static str>;
fn read(file: &'static str) -> Table {
    file.lines().filter_map(|l| l.split_once(" = ")).collect()
}
fn pl() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| read(include_str!("pl.txt")))
}
fn zh() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| read(include_str!("zh.txt")))
}

pub fn tr(en: &'static str) -> &'static str {
    let table = if polish() {
        pl()
    } else if chinese() {
        zh()
    } else {
        return en;
    };
    table.get(en).copied().unwrap_or(en)
}
/// Is it there in every language?
pub fn known(en: &str) -> bool {
    pl().contains_key(en) && zh().contains_key(en)
}

/// `5 min`
pub fn mins(n: i64) -> String {
    format!("{n} {}", if chinese() { "分鐘" } else { "min" })
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
/// Chinese has one form, kept in `zh.txt` under the English plural.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = if polish() {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if chinese() {
        zh().get(many).copied().unwrap_or(many)
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_ZH: [&str; 7] = ["週一", "週二", "週三", "週四", "週五", "週六", "週日"];

pub fn weekday(w: usize) -> &'static str {
    if polish() {
        DAYS_PL[w % 7]
    } else if chinese() {
        DAYS_ZH[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if polish() {
        SHORT_PL[w % 7]
    } else if chinese() {
        SHORT_ZH[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
/// `December 2026` / `Grudzień 2026` / `2026年12月`.
pub fn month(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if chinese() {
        format!("{}年{}月", d.y, d.m)
    } else {
        format!("{} {}", if polish() { MONTHS_PL_NOM[i] } else { MONTHS[i] }, d.y)
    }
}
/// `Thu 24` / `czw. 24` / `24日 週四`.
pub fn short_date(d: crate::date::Date) -> String {
    let w = weekday_short(d.weekday());
    if chinese() {
        format!("{}日 {w}", d.d)
    } else {
        format!("{w} {}", d.d)
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `12月24日 星期四`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if polish() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i])
    } else if chinese() {
        format!("{}月{}日 {}", d.m, d.d, weekday(d.weekday()))
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set(Tongue::Polish);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set(Tongue::English);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
