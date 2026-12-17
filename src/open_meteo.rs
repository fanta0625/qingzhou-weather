//! Open-Meteo's public, non-commercial endpoints. Never attach QWeather headers.
use super::*;
use chrono::NaiveDate;
use pinyin::ToPinyin;

const INVALID: &str = "Open-Meteo 数据不完整，请稍后刷新";
const MISSING: &str = "未找到城市，请尝试拼音或输入纬度,经度";

async fn load(req: reqwest::RequestBuilder, manual: bool) -> Result<Value> {
    if !manual {
        crate::limits::reserve()?;
    }
    let res = req
        .send()
        .await
        .map_err(|_| "无法连接 Open-Meteo，请检查网络")?;
    match res.status().as_u16() {
        200 => res.json().await.map_err(|_| INVALID),
        429 => Err("Open-Meteo 请求过于频繁，请稍后再试"),
        _ => Err("Open-Meteo 暂时无法提供数据"),
    }
}

fn short_name(s: &str) -> &str {
    s.strip_suffix('市')
        .filter(|n| n.chars().count() >= 2)
        .unwrap_or(s)
}
fn spelling(city: &str) -> String {
    let city = short_name(city);
    // Common polyphonic characters whose first reading is wrong for a city.
    let mut result = String::new();
    for (i, c) in city.chars().enumerate() {
        match c {
            '长' if i == 0 => result.push_str("chang"),
            '重' if city.starts_with("重庆") && i == 0 => result.push_str("chong"),
            _ => {
                if let Some(py) = c.to_pinyin() {
                    result.push_str(py.plain())
                } else {
                    result.push(c)
                }
            }
        }
    }
    result
}

fn best<'a>(data: &'a Value, city: &str) -> Option<&'a Value> {
    let rank = |v: &Value| {
        let same = v["name"]
            .as_str()
            .is_some_and(|n| short_name(n) == short_name(city));
        let admin = matches!(
            v["feature_code"].as_str(),
            Some("PPLC" | "PPLA" | "PPLA2" | "PPLA3" | "PPLA4")
        );
        (
            same && admin,
            admin,
            same,
            v["population"].as_u64().unwrap_or_default(),
        )
    };
    let list = data["results"].as_array()?;
    if city.is_ascii() {
        return list.first();
    }
    list.iter().rev().max_by_key(|v| rank(v))
}

async fn search(client: &Client, city: &str, manual: bool) -> Result<((f64, f64), String)> {
    if let Some((lat, lon)) = city.split_once([',', '，']) {
        let coords = point(
            lat.trim().parse().map_err(|_| MISSING)?,
            lon.trim().parse().map_err(|_| MISSING)?,
        )
        .map_err(|_| MISSING)?;
        return Ok((coords, "指定位置".into()));
    }
    let lookup = |name: &str| {
        client
            .get("https://geocoding-api.open-meteo.com/v1/search")
            .query(&[("name", name), ("language", "zh"), ("count", "20")])
    };
    let py = spelling(city);
    let raw = load(lookup(city), manual).await?;
    let original = best(&raw, city);
    let exact = original.is_some_and(|v| {
        v["name"]
            .as_str()
            .is_some_and(|n| short_name(n) == short_name(city))
            && v["feature_code"]
                .as_str()
                .is_some_and(|s| s.starts_with("PPLA") || s == "PPLC")
    });
    let other = if !exact && py != city {
        Some(load(lookup(&py), manual).await?)
    } else {
        None
    };
    let v = other
        .as_ref()
        .and_then(|d| best(d, city))
        .or(original)
        .ok_or(MISSING)?;
    let name = v["name"].as_str().ok_or(MISSING)?;
    let label = if !city.is_ascii() && name.is_ascii() {
        city
    } else {
        name
    };
    Ok((
        point(
            number(&v["latitude"]).map_err(|_| MISSING)?,
            number(&v["longitude"]).map_err(|_| MISSING)?,
        )
        .map_err(|_| MISSING)?,
        label.to_owned(),
    ))
}

pub(super) async fn locate(
    client: &Client,
    a: &Account,
    query: String,
    manual: bool,
) -> Result<Place> {
    let ((lat, lon), name) = if a.auto {
        auto_position(client).await?
    } else {
        search(client, &a.city, manual).await?
    };
    Ok(Place {
        name,
        lat: (lat * 100.).round() / 100.,
        lon: (lon * 100.).round() / 100.,
        query,
        located: Utc::now().timestamp(),
        tz: None,
        credits: vec![],
    })
}

