//! Local, opt-in check of the normal startup refresh. Never print the response.
#![allow(dead_code)]
#[path = "../src/limits.rs"]
mod limits;
#[path = "../src/store.rs"]
mod store;
#[path = "../src/weather.rs"]
mod weather;
fn main() -> Result<(), &'static str> {
    let r = if std::env::args().any(|v| v == "--cache-only") {
        store::load::<weather::Report>(store::CACHE)?.ok_or("no cached report")?
    } else {
        let rt = tokio::runtime::Runtime::new().map_err(|_| "runtime unavailable")?;
        let manual = std::env::args().any(|v| v == "--manual");
        rt.block_on(weather::fetch(false, manual))?
    };
    let today = r.local_now().date_naive();
    let s = r.solar(today);
    println!(
        "current day: civil_dawn={} sunrise={} solar_noon={} sunset={} civil_dusk={}",
        s.dawn.is_some(),
        s.rise.is_some(),
        s.noon.is_some(),
        s.set.is_some(),
        s.dusk.is_some()
    );
    let d = r.details;
    println!(
        "hour slots={} days={} feels={} humidity={} visibility={} pressure={} wind={} uv={} aqi={} sunrise={} sunset={}",
        r.hours.len(),
        d.days.len(),
        d.feels.is_some(),
        d.humidity.is_some(),
        d.visibility.is_some(),
        d.pressure.is_some(),
        d.scale.is_some(),
        d.uv.is_some(),
        d.aqi.is_some(),
        d.dawn.is_some(),
        d.dusk.is_some()
    );
    Ok(())
}
