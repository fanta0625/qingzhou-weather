//! The local shuffle never needs a weather account or network access.
use crate::{
    background::Season,
    scene::{Sky, World},
};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poem {
    pub first: String,
    pub second: String,
    pub author: String,
    pub title: String,
}
type Entry = (&'static str, &'static str, &'static str, &'static str);
impl From<Entry> for Poem {
    fn from((first, second, author, title): Entry) -> Self {
        Self {
            first: first.into(),
            second: second.into(),
            author: author.into(),
            title: title.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Snow,
    Rain,
    Mist,
    Night,
    Dawn,
    Dusk,
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Mood {
    pub fn of(w: &World) -> Self {
        match w.sky {
            Sky::Snow => Self::Snow,
            Sky::Storm | Sky::Rain => Self::Rain,
            Sky::Fog => Self::Mist,
            _ if w.light.stars > 0.3 => Self::Night,
            _ if w.light.x < 0.372 => Self::Dawn,
            _ if w.light.x > 0.62 => Self::Dusk,
            _ => match w.scene.season {
                Season::Spring => Self::Spring,
                Season::Summer => Self::Summer,
                Season::Autumn => Self::Autumn,
                Season::Winter => Self::Winter,
            },
        }
    }
    fn catalog(self) -> (&'static str, &'static str, &'static [Entry]) {
        match self {
            Self::Snow => (
                "寒雪",
                "tianqi/xiexue",
                &[
                    ("孤舟蓑笠翁", "独钓寒江雪", "柳宗元", "江雪"),
                    ("晚来天欲雪", "能饮一杯无", "白居易", "问刘十九"),
                    (
                        "忽如一夜春风来",
                        "千树万树梨花开",
                        "岑参",
                        "白雪歌送武判官归京",
                    ),
                    ("柴门闻犬吠", "风雪夜归人", "刘长卿", "逢雪宿芙蓉山主人"),
                    ("窗含西岭千秋雪", "门泊东吴万里船", "杜甫", "绝句"),
                ],
            ),
            Self::Rain => (
                "听雨",
                "tianqi/xieyu",
                &[
                    ("好雨知时节", "当春乃发生", "杜甫", "春夜喜雨"),
                    ("君问归期未有期", "巴山夜雨涨秋池", "李商隐", "夜雨寄北"),
                    ("春潮带雨晚来急", "野渡无人舟自横", "韦应物", "滁州西涧"),
                    ("夜来风雨声", "花落知多少", "孟浩然", "春晓"),
                    (
                        "黑云翻墨未遮山",
                        "白雨跳珠乱入船",
                        "苏轼",
                        "六月二十七日望湖楼醉书",
                    ),
                ],
            ),
            Self::Mist => (
                "烟岚",
                "tianqi/xieyun",
                &[
                    ("雾失楼台", "月迷津渡", "秦观", "踏莎行·郴州旅舍"),
                    ("烟笼寒水月笼沙", "夜泊秦淮近酒家", "杜牧", "泊秦淮"),
                    ("白云回望合", "青霭入看无", "王维", "终南山"),
                    ("水光潋滟晴方好", "山色空蒙雨亦奇", "苏轼", "饮湖上初晴后雨"),
                    ("日暮乡关何处是", "烟波江上使人愁", "崔颢", "黄鹤楼"),
                ],
            ),
            Self::Night => (
                "星夜",
                "tianqi/yueliang",
                &[
                    ("星垂平野阔", "月涌大江流", "杜甫", "旅夜书怀"),
                    ("海上生明月", "天涯共此时", "张九龄", "望月怀远"),
                    ("微微风簇浪", "散作满河星", "查慎行", "舟夜书所见"),
                    ("明月松间照", "清泉石上流", "王维", "山居秋暝"),
                    (
                        "醉后不知天在水",
                        "满船清梦压星河",
                        "唐温如",
                        "题龙阳县青草湖",
                    ),
                ],
            ),
            Self::Dawn => (
                "朝晖",
                "tianqi/taiyang",
                &[
                    ("日出江花红胜火", "春来江水绿如蓝", "白居易", "忆江南"),
                    ("海日生残夜", "江春入旧年", "王湾", "次北固山下"),
                    ("日出东南隅", "照我秦氏楼", "佚名", "陌上桑"),
                    ("清晨入古寺", "初日照高林", "常建", "题破山寺后禅院"),
                    ("朝辞白帝彩云间", "千里江陵一日还", "李白", "早发白帝城"),
                ],
            ),
            Self::Dusk => (
                "落霞",
                "tianqi/taiyang",
                &[
                    ("白日依山尽", "黄河入海流", "王之涣", "登鹳雀楼"),
                    ("大漠孤烟直", "长河落日圆", "王维", "使至塞上"),
                    ("一道残阳铺水中", "半江瑟瑟半江红", "白居易", "暮江吟"),
                    ("落霞与孤鹜齐飞", "秋水共长天一色", "王勃", "滕王阁序"),
                    ("荷笠带斜阳", "青山独归远", "刘长卿", "送灵澈上人"),
                ],
            ),
            Self::Spring => (
                "春汀",
                "siji/chuntian",
                &[
                    ("竹外桃花三两枝", "春江水暖鸭先知", "苏轼", "惠崇春江晚景"),
                    ("迟日江山丽", "春风花草香", "杜甫", "绝句二首"),
                    ("等闲识得东风面", "万紫千红总是春", "朱熹", "春日"),
                    ("草长莺飞二月天", "拂堤杨柳醉春烟", "高鼎", "村居"),
                    ("桃花流水窅然去", "别有天地非人间", "李白", "山中问答"),
                ],
            ),
            Self::Summer => (
                "清暑",
                "siji/xiatian",
                &[
                    (
                        "接天莲叶无穷碧",
                        "映日荷花别样红",
                        "杨万里",
                        "晓出净慈寺送林子方",
                    ),
                    ("绿树阴浓夏日长", "楼台倒影入池塘", "高骈", "山亭夏日"),
                    ("小荷才露尖尖角", "早有蜻蜓立上头", "杨万里", "小池"),
                    ("荷风送香气", "竹露滴清响", "孟浩然", "夏日南亭怀辛大"),
                    ("梅子金黄杏子肥", "麦花雪白菜花稀", "范成大", "四时田园杂兴"),
                ],
            ),
            Self::Autumn => (
                "秋山",
                "siji/qiutian",
                &[
                    ("空山新雨后", "天气晚来秋", "王维", "山居秋暝"),
                    ("停车坐爱枫林晚", "霜叶红于二月花", "杜牧", "山行"),
                    ("晴空一鹤排云上", "便引诗情到碧霄", "刘禹锡", "秋词"),
                    ("秋风吹不尽", "总是玉关情", "李白", "子夜吴歌·秋歌"),
                    ("落木千山天远大", "澄江一道月分明", "黄庭坚", "登快阁"),
                ],
            ),
            Self::Winter => (
                "冬晴",
                "siji/dongtian",
                &[
                    ("墙角数枝梅", "凌寒独自开", "王安石", "梅花"),
                    ("疏影横斜水清浅", "暗香浮动月黄昏", "林逋", "山园小梅"),
                    ("梅须逊雪三分白", "雪却输梅一段香", "卢梅坡", "雪梅"),
                    ("终南阴岭秀", "积雪浮云端", "祖咏", "终南望余雪"),
                    ("日暮苍山远", "天寒白屋贫", "刘长卿", "逢雪宿芙蓉山主人"),
                ],
            ),
        }
    }
}

pub struct Poems {
    mood: Mood,
    pub current: Poem,
    pub note: &'static str,
    deck: Vec<usize>,
    rng: fastrand::Rng,
    changed: Instant,
    pending: Option<Instant>,
    last_request: Option<Instant>,
}

impl Poems {
    pub fn new(test_mode: bool) -> Self {
        let mood = Mood::Snow;
        let mut poems = Self {
            mood,
            current: mood.catalog().2[0].into(),
            note: "本地",
            deck: Vec::new(),
            rng: if test_mode {
                fastrand::Rng::with_seed(42)
            } else {
                fastrand::Rng::new()
            },
            changed: Instant::now(),
            pending: None,
            last_request: None,
        };
        poems.current.first.clear();
        poems.shuffle();
        poems
    }
    pub fn stamp(&self) -> &'static str {
        self.mood.catalog().0
    }
    pub fn shuffle(&mut self) {
        let pool = self.mood.catalog().2;
        if self.deck.is_empty() {
            self.deck.extend(0..pool.len());
            self.rng.shuffle(&mut self.deck);
        }
        let last = self.deck.len() - 1;
        if last > 0 && pool[self.deck[last]].0 == self.current.first {
            self.deck.swap(0, last);
        }
        self.current = pool[self.deck.pop().unwrap()].into();
        self.pending = None;
        self.changed = Instant::now();
        self.note = "本地";
    }
    pub fn sync(&mut self, w: &World) -> bool {
        let mood = Mood::of(w);
        if mood != self.mood {
            self.mood = mood;
            self.deck.clear();
        } else if self.changed.elapsed() < Duration::from_secs(1800) {
            return false;
        }
        self.shuffle();
        true
    }
    pub fn request(&mut self) -> Option<(Mood, Instant)> {
        if self.pending.is_some() {
            return None;
        }
        if self
            .last_request
            .is_some_and(|s| s.elapsed() < Duration::from_secs(15))
        {
            self.note = "请稍后再试";
            return None;
        }
        let id = Instant::now();
        self.last_request = Some(id);
        self.pending = Some(id);
        self.note = "取诗中";
        Some((self.mood, id))
    }
    pub fn receive(&mut self, id: Instant, poem: Option<Poem>) {
        if self.pending != Some(id) {
            return;
        }
        self.pending = None;
        if let Some(p) = poem
            && p.first != self.current.first
        {
            self.current = p;
            self.note = "古诗词·一言";
            self.changed = Instant::now();
            self.deck.clear();
        } else {
            self.shuffle();
            self.note = "改用本地";
        }
    }
}

#[derive(serde::Deserialize)]
struct Response {
    content: String,
    origin: String,
    author: String,
}

fn parse(bytes: &[u8]) -> Option<Poem> {
    let r: Response = serde_json::from_slice(bytes).ok()?;
    let mut lines = r
        .content
        .split(['，', '。', '！', '？', '；', '、', ',', '!', '?', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let first = lines.next()?;
    let second = lines.next()?;
    let han = |c: char| matches!(c,'㐀'..='鿿'|'𠀀'..='𯨟');
    if lines.next().is_some()
        || ![first, second]
            .iter()
            .all(|s| (4..=7).contains(&s.chars().count()) && s.chars().all(han))
        || !(1..=4).contains(&r.author.chars().count())
        || !r.author.chars().all(han)
        || !(1..=18).contains(&r.origin.chars().count())
        || !r
            .origin
            .chars()
            .all(|c| han(c) || "· 其（）《》".contains(c))
    {
        return None;
    }
    Some(Poem {
        first: first.into(),
        second: second.into(),
        author: r.author,
        title: r.origin,
    })
}

pub async fn online(mood: Mood) -> Option<Poem> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(9))
        .build()
        .ok()?;
    let mut response = client
        .get(format!(
            "https://v1.jinrishici.com/{}.json",
            mood.catalog().1
        ))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut buf = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if buf.len() + chunk.len() > 8192 {
            return None;
        }
        buf.extend_from_slice(&chunk);
    }
    parse(&buf)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_collections_fit_and_shuffle_without_replacement() {
        use Mood::*;
        let mut state = Poems::new(true);
        for mood in [
            Snow, Rain, Mist, Night, Dawn, Dusk, Spring, Summer, Autumn, Winter,
        ] {
            state.mood = mood;
            state.deck.clear();
            for _ in 0..3 {
                let mut set = std::collections::HashSet::new();
                for _ in 0..mood.catalog().2.len() {
                    let previous = state.current.first.clone();
                    state.shuffle();
                    assert_ne!(state.current.first, previous);
                    assert!(set.insert(state.current.first.clone()));
                    assert!(state.current.first.chars().count() <= 7);
                    assert!(state.current.second.chars().count() <= 7);
                    assert!(state.current.author.chars().count() <= 4);
                }
            }
        }
    }
    #[test]
    fn context_timer_and_stale_response() {
        let mut state = Poems::new(true);
        let mut world = World::default();
        world.sky = Sky::Snow;
        assert!(!state.sync(&world));
        state.changed -= Duration::from_secs(1801);
        assert!(state.sync(&world));
        let (_, request) = state.request().unwrap();
        assert!(state.request().is_none());
        world.sky = Sky::Storm;
        assert!(state.sync(&world));
        assert_eq!(state.mood, Mood::Rain);
        let current = state.current.clone();
        state.receive(request, Some(Mood::Snow.catalog().2[0].into()));
        assert_eq!(state.current, current);
        assert!(state.request().is_none());
    }
    #[test]
    fn parse_and_fallback() {
        let json = |content: &str| {
            serde_json::to_vec(
                &serde_json::json!({"content":content,"author":"杜甫","origin":"旅夜书怀"}),
            )
            .unwrap()
        };
        let v = parse(&json("星垂平野阔，月涌大江流。")).unwrap();
        assert_eq!(v.title, "旅夜书怀");
        assert!(parse(&json("只有一句")).is_none());
        assert!(parse(&json("这句话的长度超过限制，月涌大江流。")).is_none());
        let mut state = Poems::new(true);
        let (_, id) = state.request().unwrap();
        let first = state.current.clone();
        state.receive(id, None);
        assert_ne!(state.current, first);
        assert_eq!(state.note, "改用本地");
    }
    #[test]
    #[ignore = "requests one public poem from the network"]
    fn live_poem() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let p = rt.block_on(online(Mood::Snow)).expect("no suitable verse");
        assert!(!p.title.is_empty());
    }
}
