use chrono::{Datelike, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Theme {
    #[default]
    Ink,
    Village,
    Canal,
    // Used by the scene shader to select the dry-brush landscape.
    Sumi = 3,
}
impl Theme {
    pub const AVAILABLE: &'static [Self] = &[Self::Canal, Self::Sumi];
    pub fn name(self) -> &'static str {
        match self {
            Self::Ink => "江南水乡",
            Self::Village => "江南水乡",
            Self::Canal => "江南水乡",
            Self::Sumi => "渲墨山水",
        }
    }
    pub fn mountain_site(self) -> bool {
        self != Self::Canal
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Season {
    Spring = 1,
    Summer,
    Autumn,
    Winter,
}
impl Season {
    pub const ALL: [Self; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];
    pub fn for_month(month: u32) -> Self {
        match month {
            3..=5 => Self::Spring,
            6..=8 => Self::Summer,
            9..=11 => Self::Autumn,
            _ => Self::Winter,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Spring => "春",
            Self::Summer => "夏",
            Self::Autumn => "秋",
            Self::Winter => "冬",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Choice {
    pub theme: Theme,
    pub season: Option<Season>,
    pub site: Site,
    #[serde(default)]
    pub dark: bool,
    #[serde(default)]
    pub sumi_manual: bool,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Site {
    Fuchun,
    Huang,
    Li,
    #[default]
    Lu,
    Gu,
}
impl Site {
    pub const ALL: [Self; 1] = [Self::Gu];
    pub fn name(self) -> &'static str {
        match self {
            Self::Fuchun => "富春江",
            Self::Huang => "黄山",
            Self::Li => "漓江",
            Self::Lu => "庐山",
            Self::Gu => "孤山",
        }
    }
}
impl Choice {
    pub fn resolve(self, offset: i32) -> Scene {
        let theme = if Theme::AVAILABLE.contains(&self.theme) {
            self.theme
        } else {
            Theme::Canal
        };
        let season = self.season.unwrap_or_else(|| {
            let date = Utc::now() + TimeDelta::seconds(offset as i64);
            Season::for_month(date.month())
        });
        Scene {
            theme,
            season,
            site: self.site,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scene {
    pub theme: Theme,
    pub season: Season,
    pub site: Site,
}
impl Scene {
    pub fn water(self, x: f32, y: f32) -> bool {
        crate::landscape::water(self.theme, x, y)
    }
    pub fn lanterns(self) -> &'static [(f32, f32)] {
        if self.theme == Theme::Canal {
            &[(0.775, 0.627), (0.89, 0.592), (0.947, 0.592)]
        } else {
            &[]
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_preferences_open_in_light_mode() {
        let old: Choice =
            serde_json::from_str(r#"{"theme":"Village","season":"Summer","site":"Huang"}"#)
                .unwrap();
        assert!(!old.dark);
        assert_eq!(old.resolve(0), Choice { dark: true, ..old }.resolve(0));
    }
    #[test]
    fn seasons_and_override() {
        use Season::*;
        assert_eq!(
            (1..=12).map(Season::for_month).collect::<Vec<_>>(),
            [
                Winter, Winter, Spring, Spring, Spring, Summer, Summer, Summer, Autumn, Autumn,
                Autumn, Winter
            ]
        );
        for &theme in Theme::AVAILABLE {
            for season in Season::ALL {
                let choice = Choice {
                    theme,
                    season: Some(season),
                    site: Site::Lu,
                    dark: true,
                    sumi_manual: false,
                };
                assert_eq!(choice.resolve(-36000).season, season);
                assert_eq!(
                    serde_json::from_slice::<Choice>(&serde_json::to_vec(&choice).unwrap())
                        .unwrap(),
                    choice
                );
            }
        }
    }
}
