use crate::palette::{Palette, mix};
use crate::{
    app::{App, Msg},
    background::{Choice, Season, Site, Theme as Art},
    calendar::{branch, hour_of},
    scene::Sky,
};
use iced::{
    Color, Font, Point, Rectangle, Renderer, Size, Theme,
    advanced::text::Alignment,
    alignment, mouse,
    widget::canvas::{self, Frame, Path, Stroke},
};
const IVORY: Color = Color::from_rgb(0.92, 0.90, 0.84);
const MUTED: Color = Color::from_rgb(0.69, 0.70, 0.68);
const RED: Color = Color::from_rgb(0.87, 0.28, 0.20);
const SEAL: Color = Color::from_rgb(0.71, 0.18, 0.12);
const KAI: Font = Font::with_name(if cfg!(target_os = "linux") {
    "AR PL UKai CN"
} else {
    "KaiTi"
});
const SONG: Font = Font::with_name(if cfg!(target_os = "linux") {
    "Noto Serif CJK SC"
} else {
    "SimSun"
});
const NUM: Font = Font::with_name(if cfg!(target_os = "linux") {
    "Liberation Serif"
} else {
    "Georgia"
});
pub struct Board<'a>(pub &'a App);
struct Brush<'a> {
    f: &'a mut Frame,
    p: Palette,
    x: f32,
    y: f32,
    k: f32,
}
impl Brush<'_> {
    fn pt(&self, x: f32, y: f32) -> Point {
        Point::new(x * self.x, y * self.y)
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.f
            .fill_rectangle(self.pt(x, y), Size::new(w * self.x, h * self.y), c)
    }
    fn edge(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let path = Path::rectangle(self.pt(x, y), Size::new(w * self.x, h * self.y));
        self.f
            .stroke(&path, Stroke::default().with_color(c).with_width(0.8))
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: Color) {
        self.f.fill(&Path::circle(self.pt(x, y), r * self.k), c)
    }
    fn line(&mut self, x: f32, y: f32, u: f32, v: f32, c: Color, w: f32) {
        self.f.stroke(
            &Path::line(self.pt(x, y), self.pt(u, v)),
            Stroke::default()
                .with_color(c)
                .with_width((w * self.k).max(0.65)),
        )
    }
    fn label(
        &mut self,
        at: (f32, f32),
        size: f32,
        color: Color,
        s: impl ToString,
        font: Font,
        align_x: Alignment,
    ) {
        self.f.fill_text(canvas::Text {
            content: s.to_string(),
            position: self.pt(at.0, at.1),
            font,
            size: (size * self.k).into(),
            color,
            align_x,
            align_y: alignment::Vertical::Center,
            shaping: iced::advanced::text::Shaping::Advanced,
            ..Default::default()
        })
    }
    fn ink(&mut self, x: f32, y: f32, size: f32, color: Color, s: impl ToString) {
        self.label((x, y), size, color, s, KAI, Alignment::Left)
    }
    fn center(&mut self, x: f32, y: f32, size: f32, color: Color, s: impl ToString) {
        self.label((x, y), size, color, s, KAI, Alignment::Center)
    }
    fn num(&mut self, x: f32, y: f32, size: f32, color: Color, s: impl ToString) {
        self.label((x, y), size, color, s, NUM, Alignment::Center)
    }
    fn small(&mut self, x: f32, y: f32, size: f32, color: Color, s: impl ToString) {
        self.label((x, y), size, color, s, SONG, Alignment::Left)
    }
    fn vertical(&mut self, x: f32, y: f32, size: f32, color: Color, s: &str) {
        for (i, c) in s.chars().enumerate() {
            self.center(x, y + i as f32 * size * 1.21, size, color, c)
        }
    }
    fn icon(&mut self, x: f32, y: f32, code: u16, c: Color) {
        let kind = Sky::of(code);
        if matches!(kind, Sky::Snow | Sky::Clear) {
            let sun = kind == Sky::Clear;
            for j in 0..if sun { 8 } else { 6 } {
                let (a, b) =
                    (j as f32 * std::f32::consts::PI / if sun { 4. } else { 3. }).sin_cos();
                let r = if sun { 8. } else { 0. };
                self.line(x + a * r, y + b * r, x + 12. * a, y + 12. * b, c, 1.8)
            }
            if sun {
                self.f.stroke(
                    &Path::circle(self.pt(x, y), 5.5 * self.k),
                    Stroke::default().with_width(1.5 * self.k).with_color(c),
                )
            }
        } else if kind == Sky::Fog {
            for (i, w) in [9., 13., 8.].into_iter().enumerate() {
                let q = y - 6. + i as f32 * 6.;
                self.line(x - w, q, x + w, q, c, 1.7)
            }
        } else {
            let cloud = Path::new(|p| {
                p.move_to(self.pt(x - 7., y + 5.));
                p.bezier_curve_to(
                    self.pt(x - 15., y + 5.),
                    self.pt(x - 14., y - 4.),
                    self.pt(x - 7., y - 4.),
                );
                p.bezier_curve_to(
                    self.pt(x - 5., y - 13.),
                    self.pt(x + 6., y - 11.),
                    self.pt(x + 7., y - 4.),
                );
                p.bezier_curve_to(
                    self.pt(x + 14., y - 4.),
                    self.pt(x + 14., y + 5.),
                    self.pt(x + 7., y + 5.),
                );
                p.close()
            });
            self.f.stroke(
                &cloud,
                Stroke::default().with_width(1.7 * self.k).with_color(c),
            );
            if matches!(kind, Sky::Rain | Sky::Storm) {
                for dx in [-5., 1., 7.] {
                    self.line(x + dx, y + 8., x + dx - 2., y + 12., c, 1.6)
                }
            }
        }
    }
}
fn advice(sky: Sky, season: Season) -> (&'static str, &'static str) {
    match (sky, season) {
        (Sky::Snow, _) => ("围炉读画", "独行冰阶"),
        (Sky::Rain | Sky::Storm, _) => ("倚窗听雨", "忘带雨具"),
        (Sky::Fog, _) => ("静听远钟", "逐雾登高"),
        (_, Season::Spring) => ("寻芳踏青", "折枝惊鸟"),
        (_, Season::Summer) => ("竹下煮茶", "久立烈日"),
        (_, Season::Autumn) => ("登高望远", "薄衣夜游"),
        (_, Season::Winter) => ("窗前温茶", "深夜受寒"),
    }
}
fn value(v: Option<i32>, unit: &str) -> String {
    v.map_or_else(|| "—".into(), |n| format!("{n}{unit}"))
}
fn paper(g: &mut Brush, strength: f32) {
    g.rect(0., 0., 1648., 88., g.p.paper);
    let wash = canvas::gradient::Linear::new(g.pt(720., 88.), g.pt(1420., 1048.))
        .add_stop(0., g.p.wash)
        .add_stop(0.53, g.p.paper)
        .add_stop(1., mix(g.p.paper, g.p.wash, 0.58));
    g.f.fill_rectangle(g.pt(687., 88.), Size::new(961. * g.x, 960. * g.y), wash);
    if strength > 0. {
        let tint = |color: Color, opacity: f32| Color {
            a: opacity * strength,
            ..color
        };
        let band = canvas::gradient::Linear::new(g.pt(1140., 90.), g.pt(1350., 600.))
            .add_stop(0., tint(Color::from_rgb8(55, 82, 161), 0.06))
            .add_stop(0.39, tint(Color::from_rgb8(72, 100, 181), 0.27))
            .add_stop(0.62, tint(Color::from_rgb8(108, 86, 160), 0.15))
            .add_stop(1., tint(Color::from_rgb8(65, 94, 159), 0.));
        g.f.fill_rectangle(g.pt(687., 88.), Size::new(961. * g.x, 960. * g.y), band);
    }
}