pub(super) async fn forecast(client: &Client, place: Place, manual: bool) -> Result<Report> {
    let coords = [("latitude", place.lat), ("longitude", place.lon)];
    let data=load(client.get("https://api.open-meteo.com/v1/forecast").query(&coords).query(&[
        ("timezone","auto"),("timeformat","unixtime"),("wind_speed_unit","ms"),
        ("current","temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code,cloud_cover,pressure_msl,wind_speed_10m,wind_direction_10m,wind_gusts_10m,visibility,uv_index"),
        ("hourly","temperature_2m,weather_code,is_day"),
        ("daily","weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset"),
        ("forecast_days","7")
    ]),manual).await?;
    let mut report = parse_forecast(place, data)?;
    if let Ok(air) = load(
        client
            .get("https://air-quality-api.open-meteo.com/v1/air-quality")
            .query(&coords)
            .query(&[("current", "us_aqi")])
            .timeout(Duration::from_secs(5)),
        manual,
    )
    .await
        && let Some(aqi) = int(&air["current"]["us_aqi"])
    {
        report.details.aqi = Some(format!("{aqi} US"));
        report.credits.push("CAMS ENSEMBLE / CAMS Global".into());
    }
    Ok(report)
}

fn int(v: &Value) -> Option<i32> {
    v.as_f64().map(|n| n.round() as i32)
}
fn condition(v: &Value) -> (u16, &'static str) {
    match v.as_u64() {
        Some(0) => (100, "晴"),
        Some(1) => (102, "少云"),
        Some(2) => (101, "多云"),
        Some(3) => (104, "阴"),
        Some(45 | 48) => (501, "雾"),
        Some(51 | 53 | 55) => (309, "毛毛雨"),
        Some(56 | 57 | 66 | 67) => (313, "冻雨"),
        Some(61) => (305, "小雨"),
        Some(63) => (306, "中雨"),
        Some(65) => (307, "大雨"),
        Some(71 | 77) => (400, "小雪"),
        Some(73) => (401, "中雪"),
        Some(75) => (402, "大雪"),
        Some(80 | 81) => (300, "阵雨"),
        Some(82) => (301, "强阵雨"),
        Some(85 | 86) => (407, "阵雪"),
        Some(95) => (302, "雷阵雨"),
        Some(96 | 99) => (304, "雷阵雨伴冰雹"),
        _ => (999, "未知"),
    }
}
fn local(place: &Place, v: &Value) -> Option<DateTime<FixedOffset>> {
    let utc = DateTime::from_timestamp(v.as_i64()?, 0)?;
    Some(utc.with_timezone(&place.tz?).fixed_offset())
}
pub(super) fn solar(place: &Place, daily: &Value, date: NaiveDate) -> Solar {
    let Some(i) = daily["time"].as_array().and_then(|a| {
        a.iter()
            .position(|v| local(place, v).is_some_and(|t| t.date_naive() == date))
    }) else {
        return Solar::default();
    };
    let hour = |key: &str| local(place, &daily[key][i]).map(|d| clock(&d));
    Solar {
        rise: hour("sunrise"),
        set: hour("sunset"),
        ..Solar::default()
    }
}
fn hour(t: DateTime<FixedOffset>, temp: &Value, weather: &Value, day: &Value) -> Result<Hour> {
    let (code, text) = condition(weather);
    Ok(Hour {
        label: t.format("%H:%M").to_string(),
        temp: int(temp).ok_or(INVALID)?,
        code,
        text: text.into(),
        night: day == 0,
    })
}

