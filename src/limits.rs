//! Sliding request windows for the current user. Called under refresh_lock.
use crate::store::{self, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};

pub const PER_HOUR: usize = 12;
pub const PER_DAY: usize = 150;
pub fn interval(hourly: bool) -> i64 {
    if hourly { 3600 } else { 1800 }
}

#[derive(Default, Serialize, Deserialize)]
struct Ledger(Vec<i64>);
impl Ledger {
    fn reserve(&mut self, now: i64) -> Result<()> {
        self.0.retain(|&t| now - t < 86400);
        if self.0.len() >= PER_DAY {
            return Err("已达本机 24 小时调用上限，暂缓更新");
        }
        if self.0.iter().filter(|&&t| now - t < 3600).count() >= PER_HOUR {
            return Err("已达本机 1 小时调用上限，暂缓更新");
        }
        self.0.push(now);
        Ok(())
    }
}
pub fn reserve() -> Result<()> {
    let mut ledger = store::load::<Ledger>(store::USAGE)?.unwrap_or_default();
    ledger.reserve(Utc::now().timestamp())?;
    store::save(store::USAGE, &ledger)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolling_windows_survive_restart() {
        let mut seen = Ledger::default();
        for _ in 0..PER_HOUR {
            seen.reserve(2000).unwrap()
        }
        let mut reopened: Ledger =
            serde_json::from_str(&serde_json::to_string(&seen).unwrap()).unwrap();
        assert!(reopened.reserve(5599).is_err());
        reopened.reserve(5600).unwrap();
        let mut daily = Ledger::default();
        for i in 0..PER_DAY {
            daily.reserve(500 * i as i64).unwrap()
        }
        assert!(daily.reserve(86399).is_err());
        daily.reserve(86400).unwrap();
    }
    #[test]
    fn lock_excludes_parallel_refresh() {
        let first = store::refresh_lock().unwrap();
        assert!(store::refresh_lock().is_err());
        drop(first);
        assert!(store::refresh_lock().is_ok());
    }
}
