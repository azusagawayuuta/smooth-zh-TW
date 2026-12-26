//! In a file of its own, because the language is one for the whole process.
use smooth_core::date::{clock, exact, span, Date};
use smooth_core::i18n::{long_date, mins, month, plural, set, short_date, tr, Tongue};
use smooth_core::{codes, quickadd};

#[test]
fn traditional_chinese() {
    set(Tongue::Chinese);
    let d = Date::new(2026, 12, 24);
    assert_eq!((tr("Settings"), tr("Taskbar")), ("設定", "工作列"));
    assert_eq!((long_date(d), short_date(d), month(d)), ("12月24日 星期四".into(), "24日 週四".into(), "2026年12月".into()));
    assert_eq!((plural(1, "window", "windows", [""; 3]), plural(3, "window", "windows", [""; 3])), ("1 個視窗".into(), "3 個視窗".into()));
    assert_eq!([span(20), span(480), span(15180), span(97200), exact(90), mins(5)], ["20秒", "8分鐘", "4小時13分", "1天3小時", "1分30秒", "5 分鐘"].map(String::from));
    assert_eq!((clock(5, false), clock(785, false), clock(785, true)), ("上午 12:05".into(), "下午 1:05".into(), "13:05".into()));
    let e = quickadd::parse("看牙醫 明天 15:30", d).unwrap();
    assert_eq!((e.title.as_str(), e.day, e.minutes), ("看牙醫", d.add(1), Some(930)));
    assert_eq!((quickadd::duration("1小時30分"), quickadd::duration("10 分鐘")), (Some(5400), Some(600)));
    assert_eq!(codes::find("您的驗證碼是 482913，請勿告訴他人").as_deref(), Some("482913"));
}
#[test]
fn both_files_have_the_same_texts() {
    let keys = |f: &'static str| f.lines().map(|l| l.split_once(" = ").expect(l)).collect::<std::collections::HashMap<_, _>>();
    let (pl, zh) = (keys(include_str!("../src/pl.txt")), keys(include_str!("../src/zh.txt")));
    for (k, _) in pl {
        let t = zh.get(k).unwrap_or_else(|| panic!("{k}"));
        assert_eq!(k.matches("{}").count(), t.matches("{}").count(), "{k}");
    }
}