fn parse_forecast(mut place: Place, mut data: Value) -> Result<Report> {
    place.tz = Some(
        data["timezone"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or(INVALID)?,
    );
    let now = &data["current"];
    let date = local(&place, &now["time"]).ok_or(INVALID)?;
    let mut hours = vec![hour(
        date,
        &now["temperature_2m"],
        &now["weather_code"],
        &now["is_day"],
    )?];
    let hourly = &data["hourly"];
    let mut slot = date.timestamp().div_euclid(3600) + 2;
    for (i, v) in hourly["time"].as_array().ok_or(INVALID)?.iter().enumerate() {
        let t = local(&place, v).ok_or(INVALID)?;
        let stamp = t.timestamp().div_euclid(3600);
        if stamp >= slot {
            hours.push(hour(
                t,
                &hourly["temperature_2m"][i],
                &hourly["weather_code"][i],
                &hourly["is_day"][i],
            )?);
            slot = stamp + 2;
            if hours.len() == 12 {
                break;
            }
        }
    }
    if hours.len() < 2 {
        return Err(INVALID);
    }
    let daily = &data["daily"];
    let mut days = Vec::new();
    for (i, v) in daily["time"]
        .as_array()
        .ok_or(INVALID)?
        .iter()
        .take(7)
        .enumerate()
    {
        let (code, text) = condition(&daily["weather_code"][i]);
        days.push(Day {
            date: Some(local(&place, v).ok_or(INVALID)?.date_naive()),
            high: int(&daily["temperature_2m_max"][i]),
            low: int(&daily["temperature_2m_min"][i]),
            code,
            text: text.into(),
        });
    }
    let today = days
        .iter()
        .find(|d| d.date == Some(date.date_naive()))
        .ok_or(INVALID)?;
    let high = today.high.ok_or(INVALID)?;
    let low = today.low.ok_or(INVALID)?;
    let sun = solar(&place, daily, date.date_naive());
    let float = |key: &str| now[key].as_f64().map(|n| n as f32);
    let speed = float("wind_speed_10m");
    let scale = speed.map(|ms| {
        [
            0.3, 1.6, 3.4, 5.5, 8., 10.8, 13.9, 17.2, 20.8, 24.5, 28.5, 32.7,
        ]
        .partition_point(|&boundary| ms >= boundary) as i32
    });
    let details = Details {
        gust: float("wind_gusts_10m"),
        precipitation: float("precipitation"),
        cloud_cover: float("cloud_cover"),
        feels: int(&now["apparent_temperature"]),
        humidity: int(&now["relative_humidity_2m"]),
        visibility: now["visibility"].as_f64().map(|m| m / 1000.),
        pressure: int(&now["pressure_msl"]),
        scale,
        direction: wind_direction(&now["wind_direction_10m"]),
        uv: int(&now["uv_index"]),
        aqi: None,
        dawn: sun.rise.map(|_| Solar::label(sun.rise)),
        dusk: sun.set.map(|_| Solar::label(sun.set)),
        days,
        date: Some(date.date_naive()),
    };
    let fetched = Utc::now().timestamp();
    Ok(Report {
        place,
        details,
        hours,
        high,
        low,
        fetched,
        observed: date.format("%m-%d %H:%M").to_string(),
        offset: date.offset().local_minus_utc(),
        wind: speed.unwrap_or_default(),
        angle: float("wind_direction_10m").unwrap_or_default(),
        sunrise: sun.rise.unwrap_or(6.),
        sunset: sun.set.unwrap_or(18.),
        credits: vec!["Open-Meteo.com (CC BY 4.0)".into(), "GeoNames".into()],
        hourly_cache: None,
        air_cache: None,
        daily_cache: Some(Part {
            at: fetched,
            data: data["daily"].take(),
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_and_legacy_accounts_have_separate_caches() {
        let fresh = Account::default();
        assert!(fresh.open_meteo && fresh.auto && fresh.hourly && fresh.key.is_empty());
        let legacy: Account = serde_json::from_value(
            json!({"host":"a.xy.qweatherapi.com","key":"fixture","auto":true,"city":""}),
        )
        .unwrap();
        assert!(!legacy.open_meteo);
        let mut report = Report::demo();
        report.fetched = 1;
        report.place.query = fresh.query();
        assert!(report.matches(&fresh));
        assert!(!report.matches(&legacy));
    }

    #[test]
    fn chinese_cities_prefer_matching_administrative_centres() {
        assert_eq!(spelling("长治市"), "changzhi");
        assert_eq!(spelling("重庆"), "chongqing");
        let data = json!({"results":[{"name":"宿州市","feature_code":"PPLA2"},{"name":"苏州","feature_code":"PPL"},{"name":"苏州","feature_code":"PPLA2"}]});
        assert_eq!(best(&data, "苏州市").unwrap(), &data["results"][2]);
    }

    #[test]
    fn rejects_private_addresses_before_geolocation() {
        for addr in [
            "127.0.0.1",
            "192.168.1.2",
            "100.64.1.1",
            "::1",
            "::ffff:10.0.0.1",
            "fe80::1",
            "fd00::2",
            "bad",
        ] {
            assert!(public_ip(&json!({"ip":addr})).is_err());
        }
        assert!(public_ip(&json!({"ip":"8.8.8.8"})).is_ok());
    }

    #[test]
    fn forecast_uses_local_dates_and_next_day_sunrise() {
        let mut place = Report::demo().place;
        place.query = Account::default().query();
        let start = DateTime::parse_from_rfc3339("2026-01-01T00:00:00+08:00")
            .unwrap()
            .timestamp();
        let t = |h: i64| start + h * 3600;
        let data = json!({
            "timezone":"Asia/Shanghai",
            "current":{"time":t(23),"temperature_2m":-0.8,"weather_code":71,"is_day":0,"visibility":4500,"wind_speed_10m":3.4,"wind_direction_10m":90},
            "hourly":{"time":[t(24),t(25)],"temperature_2m":[0,2],"weather_code":[0,61],"is_day":[0,0]},
            "daily":{"time":[t(0),t(24)],"sunrise":[t(7),t(30)],"sunset":[t(17),t(42)],"temperature_2m_max":[3,4],"temperature_2m_min":[-2,-1],"weather_code":[71,61]}
        });
        let report = parse_forecast(place, data).unwrap();
        assert_eq!(report.observed, "01-01 23:00");
        assert_eq!(report.hours[1].label, "01:00");
        assert_eq!(report.hours[0].code, 400);
        assert_eq!(report.hours[1].code, 305);
        assert!(report.hours[1].night);
        assert_eq!(report.details.visibility, Some(4.5));
        assert_eq!(report.details.scale, Some(3));
        assert_eq!(report.details.direction, "东风");
        let tomorrow = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        assert_eq!(report.solar(tomorrow).rise, Some(6.));
        assert_eq!(report.solar(tomorrow.succ_opt().unwrap()), Solar::default());
    }

    #[test]
    fn invalid_response_cannot_replace_the_cache() {
        assert!(parse_forecast(Report::demo().place, json!({})).is_err());
        assert!(parse_forecast(Report::demo().place, json!({"timezone":"Asia/Tokyo"})).is_err());
    }
}