// Render behind cached labels, never over the forecast. Keep stars sparse
// around the figures and leave the seven-day cards free of animation.
fn night_sky(g: &mut Brush, strength: f32, time: f32, columns: usize) {
    let mut seed = 8317_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    let starlight = |alpha: f32| Color {
        a: alpha * strength,
        ..Color::from_rgb8(194, 222, 255)
    };
    for _ in 0..248 {
        let x = 696. + random() * 932.;
        let y = 96. + random() * 430.;
        let seed = random();
        let pulse = 0.68 + 0.31 * (time * (0.65 + seed) + x).sin();
        let opacity = if (162.0..=311.0).contains(&y) {
            0.68
        } else {
            0.27
        };
        let alpha = opacity * (0.48 + 0.52 * seed) * pulse;
        let r = 0.53 + 0.91 * seed.powi(4);
        let col = ((x - 718.) * columns as f32 / 895.).fract();
        if y < 166. && y > 116.
            || y > 463. && y < 511.
            || ((198.0..410.).contains(&y) && (col - 0.5).abs() < 0.28)
        {
            continue;
        }
        g.dot(x, y, r, starlight(alpha));
        if seed > 0.945 {
            g.line(x - 3., y, x + 3., y, starlight(alpha * 0.62), 0.74);
            g.line(x, y - 3.8, x, y + 3.8, starlight(alpha * 0.62), 0.74);
        }
    }
    // Linked stars of the Dipper in the unlabelled strip below the title.
    let dipper = [
        (1034., 173.),
        (1070., 164.),
        (1105., 169.),
        (1140., 178.),
        (1143., 196.),
        (1184., 199.),
        (1199., 174.),
    ];
    for (i, &(x, y)) in dipper.iter().enumerate() {
        let pulse = 0.73 + 0.21 * (time * 1.2 + i as f32 * 2.4).sin();
        if i > 0 {
            let (u, v) = dipper[i - 1];
            g.line(u, v, x, y, starlight(0.29), 0.8);
        }
        g.dot(x, y, 5.2, starlight(0.08 * pulse));
        g.dot(x, y, 2.7, starlight(0.18 * pulse));
        g.dot(x, y, 1.38, starlight(pulse));
    }
    g.line(1199., 174., 1140., 178., starlight(0.29), 0.8);
}

