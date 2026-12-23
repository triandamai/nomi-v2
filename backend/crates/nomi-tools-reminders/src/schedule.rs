use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    Daily,
    Weekdays,
    Weekly(u32),
    Monthly(u32),
}

impl Repeat {
    pub fn parse(recurrence: &str, weekday: Option<i16>, day_of_month: Option<i16>, from: NaiveDate) -> Option<Self> {
        match recurrence {
            "daily" => Some(Repeat::Daily),
            "weekdays" => Some(Repeat::Weekdays),
            "weekly" => Some(Repeat::Weekly(weekday.map_or(from.weekday().num_days_from_sunday(), |day| day as u32))),
            "monthly" => Some(Repeat::Monthly(day_of_month.map_or(from.day(), |day| day as u32))),
            _ => None,
        }
    }

    fn falls_on(self, date: NaiveDate) -> bool {
        match self {
            Repeat::Daily => true,
            Repeat::Weekdays => date.weekday().number_from_monday() <= 5,
            Repeat::Weekly(weekday) => date.weekday().num_days_from_sunday() == weekday,
            Repeat::Monthly(day) => date.day() == day.min(last_day_of_month(date)),
        }
    }
}

fn last_day_of_month(date: NaiveDate) -> u32 {
    (28..=31).rev().find(|day| date.with_day(*day).is_some()).unwrap_or(28)
}

pub fn at_local_time(date: NaiveDate, time: NaiveTime, zone: Tz) -> DateTime<Utc> {
    let local = date.and_time(time);
    zone.from_local_datetime(&local)
        .earliest()
        .or_else(|| zone.from_local_datetime(&(local + Duration::hours(1))).earliest())
        .map_or_else(|| Utc.from_utc_datetime(&local), |at| at.with_timezone(&Utc))
}

pub fn next_run(after: DateTime<Utc>, time: NaiveTime, repeat: Repeat, zone: Tz) -> DateTime<Utc> {
    let mut date = after.with_timezone(&zone).date_naive();
    loop {
        let at = at_local_time(date, time, zone);
        if at > after && repeat.falls_on(date) {
            return at;
        }
        date += Duration::days(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::{America::New_York, Asia::Jakarta};

    fn time(text: &str) -> NaiveTime {
        NaiveTime::parse_from_str(text, "%H:%M").unwrap()
    }

    fn local(after: DateTime<Utc>, at: &str, repeat: Repeat, zone: Tz) -> String {
        next_run(after, time(at), repeat, zone).with_timezone(&zone).format("%a %Y-%m-%d %H:%M").to_string()
    }

    #[test]
    fn runs_later_today_when_the_time_is_still_ahead() {
        let nine_in_jakarta = Utc.with_ymd_and_hms(2026, 12, 23, 2, 0, 0).unwrap();
        assert_eq!(local(nine_in_jakarta, "10:00", Repeat::Daily, Jakarta), "Wed 2026-12-23 10:00");
        assert_eq!(local(nine_in_jakarta, "08:00", Repeat::Daily, Jakarta), "Thu 2026-12-24 08:00");
    }

    #[test]
    fn weekdays_skip_the_weekend() {
        let friday_noon = Utc.with_ymd_and_hms(2026, 12, 25, 5, 0, 0).unwrap();
        assert_eq!(local(friday_noon, "08:00", Repeat::Weekdays, Jakarta), "Mon 2026-12-28 08:00");
    }

    #[test]
    fn a_week_day_is_the_persons_own_day() {
        let monday_six = Utc.with_ymd_and_hms(2026, 9, 20, 23, 0, 0).unwrap();
        assert_eq!(local(monday_six, "06:00", Repeat::Weekly(1), Jakarta), "Mon 2026-09-28 06:00");
    }

    #[test]
    fn the_31st_becomes_the_last_day_of_a_short_month() {
        let january = Utc.with_ymd_and_hms(2026, 1, 31, 12, 0, 0).unwrap();
        assert_eq!(local(january, "08:00", Repeat::Monthly(31), Jakarta), "Sat 2026-02-28 08:00");
    }

    #[test]
    fn keeps_its_clock_time_when_the_clocks_change() {
        let before_spring = Utc.with_ymd_and_hms(2026, 3, 7, 14, 0, 0).unwrap();
        assert_eq!(local(before_spring, "08:00", Repeat::Daily, New_York), "Sun 2026-03-08 08:00");
        assert_eq!(local(before_spring, "02:30", Repeat::Daily, New_York), "Sun 2026-03-08 03:30");
    }
}
