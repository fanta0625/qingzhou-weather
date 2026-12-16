use chrono::{Datelike, NaiveDate, TimeDelta, Utc};
use tyme4rs::tyme::{Culture, Tyme, solar::SolarDay};

pub fn branch(hour: u32) -> &'static str {
    [
        "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
    ][((hour + 1) % 24 / 2) as usize]
}
pub fn hour_of(s: &str) -> u32 {
    s.get(..2).and_then(|a| a.parse().ok()).unwrap_or_default()
}
pub fn local_date(offset: i32) -> NaiveDate {
    (Utc::now() + TimeDelta::seconds(offset as i64)).date_naive()
}
pub struct CalendarDay {
    pub date: NaiveDate,
    pub lunar: String,
}
impl CalendarDay {
    pub fn weekday(&self) -> &'static str {
        [
            "星期一",
            "星期二",
            "星期三",
            "星期四",
            "星期五",
            "星期六",
            "星期日",
        ][self.date.weekday().num_days_from_monday() as usize]
    }
    pub fn weekend(&self) -> bool {
        matches!(
            self.date.weekday(),
            chrono::Weekday::Sat | chrono::Weekday::Sun
        )
    }
}
pub struct Almanac {
    pub date: NaiveDate,
    pub lunar: String,
    pub term: String,
    pub phenology: String,
    pub days: [CalendarDay; 7],
}
impl Almanac {
    pub fn new(date: NaiveDate) -> Self {
        let solar = SolarDay::from_ymd(
            date.year() as isize,
            date.month() as usize,
            date.day() as usize,
        );
        let lunar = solar.get_lunar_day();
        let month = lunar.get_lunar_month();
        let year = month.get_lunar_year().get_sixty_cycle().get_name();
        let ph = solar.get_phenology();
        Self {
            date,
            lunar: format!(
                "{}年  {}{}",
                year,
                month
                    .get_name()
                    .replace("十一月", "冬月")
                    .replace("十二月", "腊月"),
                lunar.get_name()
            ),
            term: solar.get_term().get_name(),
            phenology: format!("{}{}", ph.get_three_phenology().get_name(), ph.get_name()),
            days: std::array::from_fn(|i| CalendarDay {
                date: date + TimeDelta::days(i as i64),
                lunar: solar.next(i as isize).get_lunar_day().get_name(),
            }),
        }
    }
}
#[test]
fn calendar_boundaries() {
    assert_eq!(branch(23), "子");
    assert_eq!(branch(0), "子");
    assert_eq!(branch(21), "亥");
    let data = Almanac::new(NaiveDate::from_ymd_opt(2026, 2, 17).unwrap());
    assert_eq!(data.days[0].lunar, "初一");
    assert!(data.lunar.starts_with("丙午年"));
}

#[test]
fn weekdays_wrap_across_year_and_week() {
    let cal = Almanac::new(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
    assert_eq!(
        cal.days.each_ref().map(CalendarDay::weekday),
        [
            "星期四",
            "星期五",
            "星期六",
            "星期日",
            "星期一",
            "星期二",
            "星期三"
        ]
    );
    assert_eq!(
        cal.days[1].date,
        NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
    );
    assert_eq!(
        cal.days.each_ref().map(CalendarDay::weekend),
        [false, false, true, true, false, false, false]
    );
}