fn fibres(g: &mut Brush) {
    let mut rng = fastrand::Rng::with_seed(127);
    let grain = Color {
        a: 0.066,
        ..g.p.ink
    };
    let strokes = Path::new(|p| {
        for _ in 0..3200 {
            let (x, y) = (rng.f32() * 1648., rng.f32() * 1048.);
            let length = 0.58 + 13. * rng.f32().powi(14);
            let (dx, dy) = (rng.f32() * std::f32::consts::TAU).sin_cos();
            p.move_to(g.pt(x, y));
            p.quadratic_curve_to(
                g.pt(
                    x + length * (dx * 0.5 + 0.1),
                    y + length * (dy * 0.5 - 0.11),
                ),
                g.pt(x + length * dx, y + length * dy),
            );
        }
    });
    g.f.stroke(
        &strokes,
        Stroke::default().with_color(grain).with_width(0.78 * g.k),
    );
}
fn header(g: &mut Brush, a: &App) {
    g.edge(7., 7., 1634., 1034., g.p.rule);
    for (x, y, u, v) in [
        (7., 88., 1641., 88.),
        (687., 88., 687., 1041.),
        (687., 447., 1641., 447.),
        (687., 787., 1641., 787.),
        (1084., 787., 1084., 1041.),
    ] {
        g.line(x, y, u, v, g.p.rule, 1.)
    }
    if a.choice.theme == Art::Sumi {
        let (x, y) = (68., 43.);
        if a.world.light.phase < 1. {
            g.dot(x, y - 4., 13., SEAL);
        } else {
            g.dot(x, y, 18., RED);
            g.dot(x, y, 15., g.p.paper);
        }
        let ridge = Path::new(|path| {
            path.move_to(g.pt(x - 31., y + 21.));
            for (dx, dy) in [
                (-16., 10.),
                (-12., 11.),
                (-1., -1.),
                (12., 13.),
                (18., 12.),
                (31., 22.),
                (18., 17.),
                (10., 19.),
                (0., 9.),
                (-7., 16.),
                (-3., 8.),
                (-16., 16.),
            ] {
                path.line_to(g.pt(x + dx, y + dy));
            }
            path.close()
        });
        g.f.fill(&ridge, g.p.ink);
        g.ink(
            112.,
            46.,
            29.,
            g.p.ink,
            if g.p.light {
                "素宣淡墨"
            } else {
                "青黛浓墨"
            },
        );
    } else {
        g.rect(43., 32., 58., 31., SEAL);
        g.edge(43., 32., 58., 31., RED);
        g.center(72., 47., 21., IVORY, "观天");
        g.ink(115., 46., 26., g.p.ink, "水墨晴雨图");
    }
    g.dot(266., 48., 1.9, g.p.secondary);
    for (i, site) in Site::ALL.iter().enumerate() {
        let x = 330. + 96. * i as f32;
        let active = *site == a.choice.site && a.choice.theme.mountain_site();
        if active {
            g.rect(x - 46., 26., 92., 44., g.p.selected);
            g.edge(x - 46., 26., 92., 44., g.p.rule);
            g.dot(x - 35., 48., 4., g.p.focus)
        }
        g.center(
            x + if active { 5. } else { 0. },
            47.,
            22.,
            if active { g.p.ink } else { g.p.secondary },
            site.name(),
        );
    }
    for (i, title) in ["画境", "沉浸", "刷新", "设置"].iter().enumerate() {
        g.center(
            804. + 75. * i as f32,
            48.,
            19.,
            if i == 0 { g.p.ink } else { g.p.secondary },
            if i == 2 && a.loading {
                "更新中"
            } else {
                title
            },
        );
    }
    let today = &a.calendar.days[0];
    g.center(
        1178.,
        33.,
        21.,
        g.p.ink,
        format!("{}  {}", today.date.format("%-m月%-d日"), today.weekday()),
    );
    g.center(1178., 62., 17., g.p.secondary, &a.calendar.lunar);
    g.line(1284., 37., 1284., 59., g.p.rule, 1.);
    g.center(
        1394.,
        48.,
        17.,
        g.p.focus,
        format!("{} · {}", a.calendar.term, a.calendar.phenology),
    );
    let switch = Path::rounded_rectangle(
        g.pt(1510., 25.),
        Size::new(110. * g.x, 44. * g.y),
        (22. * g.k).into(),
    );
    g.f.fill(&switch, g.p.selected);
    g.f.stroke(
        &switch,
        Stroke::default().with_width(g.k).with_color(g.p.rule),
    );
    if a.choice.theme == Art::Sumi {
        g.dot(1538., 47., 11., g.p.ink);
        g.dot(1538., 47., 6., g.p.paper);
    } else if g.p.light {
        g.dot(1538., 47., 11., g.p.ink);
        g.dot(1543., 43., 9.5, g.p.selected);
    } else {
        g.icon(1538., 47., 100, g.p.focus);
    }
    g.center(
        1581.,
        47.,
        20.,
        g.p.ink,
        if g.p.light { "暗色" } else { "亮色" },
    );
}
fn painting(g: &mut Brush, a: &App) {
    let r = &a.report;
    let d = &r.details;
    let cur = &r.hours[0];
    let poem = &a.poems.current;
    let city = if r.fetched == 0 && a.choice.theme.mountain_site() {
        a.choice.site.name()
    } else {
        &r.place.name
    };
    let city: String = city.chars().take(11).collect();
    let n = city.chars().count() as f32;
    let size = (389. / n.max(1.)).min(53.);
    let (primary, secondary) = if g.p.light {
        (g.p.ink, g.p.secondary)
    } else {
        (IVORY, MUTED)
    };
    g.ink(44., 151., size, primary, &city);
    if n <= 5. {
        let hint = if a.choice.theme == Art::Canal {
            "江南水乡"
        } else {
            match a.choice.site {
                Site::Lu => "五老峰南",
                Site::Gu => "西泠桥畔",
                Site::Li => "漓水烟岚",
                Site::Fuchun => "桐庐江上",
                Site::Huang => "松石云海",
            }
        };
        g.small(
            59. + n * size,
            166.,
            19.,
            secondary,
            if r.fetched == 0 {
                hint.to_owned()
            } else {
                format!(
                    "画境 · {}",
                    if a.choice.theme == Art::Canal {
                        "江南"
                    } else {
                        a.choice.site.name()
                    }
                )
            },
        )
    }
    let wind = format!("{}{}", d.direction, value(d.scale, "级"));
    let when = branch(hour_of(&a.local_time));
    g.small(
        46.,
        202.,
        19.,
        secondary,
        format!("{when}时 · {wind} · 体感 {}", value(d.feels, "°")),
    );
    let tag = if a.previewing() {
        let weather = a
            .preview
            .map(crate::atmosphere::Weather::name)
            .unwrap_or(&cur.text);
        let parts = [
            a.period.map(crate::lighting::Period::name),
            Some(weather),
            a.wind_preview.map(crate::atmosphere::Wind::name),
        ];
        format!(
            "预览 · {}",
            parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
        )
    } else if r.fetched == 0 {
        "演示数据".to_owned()
    } else {
        format!(
            "当地 {}  ·  {} {}",
            a.local_time,
            if a.cached {
                "缓存"
            } else if r.is_open_meteo() {
                "预报"
            } else {
                "观测"
            },
            r.observed
        )
    };
    g.ink(46., 237., 17., g.p.reflection, tag);
    if !a.notice.is_empty() {
        g.ink(46., 273., 16., RED, a.notice);
    }
    g.vertical(583., 135., 25., primary, &poem.first);
    g.vertical(546., 135., 25., primary, &poem.second);
    g.vertical(631., 137., 16., secondary, &poem.author);
    g.rect(615., 220., 34., 67., SEAL);
    g.edge(615., 220., 34., 67., RED);
    g.vertical(632., 242., 21., IVORY, a.poems.stamp());
    let temp = cur.temp;
    g.label(
        (42., 943.),
        104.,
        primary,
        temp,
        Font::with_name(if cfg!(target_os = "linux") {
            "Liberation Serif"
        } else {
            "Times New Roman"
        }),
        Alignment::Left,
    );
    let w = if temp < 0 { 36. } else { 0. } + if temp.abs() >= 10 { 104. } else { 52. };
    g.num(42. + w + 32., 927., 32., secondary, "°C");
    g.rect(
        420.,
        906.,
        232.,
        96.,
        if g.p.light {
            Color {
                a: 0.88,
                ..g.p.panel
            }
        } else {
            Color::from_rgba(0.1, 0.11, 0.12, 0.78)
        },
    );
    g.edge(
        420.,
        906.,
        232.,
        96.,
        Color {
            a: 0.34,
            ..g.p.reflection
        },
    );
    let code = a.preview.map_or(cur.code, |w| w as u16);
    g.icon(453., 940., code, g.p.reflection);
    let txt = if let Some(s) = a.preview {
        format!("{} · 预览", s.name())
    } else if code == 400 {
        "寒江小雪".into()
    } else {
        cur.text.clone()
    };
    let size = (166. / txt.chars().count().max(1) as f32).min(24.);
    g.center(547., 939., size, primary, txt);
    g.center(
        536.,
        978.,
        16.,
        secondary,
        format!(
            "{}° / {}° · {}",
            r.high,
            r.low,
            if a.previewing() {
                "退出预览".to_owned()
            } else {
                format!("清气 {}", d.aqi.as_deref().unwrap_or("—"))
            }
        ),
    );
}
fn chart(g: &mut Brush, a: &App) {
    let r = &a.report;
    let hours = &r.hours[a.page..r.hours.len().min(a.page + 8)];
    let n = hours.len();
    let step = 895. / n as f32;
    let cur = &r.hours[a.hour];
    g.ink(718., 138., 27., g.p.ink, "十二时辰  ·  寒暑墨迹");
    let hint = if n > 1 {
        format!(
            "{}  {}  {}°  ·  {}",
            cur.label,
            cur.text,
            cur.temp,
            if a.page == 0 {
                "每两小时一记"
            } else {
                "后续时辰"
            }
        )
    } else {
        "等待预报".into()
    };
    g.ink(1025., 140., 18., g.p.secondary, hint);
    if r.hours.len() > 8 {
        g.edge(1458., 124., 150., 32., g.p.rule);
        g.center(
            1533.,
            140.,
            18.,
            g.p.ink,
            if a.page == 0 {
                "后四时辰  ›"
            } else {
                "‹  返回当前"
            },
        )
    }
    let min = hours.iter().map(|h| h.temp).min().unwrap_or(0) as f32;
    let max = hours.iter().map(|h| h.temp).max().unwrap_or(0) as f32;
    let (middle, span) = if !g.p.light && a.world.star_strength() > 0. {
        (268., 62.)
    } else {
        (248., 86.)
    };
    let points: Vec<_> = hours
        .iter()
        .enumerate()
        .map(|(i, h)| {
            (
                718. + step * (i as f32 + 0.5),
                middle - (h.temp as f32 - (min + max) * 0.5) * span / (max - min).max(4.),
            )
        })
        .collect();
    let path = |p: &mut canvas::path::Builder| {
        p.move_to(g.pt(points[0].0, points[0].1));
        for pair in points.windows(2) {
            let [(x, y), (u, v)] = [pair[0], pair[1]];
            p.bezier_curve_to(g.pt((x + u) * 0.5, y), g.pt((x + u) * 0.5, v), g.pt(u, v));
        }
    };
    let shade = Path::new(|p| {
        path(p);
        p.line_to(g.pt(points[n - 1].0, 315.));
        p.line_to(g.pt(points[0].0, 315.));
        p.close()
    });
    let curve = Path::new(path);
    let grad = canvas::gradient::Linear::new(g.pt(0., 195.), g.pt(0., 315.))
        .add_stop(
            0.,
            Color {
                a: if a.choice.theme == Art::Sumi {
                    0.085
                } else {
                    0.32
                },
                ..g.p.curve
            },
        )
        .add_stop(1., Color { a: 0., ..g.p.curve });
    g.f.fill(&shade, grad);
    g.f.stroke(
        &curve,
        Stroke::default()
            .with_color(g.p.curve)
            .with_width(2.7 * g.k),
    );
    for (i, &(x, y)) in points.iter().enumerate() {
        let h = &hours[i];
        let active = a.page + i == a.hour;
        if active {
            g.rect(x - step * 0.47, 320., step * 0.94, 96., g.p.selected);
            let mut dy = y + 8.;
            while dy < 319. {
                g.line(x, dy, x, dy + 3., g.p.focus, 0.95);
                dy += 8.;
            }
        }
        g.dot(x, y, if active { 9. } else { 6. }, g.p.paper);
        g.dot(
            x,
            y,
            if active { 6. } else { 3.5 },
            if active { g.p.focus } else { g.p.curve },
        );
        g.num(
            x,
            y - 24.,
            19.,
            if active { g.p.focus } else { g.p.ink },
            format!("{}°", h.temp),
        );
        g.icon(
            x,
            341.,
            h.code,
            if active { g.p.focus } else { g.p.secondary },
        );
        g.center(
            x,
            371.,
            20.,
            g.p.ink,
            format!("{}时", branch(hour_of(&h.label))),
        );
        g.num(x, 399., 18., g.p.secondary, &h.label);
    }
}
fn week(g: &mut Brush, a: &App) {
    g.ink(718., 495., 27., g.p.ink, "七日晴雨册页");
    if let Some(day) = a.forecast_day(a.day) {
        let selected = &a.calendar.days[a.day];
        g.label(
            (1608., 496.),
            18.,
            g.p.secondary,
            format!(
                "{}  {}  农历{}  ·  {}  最低 {}  最高 {}",
                selected.date.format("%-m月%-d日"),
                selected.weekday(),
                selected.lunar,
                day.text.chars().take(6).collect::<String>(),
                value(day.low, "°"),
                value(day.high, "°")
            ),
            KAI,
            Alignment::Right,
        );
    }
    for (i, day) in a.calendar.days.iter().enumerate() {
        let x = 776. + 129. * i as f32;
        let active = i == a.day;
        g.rect(
            x - 58.,
            537.,
            116.,
            221.,
            if active {
                g.p.selected
            } else {
                Color {
                    a: 0.53,
                    ..g.p.panel
                }
            },
        );
        let color = if day.weekend() {
            if g.p.light {
                mix(SEAL, g.p.ink, 0.25)
            } else {
                mix(RED, IVORY, 0.58)
            }
        } else if active {
            g.p.focus
        } else {
            g.p.ink
        };
        g.edge(
            x - 58.,
            537.,
            116.,
            221.,
            if active { g.p.focus } else { g.p.rule },
        );
        g.center(x, 567., 24., color, day.weekday());
        let prefix = match i {
            0 => "今日 ",
            1 => "明日 ",
            _ => "",
        };
        g.label(
            (x, 599.),
            19.,
            g.p.secondary,
            format!("{prefix}{}", day.date.format("%m/%d")),
            SONG,
            Alignment::Center,
        );
        if let Some(item) = a.forecast_day(i) {
            g.icon(
                x,
                639.,
                item.code,
                if active { g.p.focus } else { g.p.secondary },
            );
            g.center(
                x,
                670.,
                18.,
                g.p.ink,
                item.text.chars().take(6).collect::<String>(),
            );
            g.num(x - 25., 718., 19., g.p.secondary, value(item.low, "°"));
            g.num(x + 25., 718., 19., g.p.ink, value(item.high, "°"));
            let bar = canvas::gradient::Linear::new(g.pt(x, 698.), g.pt(x, 738.))
                .add_stop(0., g.p.focus)
                .add_stop(1., g.p.curve);
            g.f.fill_rectangle(g.pt(x - 3., 698.), Size::new(7. * g.x, 40. * g.y), bar);
        } else {
            g.center(x, 658., 18., g.p.secondary, "—")
        }
    }
}
fn foot(g: &mut Brush, a: &App) {
    let d = &a.report.details;
    g.ink(718., 834., 21., g.p.ink, "岁时物候");
    g.small(
        847.,
        834.,
        18.,
        g.p.secondary,
        format!(
            "日出 {} · 日落 {}",
            crate::weather::Solar::label(a.sun.rise),
            crate::weather::Solar::label(a.sun.set)
        ),
    );
    let (yes, no) = advice(Sky::of(a.report.hours[0].code), a.world.scene.season);
    g.ink(
        718.,
        876.,
        19.,
        g.p.secondary,
        format!("{} · {}", a.calendar.term, a.calendar.phenology),
    );
    g.ink(
        718.,
        907.,
        18.,
        g.p.secondary,
        match a.world.scene.season {
            Season::Spring => "桃花临水，春山新绿，宜写江南。",
            Season::Summer => "竹影摇窗，一池荷风入画来。",
            Season::Autumn => "雁过远山，枫红一江秋色。",
            Season::Winter => "寒枝点墨，山静如眠，留白成雪。",
        },
    );
    for (y, ch, txt, c) in [
        (
            953.,
            "宜",
            yes,
            if g.p.light {
                g.p.secondary
            } else {
                mix(g.p.paper, g.p.secondary, 0.34)
            },
        ),
        (994., "忌", no, SEAL),
    ] {
        g.rect(718., y - 14., 34., 29., c);
        g.center(735., y, 19., IVORY, ch);
        g.ink(764., y, 19., g.p.secondary, txt);
    }
    let values = [
        ("清气 · AQI", d.aqi.clone().unwrap_or("—".into())),
        ("湿润", value(d.humidity, "%")),
        ("风力", value(d.scale, "级")),
        (
            "目力",
            d.visibility
                .map_or_else(|| "—".into(), |km| format!("{km:.1} km")),
        ),
        ("气压", value(d.pressure, " hPa")),
        ("紫外线", value(d.uv, " 级")),
    ];
    for (i, (name, v)) in values.iter().enumerate() {
        let x = 1115. + (i % 3) as f32 * 171.;
        let y = 817. + (i / 3) as f32 * 102.;
        g.rect(x, y, 151., 88., g.p.panel);
        g.edge(x, y, 151., 88., g.p.rule);
        g.ink(x + 13., y + 25., 18., g.p.secondary, name);
        g.small(x + 13., y + 59., 22., g.p.ink, v)
    }
    if a.report.fetched != 0 {
        g.small(
            708.,
            1026.,
            15.,
            g.p.secondary,
            if a.report.is_open_meteo() {
                a.report.credits.join(" · ")
            } else {
                format!("和风天气  {}", a.report.credits.join("  "))
            },
        )
    }
}

