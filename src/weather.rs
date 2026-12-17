use crate::store::{self, Result};
use chrono::{DateTime, FixedOffset, Timelike, Utc};
use reqwest::{Client, header::HeaderValue};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use zeroize::Zeroize;

#[path = "open_meteo.rs"]
mod open_meteo;

#[derive(Serialize, Deserialize)]
pub struct Account {
    // Pre-0.1.4 accounts were always QWeather.
    #[serde(default)]
    pub open_meteo: bool,
    pub host: String,
    pub key: String,
    pub auto: bool,
    pub city: String,
    #[serde(default)]
    pub hourly: bool,
}
impl Default for Account {
    fn default() -> Self {
        Self {
            open_meteo: true,
            host: String::new(),
            key: String::new(),
            auto: true,
            city: String::new(),
            hourly: true,
        }
    }
}
impl Account {
    pub fn load() -> Result<Option<Self>> {
        Ok(Some(
            store::load(store::ACCOUNT)?
                .or_else(bundled_account)
                .unwrap_or_default(),
        ))
    }

    pub fn query(&self) -> String {
        let prefix = if self.open_meteo { "open-meteo:" } else { "" };
        if self.auto {
            format!("{prefix}auto:")
        } else {
            format!("{prefix}city:{}", self.city)
        }
    }
}
// A saved account always takes precedence over the distributor's defaults.
pub fn bundled_account() -> Option<Account> {
    let host = host(option_env!("QINGZHOU_DEFAULT_HOST")?).ok()?;
    let key = option_env!("QINGZHOU_DEFAULT_KEY")?.trim();
    if key.len() > 256 || key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return None;
    }
    Some(Account {
        open_meteo: false,
        host,
        key: key.to_owned(),
        auto: true,
        city: String::new(),
        hourly: true,
    })
}
impl Drop for Account {
    fn drop(&mut self) {
        self.key.zeroize();
        self.host.zeroize();
    }
}
pub fn host(raw: &str) -> Result<String> {
    let lower = raw.trim().to_ascii_lowercase();
    let h = lower
        .strip_prefix("https://")
        .unwrap_or(&lower)
        .trim_end_matches('/');
    if h.len() > 253
        || !h.ends_with(".qweatherapi.com")
        || !h.split('.').all(|s| {
            !s.is_empty()
                && s.len() <= 63
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err("请填写控制台专属 Host，域名应以 .qweatherapi.com 结尾");
    }
    Ok(h.into())
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place {
    pub name: String,
    lat: f64,
    lon: f64,
    query: String,
    located: i64,
    #[serde(default)]
    tz: Option<chrono_tz::Tz>,
    credits: Vec<String>,
}
impl Place {
    fn local(&self, time: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
        match self.tz {
            Some(zone) => time.with_timezone(&zone).fixed_offset(),
            None => time,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hour {
    pub label: String,
    pub temp: i32,
    pub text: String,
    pub code: u16,
    pub night: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Part {
    at: i64,
    data: Value,
}
impl Part {
    fn fresh(&self, now: i64, ttl: i64, offset: i32) -> bool {
        let day = |stamp: i64| (stamp + offset as i64).div_euclid(86400);
        (0..ttl).contains(&(now - self.at)) && day(self.at) == day(now)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Day {
    #[serde(default)]
    date: Option<chrono::NaiveDate>,
    pub high: Option<i32>,
    pub low: Option<i32>,
    pub code: u16,
    pub text: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Details {
    #[serde(default)]
    pub gust: Option<f32>,
    #[serde(default)]
    pub precipitation: Option<f32>,
    #[serde(default)]
    pub cloud_cover: Option<f32>,
    pub feels: Option<i32>,
    pub humidity: Option<i32>,
    pub visibility: Option<f64>,
    pub pressure: Option<i32>,
    pub scale: Option<i32>,
    pub direction: String,
    pub uv: Option<i32>,
    pub aqi: Option<String>,
    pub dawn: Option<String>,
    pub dusk: Option<String>,
    pub days: Vec<Day>,
    pub date: Option<chrono::NaiveDate>,
}
impl Details {
    pub fn day_on(&self, date: chrono::NaiveDate, today: chrono::NaiveDate) -> Option<&Day> {
        // Older caches only have the observation date. Demo data rolls with today.
        let start = self.date.unwrap_or(today);
        self.days.iter().enumerate().find_map(|(i, day)| {
            let forecast = day
                .date
                .unwrap_or_else(|| start + chrono::TimeDelta::days(i as i64));
            (forecast == date).then_some(day)
        })
    }
}
/// Civil dawn, sunrise, solar noon, sunset and civil dusk, in local decimal hours.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Solar {
    pub dawn: Option<f32>,
    pub rise: Option<f32>,
    pub noon: Option<f32>,
    pub set: Option<f32>,
    pub dusk: Option<f32>,
}
impl Solar {
    pub fn daylight(rise: f32, set: f32) -> Self {
        Self {
            rise: Some(rise),
            set: Some(set),
            ..Self::default()
        }
    }
    pub fn label(value: Option<f32>) -> String {
        value.map_or_else(
            || "—".into(),
            |hour| {
                let min = (hour * 60. + 0.001).floor() as u32;
                format!("{:02}:{:02}", min / 60, min % 60)
            },
        )
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub place: Place,
    pub fetched: i64,
    pub offset: i32,
    pub observed: String,
    pub hours: Vec<Hour>,
    pub high: i32,
    pub low: i32,
    pub wind: f32,
    pub angle: f32,
    pub sunrise: f32,
    pub sunset: f32,
    pub credits: Vec<String>,
    #[serde(default)]
    hourly_cache: Option<Part>,
    #[serde(default)]
    daily_cache: Option<Part>,
    #[serde(default)]
    pub details: Details,
    #[serde(default)]
    air_cache: Option<Part>,
}
impl Report {
    pub fn demo() -> Self {
        let hours = [
            ("21:00", 0, "小雪", 400),
            ("23:00", -1, "小雪", 400),
            ("01:00", -2, "小雪", 400),
            ("03:00", -3, "阴", 104),
            ("05:00", -4, "多云", 101),
            ("07:00", -1, "晴", 100),
            ("09:00", 1, "晴", 100),
            ("11:00", 3, "晴", 100),
            ("13:00", 4, "晴", 100),
            ("15:00", 3, "多云", 101),
            ("17:00", 1, "多云", 101),
            ("19:00", -1, "晴", 150),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (s, t, w, c))| Hour {
            label: s.into(),
            temp: t,
            text: w.into(),
            code: c,
            night: i < 5 || i == 11,
        })
        .collect();
        Self {
            place: Place {
                name: "庐山".into(),
                lat: 29.56,
                lon: 115.98,
                query: "".into(),
                located: 0,
                tz: None,
                credits: vec![],
            },
            fetched: 0,
            offset: 28800,
            observed: "21:00".into(),
            hours,
            high: 3,
            low: -4,
            wind: 4.2,
            angle: 0.,
            sunrise: 415. / 60.,
            sunset: 1039. / 60.,
            credits: vec![],
            hourly_cache: None,
            daily_cache: None,
            air_cache: None,
            details: Details {
                gust: Some(6.5),
                precipitation: None,
                cloud_cover: None,
                feels: Some(-4),
                humidity: Some(78),
                visibility: Some(4.5),
                pressure: Some(1026),
                scale: Some(3),
                direction: "北风".into(),
                uv: Some(0),
                aqi: Some("16".into()),
                dawn: Some("06:55".into()),
                dusk: Some("17:19".into()),
                date: None,
                days: [
                    (-4, 3, 400, "小雪"),
                    (-5, 4, 100, "晴"),
                    (-3, 6, 100, "晴"),
                    (-2, 5, 104, "阴"),
                    (-1, 4, 500, "雾"),
                    (-3, 6, 100, "晴"),
                    (-2, 7, 101, "多云"),
                ]
                .map(|(low, high, code, text)| Day {
                    date: None,
                    low: Some(low),
                    high: Some(high),
                    code,
                    text: text.into(),
                })
                .to_vec(),
            },
        }
    }
    pub fn is_open_meteo(&self) -> bool {
        self.place.query.starts_with("open-meteo:")
    }
    pub fn matches(&self, a: &Account) -> bool {
        self.place.query == a.query() && !self.hours.is_empty() && self.fetched > 0
    }
    pub fn local_now(&self) -> DateTime<FixedOffset> {
        let offset = FixedOffset::east_opt(self.offset).unwrap_or(chrono::Offset::fix(&Utc));
        self.place.local(Utc::now().with_timezone(&offset))
    }
    pub fn remaining(&self, now: i64, interval: i64) -> i64 {
        let age = now - self.fetched;
        let since_location = now - self.place.located;
        if self.details.date.is_none()
            || self.fetched <= 0
            || age < 0
            || !(0..86400).contains(&since_location)
        {
            return 0;
        }
        let day_remaining = 86400 - (self.fetched + self.offset as i64).rem_euclid(86400);
        (interval.min(day_remaining) - age)
            .min(86400 - since_location)
            .max(0)
    }
    // Retain the full daily response. If the network is unavailable after
    // midnight, look up today's ephemeris instead of reusing yesterday's.
    pub fn solar(&self, date: chrono::NaiveDate) -> Solar {
        if self.fetched == 0 {
            return Solar::daylight(self.sunrise, self.sunset);
        }
        if self.is_open_meteo()
            && let Some(daily) = &self.daily_cache
        {
            return open_meteo::solar(&self.place, &daily.data, date);
        }
        if let Some(days) = self
            .daily_cache
            .as_ref()
            .and_then(|p| p.data["days"].as_array())
        {
            for day in days {
                let astro = &day["astro"];
                let start = time(&day["forecastStartTime"])
                    .or_else(|_| time(&astro["sunrise"]))
                    .or_else(|_| time(&astro["sunset"]));
                if start.is_ok_and(|d| self.place.local(d).date_naive() == date) {
                    let get =
                        |key: &str| time(&astro[key]).ok().map(|d| clock(&self.place.local(d)));
                    return Solar {
                        dawn: get("civilDawn"),
                        rise: get("sunrise"),
                        noon: get("solarNoon"),
                        set: get("sunset"),
                        dusk: get("civilDusk"),
                    };
                }
            }
        }
        if self.details.date == Some(date) {
            return Solar {
                rise: self.details.dawn.as_ref().map(|_| self.sunrise),
                set: self.details.dusk.as_ref().map(|_| self.sunset),
                ..Solar::default()
            };
        }
        Solar::default()
    }
}
const FORMAT: &str = "和风天气数据不完整，请稍后刷新";
const IP_ERROR: &str = "IP 定位失败，请在设置中切换为手动城市";
fn number(v: &Value) -> Result<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|n| n.is_finite())
        .ok_or(FORMAT)
}
fn time(v: &Value) -> Result<DateTime<FixedOffset>> {
    let s = v.as_str().ok_or(FORMAT)?;
    DateTime::parse_from_rfc3339(s)
        .or_else(|_| DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M%:z"))
        .or_else(|_| DateTime::parse_from_str(&s.replace('Z', "+00:00"), "%Y-%m-%dT%H:%M%:z"))
        .map_err(|_| FORMAT)
}
fn clock(d: &DateTime<FixedOffset>) -> f32 {
    d.num_seconds_from_midnight() as f32 / 3600.
}
fn credit(v: &Value, list: &mut Vec<String>) {
    if let Some(items) = v
        .pointer("/metadata/attributions")
        .and_then(Value::as_array)
    {
        for item in items {
            let s = item
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| item.to_string());
            if !list.contains(&s) {
                list.push(s)
            }
        }
    }
}
fn point(lat: f64, lon: f64) -> Result<(f64, f64)> {
    if lat.abs() <= 90. && lon.abs() <= 180. {
        Ok((lat, lon))
    } else {
        Err(FORMAT)
    }
}
fn ip_coordinates(v: &Value) -> Result<(f64, f64)> {
    if let Some(loc) = v["loc"].as_str() {
        let (lat, lon) = loc.split_once(',').ok_or(IP_ERROR)?;
        return point(
            lat.parse().map_err(|_| IP_ERROR)?,
            lon.parse().map_err(|_| IP_ERROR)?,
        );
    }
    if v["success"] != true {
        return Err(IP_ERROR);
    }
    point(number(&v["latitude"])?, number(&v["longitude"])?)
}
fn public_ip(v: &Value) -> Result<String> {
    let ip = v["ip"].as_str().ok_or(IP_ERROR)?.trim();
    use std::net::IpAddr;
    let addr = ip.parse::<IpAddr>().map_err(|_| IP_ERROR)?.to_canonical();
    let private = match addr {
        IpAddr::V4(v) => {
            v.is_private()
                || v.is_link_local()
                || v.is_broadcast()
                || v.octets()[0] == 0
                || matches!(v.octets(), [100, 64..=127, _, _])
        }
        IpAddr::V6(v) => v.is_unique_local() || v.is_unicast_link_local(),
    };
    if private || addr.is_loopback() || addr.is_multicast() || addr.is_unspecified() {
        return Err(IP_ERROR);
    }
    Ok(addr.to_string())
}
fn status(code: u16) -> &'static str {
    match code {
        400 => "请求参数错误，请检查城市和 API Host",
        401 | 403 => "认证或权限失败，请核对 API Host、Key 和服务权限",
        402 | 429 => "和风天气额度或频率受限，请稍后再试",
        404 | 204 => "未找到地点或数据，请检查城市名称和 API Host",
        _ => "和风天气服务暂时不可用，请稍后刷新",
    }
}
fn request(client: &Client, account: &Account, path: &str) -> Result<reqwest::RequestBuilder> {
    let h = host(&account.host)?;
    let mut secret = HeaderValue::from_str(&account.key).map_err(|_| "Key 格式有误")?;
    secret.set_sensitive(true);
    Ok(client
        .get(format!("https://{h}/{path}"))
        .header("X-QW-Api-Key", secret)
        .query(&[("lang", "zh")]))
}
async fn get(req: reqwest::RequestBuilder) -> Result<Value> {
    let res = req
        .send()
        .await
        .map_err(|_| "连接失败，请检查网络和 API Host")?;
    if !res.status().is_success() {
        return Err(status(res.status().as_u16()));
    }
    let v: Value = res.json().await.map_err(|_| FORMAT)?;
    if let Ok(code) = number(&v["code"])
        && code != 200.
    {
        return Err(status(code as u16));
    }
    Ok(v)
}
async fn weather_request(req: reqwest::RequestBuilder, manual: bool) -> Result<Value> {
    if !manual {
        crate::limits::reserve()?;
    }
    get(req).await
}
#[cfg(windows)]
async fn system_coordinates() -> Option<(f64, f64)> {
    tokio::task::spawn_blocking(|| {
        use windows::{
            Devices::Geolocation::{Geolocator, PositionAccuracy},
            Foundation::TimeSpan,
        };
        let locator = Geolocator::new().ok()?;
        locator.SetDesiredAccuracy(PositionAccuracy::High).ok()?;
        let seconds = |n: i64| TimeSpan {
            Duration: n * 10_000_000i64,
        };
        let position = locator
            .GetGeopositionAsyncWithAgeAndTimeout(seconds(60), seconds(6))
            .ok()?
            .get()
            .ok()?;
        let coord = position.Coordinate().ok()?;
        if coord.Accuracy().ok()? > 10_000. {
            return None;
        }
        let pos = coord.Point().ok()?.Position().ok()?;
        point(pos.Latitude, pos.Longitude).ok()
    })
    .await
    .ok()
    .flatten()
}
#[cfg(not(windows))]
async fn system_coordinates() -> Option<(f64, f64)> {
    None
}

async fn auto_position(client: &Client) -> Result<((f64, f64), String)> {
    if let Some(coords) = system_coordinates().await {
        return Ok((coords, "当前位置".into()));
    }
    let public = get(client
        .get("https://api64.ipify.org")
        .query(&[("format", "json")])
        .timeout(Duration::from_secs(5)))
    .await
    .ok()
    .and_then(|v| public_ip(&v).ok());
    let urls = public.map_or_else(
        || {
            vec![
                "https://ipwho.is/".to_owned(),
                "https://ipinfo.io/json".to_owned(),
            ]
        },
        |ip| {
            vec![
                format!("https://ipwho.is/{ip}"),
                format!("https://ipinfo.io/{ip}/json"),
            ]
        },
    );
    for url in urls {
        if let Ok(v) = get(client.get(url).timeout(Duration::from_secs(5))).await
            && let Ok(coords) = ip_coordinates(&v)
        {
            let name = v["city"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("IP 定位");
            return Ok((coords, name.into()));
        }
    }
    Err(IP_ERROR)
}

async fn locate(client: &Client, a: &Account, query: String, manual: bool) -> Result<Place> {
    // Windows can provide a more precise device position. Other platforms use
    // the public egress IP explicitly, so private LAN addresses never escape.
    let coordinates = if !a.auto {
        None
    } else {
        Some(auto_position(client).await?.0)
    };
    let location = coordinates
        .map(|(lat, lon)| format!("{lon:.2},{lat:.2}"))
        .unwrap_or_else(|| a.city.clone());
    let v = weather_request(
        request(client, a, "geo/v2/city/lookup")?
            .query(&[("location", location.as_str()), ("number", "1")]),
        manual,
    )
    .await?;
    let loc = &v["location"][0];
    let name = loc["name"].as_str().ok_or("城市未找到，请修改名称")?;
    let parent = loc["adm2"].as_str().unwrap_or("");
    let name = if a.auto && !parent.is_empty() && parent != name {
        format!("{parent} · {name}")
    } else {
        name.to_owned()
    };
    let (lat, lon) = match coordinates {
        // Only retain the precision used in requests, including in the encrypted cache.
        Some((lat, lon)) => ((lat * 100.).round() / 100., (lon * 100.).round() / 100.),
        None => point(number(&loc["lat"])?, number(&loc["lon"])?)?,
    };
    let mut credits = vec![];
    credit(&v, &mut credits);
    Ok(Place {
        name,
        lat,
        lon,
        query,
        located: Utc::now().timestamp(),
        tz: loc["tz"].as_str().and_then(|tz| tz.parse().ok()),
        credits,
    })
}
fn speed(v: &Value) -> Option<f32> {
    let value = number(&v["value"]).ok()? as f32;
    match v["unit"].as_str() {
        Some("km/h") => Some(value / 3.6),
        None | Some("m/s") => Some(value),
        _ => None,
    }
    .filter(|s| s.is_finite() && *s >= 0.)
}
fn wind_direction(value: &Value) -> String {
    number(value)
        .ok()
        .map(|d| {
            let i = ((d.rem_euclid(360.) + 22.5) / 45.) as usize % 8;
            [
                "北风",
                "东北风",
                "东风",
                "东南风",
                "南风",
                "西南风",
                "西风",
                "西北风",
            ][i]
                .into()
        })
        .unwrap_or_default()
}
fn details(now: &Value, daily: &Value, date: DateTime<FixedOffset>, place: &Place) -> Details {
    let int = |v: &Value| number(v).ok().map(|v| v.round() as i32);
    let astro = &daily["days"][0]["astro"];
    let hhmm = |v: &Value| {
        time(v)
            .ok()
            .map(|d| place.local(d).format("%H:%M").to_string())
    };
    let days = daily["days"]
        .as_array()
        .into_iter()
        .flatten()
        .take(7)
        .map(|v| {
            let c = &v["daytime"]["condition"];
            Day {
                date: time(&v["forecastStartTime"])
                    .or_else(|_| time(&v["astro"]["sunrise"]))
                    .or_else(|_| time(&v["astro"]["sunset"]))
                    .ok()
                    .map(|t| {
                        place.tz.map_or_else(
                            || t.with_timezone(date.offset()).date_naive(),
                            |zone| t.with_timezone(&zone).date_naive(),
                        )
                    }),
                low: int(&v["temperatureMin"]["value"]),
                high: int(&v["temperatureMax"]["value"]),
                code: int(&c["code"]).unwrap_or(999) as u16,
                text: c["text"].as_str().unwrap_or("—").into(),
            }
        })
        .collect();
    let visibility = number(&now["visibility"]["value"]).ok().map(|m| {
        if now["visibility"]["unit"] == "km" {
            m
        } else {
            m / 1000.
        }
    });
    let wind = &now["wind"];
    let direction = wind_direction(&wind["direction"]["degree"]);
    Details {
        gust: speed(&now["windGust"]),
        precipitation: number(&now["precipitation"]["intensity"]["value"])
            .ok()
            .map(|v| v as f32),
        cloud_cover: number(&now["cloudCover"]).ok().map(|v| v as f32),
        feels: int(&now["feelsLike"]["value"]),
        humidity: number(&now["humidity"])
            .ok()
            .map(|h| (h * 100.).round() as i32),
        visibility,
        pressure: int(&now["pressure"]["value"]),
        scale: int(&wind["scale"]),
        direction,
        uv: int(&now["uvIndex"]),
        dawn: hhmm(&astro["sunrise"]),
        dusk: hhmm(&astro["sunset"]),
        days,
        date: Some(date.date_naive()),
        aqi: None,
    }
}
fn aqi(v: &Value) -> Option<String> {
    let indexes = v["indexes"].as_array()?;
    let local = indexes
        .iter()
        .find(|i| i["code"].as_str().is_some_and(|s| s.starts_with("cn-")));
    let i = local.or_else(|| indexes.iter().find(|i| i["code"] == "us-epa"))?;
    let s = number(&i["aqi"]).ok()?.round() as i32;
    Some(if local.is_some() {
        s.to_string()
    } else {
        format!("{s} US")
    })
}
fn parse(place: Place, now: Value, hourly: Value, daily: Value) -> Result<Report> {
    let date = place.local(time(&now["validTime"])?);
    let day = &daily["days"][0];
    let sunrise = time(&day["astro"]["sunrise"])
        .map(|d| clock(&place.local(d)))
        .unwrap_or(6.);
    let sunset = time(&day["astro"]["sunset"])
        .map(|d| clock(&place.local(d)))
        .unwrap_or(18.);
    let hour = |v: &Value, t: DateTime<FixedOffset>, label: String| -> Result<Hour> {
        Ok(Hour {
            label,
            temp: number(&v["temperature"]["value"])?.round() as i32,
            text: v["condition"]["text"].as_str().ok_or(FORMAT)?.to_owned(),
            code: number(&v["condition"]["code"])? as u16,
            night: clock(&t) < sunrise || clock(&t) >= sunset,
        })
    };
    let mut hours = vec![hour(&now, date, date.format("%H:%M").to_string())?];
    let start = date.timestamp().div_euclid(3600);
    let mut slot = 2;
    for v in hourly["hours"].as_array().ok_or(FORMAT)? {
        let t = place.local(time(&v["forecastTime"])?);
        let delta = t.timestamp().div_euclid(3600) - start;
        if delta >= slot {
            hours.push(hour(v, t, t.format("%H:%M").to_string())?);
            slot = delta + 2;
        }
        if hours.len() == 12 {
            break;
        }
    }
    if hours.len() < 2 {
        return Err(FORMAT);
    }
    let mut credits = place.credits.clone();
    for v in [&now, &hourly, &daily] {
        credit(v, &mut credits)
    }
    Ok(Report {
        details: details(&now, &daily, date, &place),
        place,
        hours,
        credits,
        fetched: Utc::now().timestamp(),
        observed: date.format("%m-%d %H:%M").to_string(),
        offset: date.offset().local_minus_utc(),
        high: number(&day["temperatureMax"]["value"])?.round() as i32,
        low: number(&day["temperatureMin"]["value"])?.round() as i32,
        wind: speed(&now["wind"]["speed"]).unwrap_or_else(|| {
            let scale = number(&now["wind"]["scale"]).unwrap_or(0.).clamp(0., 17.) as f32;
            0.836 * scale.powf(1.5)
        }),
        angle: number(&now["wind"]["direction"]["degree"]).unwrap_or(0.) as f32,
        sunrise,
        sunset,
        hourly_cache: None,
        daily_cache: None,
        air_cache: None,
    })
}
pub async fn fetch(relocate: bool, manual: bool) -> Result<Report> {
    let _lock = store::refresh_lock()?;
    let a = Account::load()?.ok_or("请先配置和风天气")?;
    let cached = store::load::<Report>(store::CACHE)
        .ok()
        .flatten()
        .filter(|r| r.matches(&a));
    let stamp = Utc::now().timestamp();
    let ttl = crate::limits::interval(a.hourly);
    if !manual
        && !relocate
        && let Some(ref r) = cached
        && r.remaining(stamp, ttl) > 0
    {
        return Ok(r.clone());
    }
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "无法初始化 HTTPS")?;
    let query = a.query();
    let place = match cached.as_ref().map(|r| r.place.clone()) {
        Some(p)
            if !relocate
                && !a.auto
                && p.tz.is_some()
                && p.query == query
                && (0..86400).contains(&(Utc::now().timestamp() - p.located)) =>
        {
            p
        }
        _ if a.open_meteo => open_meteo::locate(&client, &a, query, manual).await?,
        _ => locate(&client, &a, query, manual).await?,
    };
    if a.open_meteo {
        let report = open_meteo::forecast(&client, place, manual).await?;
        store::save(store::CACHE, &report)?;
        return Ok(report);
    }
    let req = |kind: &str| -> Result<_> {
        Ok(request(
            &client,
            &a,
            &format!("weather/v1/{kind}/{:.2}/{:.2}", place.lat, place.lon),
        )?
        .query(&[("localTime", "true")]))
    };
    let now = weather_request(req("current")?, manual).await?;
    let offset = place
        .local(time(&now["validTime"])?)
        .offset()
        .local_minus_utc();
    let reuse = cached.filter(|r| {
        r.place.lon == place.lon
            && r.place.lat == place.lat
            && r.offset == offset
            && !relocate
            && !manual
    });
    let hourly = match reuse
        .as_ref()
        .and_then(|r| r.hourly_cache.as_ref())
        .filter(|part| {
            part.fresh(stamp, 3600, offset)
                && part.data["hours"].as_array().is_some_and(|a| a.len() >= 23)
        }) {
        Some(part) => part.clone(),
        None => Part {
            at: stamp,
            data: weather_request(req("hourly")?.query(&[("hours", "24")]), manual).await?,
        },
    };
    let daily = match reuse
        .as_ref()
        .and_then(|r| r.daily_cache.as_ref())
        .filter(|part| {
            part.fresh(stamp, 10800, offset)
                && part.data["days"].as_array().is_some_and(|a| a.len() >= 7)
        }) {
        Some(part) => part.clone(),
        None => Part {
            at: stamp,
            data: weather_request(req("daily")?.query(&[("days", "7")]), manual).await?,
        },
    };
    let air = match reuse
        .as_ref()
        .and_then(|r| r.air_cache.as_ref())
        .filter(|part| part.fresh(stamp, 3600, offset))
    {
        Some(part) => part.clone(),
        None => {
            let request = request(
                &client,
                &a,
                &format!("airquality/v1/current/{:.2}/{:.2}", place.lat, place.lon),
            )?;
            Part {
                at: stamp,
                data: weather_request(request.timeout(Duration::from_secs(4)), manual)
                    .await
                    .unwrap_or(Value::Null),
            }
        }
    };
    let mut report = parse(place, now, hourly.data.clone(), daily.data.clone())?;
    report.details.aqi = aqi(&air.data);
    credit(&air.data, &mut report.credits);
    report.air_cache = Some(air);
    report.hourly_cache = Some(hourly);
    report.daily_cache = Some(daily);
    store::save(store::CACHE, &report)?;
    Ok(report)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn previous_install_keeps_settings() {
        let account: Account = serde_json::from_value(
            json!({"host":"test.xy.qweatherapi.com","key":"fixture","auto":false,"city":"厦门"}),
        )
        .unwrap();
        assert!(!account.hourly);
        assert_eq!(account.query(), "city:厦门");
        let mut old = serde_json::to_value(Report::demo()).unwrap();
        old.as_object_mut().unwrap().remove("hourly_cache");
        old.as_object_mut().unwrap().remove("daily_cache");
        let mut report: Report = serde_json::from_value(old).unwrap();
        report.place.query = account.query();
        report.place.located = 3600;
        report.fetched = 4000;
        report.details.date = Some(Utc::now().date_naive());
        assert!(report.matches(&account));
        assert_eq!(report.remaining(4600, 1800), 1200);
        assert_eq!(report.remaining(4600, 3600), 3000);
        assert_eq!(report.remaining(4600, 60), 0);
        assert_eq!(report.remaining(3900, 1800), 0);
        report.fetched = 57500;
        assert_eq!(report.remaining(57600, 1800), 0);
    }
    #[test]
    fn ttl_and_local_midnight() {
        let p = Part {
            at: 10800,
            data: Value::Null,
        };
        assert!(p.fresh(14399, 3600, 28800));
        assert!(!p.fresh(14400, 3600, 28800));
        assert!(p.fresh(14400, 10800, 28800));
        let evening = Part {
            at: 57599,
            data: Value::Null,
        };
        assert!(!evening.fresh(57600, 10800, 28800));
        assert!(evening.fresh(57600, 10800, 0));
    }
    #[test]
    fn host_restriction() {
        assert_eq!(
            host("https://X.xy.qweatherapi.com/").unwrap(),
            "x.xy.qweatherapi.com"
        );
        for s in [
            "a.qweatherapi.com.example.net",
            "xqweatherapi.com",
            "other.com#x.qweatherapi.com",
            "bad@x.qweatherapi.com",
            "a.x/q.qweatherapi.com",
            "http://a.qweatherapi.com",
            "127.0.0.1",
        ] {
            assert!(host(s).is_err())
        }
    }
    #[test]
    fn header_only() {
        let a = Account {
            open_meteo: false,
            host: "a.xy.qweatherapi.com".into(),
            key: "test-placeholder".into(),
            auto: true,
            city: "".into(),
            hourly: false,
        };
        let r = request(&Client::new(), &a, "weather/v1/current/31.30/120.62")
            .unwrap()
            .build()
            .unwrap();
        assert!(r.headers()["x-qw-api-key"].is_sensitive());
        assert!(!format!("{r:?}").contains(&a.key));
    }
    #[test]
    fn location() {
        assert_eq!(
            ip_coordinates(&json!({"success":true,"latitude":31.3,"longitude":120.6})).unwrap(),
            (31.3, 120.6)
        );
        assert!(ip_coordinates(&json!({"success":false})).is_err());
        assert_eq!(
            ip_coordinates(&json!({"loc":"31.3,120.6"})).unwrap(),
            (31.3, 120.6)
        );
        assert!(ip_coordinates(&json!({"loc":"100.0,120.6"})).is_err());
    }
    #[test]
    fn utc_weather_uses_city_time_across_midnight() {
        let mut place = Report::demo().place;
        place.tz = Some(chrono_tz::Asia::Tokyo);
        let now = json!({"validTime":"2026-12-14T15:10Z","temperature":{"value":2},"condition":{"text":"晴","code":100}});
        let next = json!({"hours":[{"forecastTime":"2026-12-14T17:00Z","temperature":{"value":3},"condition":{"text":"晴","code":100}}]});
        let day = json!({"days":[{"forecastStartTime":"2026-12-14T15:00Z",
            "temperatureMax":{"value":6},"temperatureMin":{"value":1},
            "astro":{"sunrise":"2026-12-14T22:00Z","sunset":"2026-12-15T08:00Z"}}]});
        let mut report = parse(place, now, next, day.clone()).unwrap();
        assert_eq!(report.observed, "12-15 00:10");
        assert_eq!(report.hours[1].label, "02:00");
        assert_eq!(report.details.dawn.as_deref(), Some("07:00"));
        assert_eq!(report.details.dusk.as_deref(), Some("17:00"));
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        assert_eq!(report.details.days[0].date, Some(date));
        report.daily_cache = Some(Part { at: 1, data: day });
        assert_eq!(report.solar(date).rise, Some(7.));
    }

    #[test]
    fn daylight_saving_uses_offset_at_each_instant() {
        let mut place = Report::demo().place;
        place.tz = Some(chrono_tz::America::New_York);
        let local = |s| {
            place
                .local(time(&json!(s)).unwrap())
                .format("%H:%M")
                .to_string()
        };
        assert_eq!(local("2026-03-08T06:59Z"), "01:59");
        assert_eq!(local("2026-03-08T07:00Z"), "03:00");
    }

    #[test]
    fn qweather_format() {
        let now = json!({"validTime":"2026-12-14T23:14+08:00","condition":{"text":"雪","code":"401"},"temperature":{"value":-2.5},"metadata":{"attributions":["source"]}});
        let forecasts: Vec<_> = (0..24)
            .map(|h| {
                json!({
                    "forecastTime":format!("2026-12-15T{h:02}:00:00+08:00"),
                    "condition":{"text":"晴","code":"100"},"temperature":{"value":1}
                })
            })
            .collect();
        let next = json!({"hours":forecasts});
        let day = json!({"days":[{"temperatureMax":{"value":5},"temperatureMin":{"value":-4},"astro":{"sunrise":"2026-12-14T07:00+08:00"}}]});
        let r = parse(Report::demo().place, now, next, day).unwrap();
        assert_eq!(
            (
                r.offset,
                r.sunrise,
                r.hours[0].temp,
                r.hours[1].label.as_str()
            ),
            (28800, 7., -3, "01:00")
        );
        assert_eq!(r.hours.len(), 12);
        assert_eq!(r.hours[11].label, "21:00");
        assert_eq!(r.credits, ["source"]);
    }
    #[test]
    fn solar_uses_local_date_across_midnight() {
        let mut r = Report::demo();
        r.fetched = 1;
        r.daily_cache = Some(Part {
            at: 1,
            data: json!({"days":[
                {"forecastStartTime":"2026-12-14T00:00+08:00","astro":{"sunset":"2026-12-14T17:19+08:00"}},
                {"forecastStartTime":"2026-12-15T00:00+08:00","astro":{"sunrise":"2026-12-15T06:55+08:00","solarNoon":"2026-12-15T12:07+08:00","sunset":"2026-12-15T17:20+08:00","civilDusk":"2026-12-15T17:48+08:00"}}
            ]}),
        });
        let day = |d| chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        assert_eq!(Solar::label(r.solar(day(14)).set), "17:19");
        let next = r.solar(day(15));
        assert_eq!(Solar::label(next.set), "17:20");
        assert_eq!(Solar::label(next.noon), "12:07");
        assert_eq!(Solar::label(next.dusk), "17:48");
        assert_eq!(Solar::label(r.solar(day(16)).set), "—");
    }
    #[test]
    fn daily_cards_match_local_dates_after_midnight() {
        let now = DateTime::parse_from_rfc3339("2026-12-15T23:59:00+08:00").unwrap();
        let daily = json!({"days":[
            {"forecastStartTime":"2026-12-15T16:00:00Z","temperatureMin":{"value":3}},
            {"forecastStartTime":"2026-12-18T00:00:00+08:00","temperatureMin":{"value":5}}
        ]});
        let data = details(&Value::Null, &daily, now, &Report::demo().place);
        let today = now.date_naive().succ_opt().unwrap();
        assert_eq!(data.day_on(today, today).unwrap().low, Some(3));
        assert!(data.day_on(today.succ_opt().unwrap(), today).is_none());
        let mut old = Report::demo().details;
        old.date = Some(now.date_naive());
        assert_eq!(old.day_on(today, today).unwrap().low, old.days[1].low);
    }
    #[test]
    fn dashboard_units_and_missing_values() {
        let obs = json!({"humidity":0.78,"visibility":{"value":4500,"unit":"m"},"uvIndex":2,"wind":{"scale":3},
            "windGust":{"value":36,"unit":"km/h"},"precipitation":{"intensity":{"value":2.5}},"cloudCover":0.64});
        let daily = json!({"days":[{"temperatureMin":{"value":0}}]});
        let d = details(
            &obs,
            &daily,
            Utc::now().fixed_offset(),
            &Report::demo().place,
        );
        assert_eq!(
            (d.gust, d.precipitation, d.cloud_cover),
            (Some(10.), Some(2.5), Some(0.64))
        );
        assert_eq!(
            (d.humidity, d.visibility, d.uv, d.scale),
            (Some(78), Some(4.5), Some(2), Some(3))
        );
        assert_eq!((d.days[0].low, d.days[0].high), (Some(0), None));
        let mut air = json!({"indexes":[{"code":"us-epa","aqi":35},{"code":"cn-test","aqi":16}]});
        assert_eq!(aqi(&air).as_deref(), Some("16"));
        air["indexes"].as_array_mut().unwrap().pop();
        assert_eq!(aqi(&air).as_deref(), Some("35 US"));
        assert!(aqi(&Value::Null).is_none());
    }
}