impl Board<'_> {
    fn hit(&self, b: Rectangle, c: mouse::Cursor) -> Option<Msg> {
        let pt = c.position_in(b)?;
        let (x, y) = (pt.x * 1648. / b.width, pt.y * 1048. / b.height);
        let a = self.0;
        if a.settings.is_some() {
            return None;
        }
        if (1504.0..1626.).contains(&x) && (18.0..76.).contains(&y) {
            return Some(Msg::Art(Choice {
                dark: a.world.bright,
                ..a.choice
            }));
        }
        if a.menu {
            return Some(Msg::Menu);
        }
        if y < 88. {
            if x < 265. {
                return Some(Msg::Menu);
            }
            if (282.0..378.0).contains(&x) {
                let site = Site::Gu;
                let theme = Art::Sumi;
                return Some(Msg::Art(Choice {
                    theme,
                    site,
                    ..a.choice
                }));
            }
            return match x as i32 {
                766..=841 => Some(Msg::Menu),
                842..=916 => Some(Msg::Toggle),
                917..=991 => Some(Msg::Refresh),
                992..=1071 => Some(Msg::Open),
                _ => None,
            };
        }
        if (522.0..661.).contains(&x) && (115.0..337.).contains(&y) {
            return Some(Msg::Shuffle);
        }
        if x < 480. && y < 249. {
            return Some(Msg::Open);
        }
        if x > 420. && x < 652. && (907.0..1004.0).contains(&y) {
            return Some(if a.previewing() { Msg::Live } else { Msg::Menu });
        }
        if (1458.0..1608.0).contains(&x) && (120.0..164.0).contains(&y) && a.report.hours.len() > 8
        {
            return Some(Msg::Page);
        }
        if (718.0..1613.0).contains(&x) && (172.0..425.0).contains(&y) {
            let n = (a.report.hours.len() - a.page).min(8);
            return Some(Msg::Hour(
                a.page + (((x - 718.) / 895. * n as f32) as usize).min(n - 1),
            ));
        }
        if (718.0..1610.0).contains(&x) && (537.0..758.0).contains(&y) {
            let i = ((x - 718.) / 129.) as usize;
            if a.forecast_day(i).is_some() {
                return Some(Msg::Day(i));
            }
        }
        None
    }
}
impl canvas::Program<Msg> for Board<'_> {
    type State = ();
    fn update(
        &self,
        _: &mut (),
        e: &canvas::Event,
        b: Rectangle,
        c: mouse::Cursor,
    ) -> Option<canvas::Action<Msg>> {
        if matches!(
            e,
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) {
            return self
                .hit(b, c)
                .map(|m| canvas::Action::publish(m).and_capture());
        }
        None
    }
    fn mouse_interaction(&self, _: &(), b: Rectangle, c: mouse::Cursor) -> mouse::Interaction {
        if self.hit(b, c).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        b: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let a = self.0;
        let x = b.width / 1648.;
        let y = b.height / 1048.;
        let palette = a.palette();
        let strength = if palette.light || a.choice.theme == Art::Sumi {
            0.
        } else {
            a.world.star_strength()
        };
        let mut layers = Vec::with_capacity(2);
        if strength > 0. {
            let mut f = Frame::new(renderer, b.size());
            let mut g = Brush {
                p: palette,
                f: &mut f,
                x,
                y,
                k: x.min(y * 1.16),
            };
            paper(&mut g, strength);
            night_sky(
                &mut g,
                strength,
                a.world.clock,
                (a.report.hours.len() - a.page).min(8),
            );
            layers.push(f.into_geometry());
        }
        layers.push(a.drawing.draw(renderer, b.size(), |frame| {
            let mut g = Brush {
                p: palette,
                f: frame,
                x,
                y,
                k: x.min(y * 1.16),
            };
            if strength == 0. {
                paper(&mut g, 0.);
            }
            if a.choice.theme == Art::Sumi {
                fibres(&mut g);
            }
            header(&mut g, a);
            painting(&mut g, a);
            chart(&mut g, a);
            week(&mut g, a);
            foot(&mut g, a);
        }));
        layers
    }
}
