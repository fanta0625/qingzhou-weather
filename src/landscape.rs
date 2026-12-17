//! Vector landscape, rasterized only when the scene or display size class changes.
//! Premultiplied colors preserve subpixel coverage over the animated sky and river.
use crate::background::{Scene, Season, Site, Theme};
#[path = "landscape/sumi.rs"]
mod sumi;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, SpreadMode, Stroke, Transform,
};

const WATER: f32 = 704.;
type Pt = (f32, f32);
fn shore(x: f32) -> f32 {
    877. + 37. * (x * 5.1 - 2.1).sin() + 12. * (x * 14. - 0.6).cos()
}
pub fn water(theme: Theme, x: f32, y: f32) -> bool {
    let boat = (x - 0.575).abs() < 0.067 && (0.747..0.803).contains(&y);
    if theme == Theme::Sumi {
        return (0.704..0.925).contains(&y) && !boat;
    }
    let bank = theme != Theme::Ink && x > 0.69 && y < 0.708 + 0.11 * (x - 0.69);
    (WATER..shore(x)).contains(&(y * 1000.)) && !boat && !bank
}

fn paint(c: u32, alpha: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, alpha);
    p
}
fn shade(a: u32, b: u32, k: f32) -> u32 {
    let channel = |n: u32| {
        let a = ((a >> n) & 255) as f32;
        let b = ((b >> n) & 255) as f32;
        ((a + (b - a) * k.clamp(0., 1.)) as u32) << n
    };
    channel(0) | channel(8) | channel(16)
}
fn gradient(y: f32, end: f32, stops: &[(f32, u32)]) -> Paint<'static> {
    let stops = stops
        .iter()
        .map(|&(t, c)| {
            GradientStop::new(
                t,
                Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, 255),
            )
        })
        .collect();
    Paint {
        shader: LinearGradient::new(
            Point::from_xy(0., y),
            Point::from_xy(0., end),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap(),
        ..Default::default()
    }
}
fn line_path(pts: &[Pt]) -> PathBuilder {
    let mut path = PathBuilder::new();
    path.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        path.line_to(x, y);
    }
    path
}
struct Brush {
    image: Pixmap,
    scale: Transform,
    w: f32,
    rng: fastrand::Rng,
    season: Season,
    site: Site,
}
impl Brush {
    fn r(&mut self) -> f32 {
        self.rng.f32()
    }
    fn fill(&mut self, mut path: PathBuilder, p: &Paint) {
        path.close();
        if let Some(shape) = path.finish() {
            self.image
                .fill_path(&shape, p, FillRule::Winding, self.scale, None)
        }
    }
    fn poly(&mut self, a: &[Pt], c: u32, alpha: u8) {
        self.fill(line_path(a), &paint(c, alpha))
    }
    fn stroke(&mut self, path: PathBuilder, width: f32, c: u32, alpha: u8) {
        if let Some(shape) = path.finish() {
            let style = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            self.image
                .stroke_path(&shape, &paint(c, alpha), &style, self.scale, None);
        }
    }
    fn line(&mut self, a: &[Pt], width: f32, c: u32, alpha: u8) {
        self.stroke(line_path(a), width, c, alpha);
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, alpha: u8) {
        if let Some(path) = PathBuilder::from_circle(x, y, r) {
            self.image
                .fill_path(&path, &paint(c, alpha), FillRule::Winding, self.scale, None);
        }
    }
    // Needles grow in uneven whorls, grouped in one path per tree.
    fn pine(&mut self, x: f32, y: f32, h: f32, c: u32) {
        let lean = (self.r() - 0.5) * h * 0.19;
        let mut p = line_path(&[(x - h * 0.017, y), (x + lean, y - h), (x + h * 0.017, y)]);
        p.close();
        let count = if h < 13. { 11 } else { 27 };
        for side in [-1., 1.] {
            for i in 0..count {
                let f = (i as f32 + 0.5) / count as f32;
                let a = x + lean * (1. - f);
                let b = y - h + h * f * 0.83;
                let len = side * h * (0.024 + f * 0.205) * (0.44 + 0.65 * self.r());
                let drop = h * (0.034 + f * 0.10) * self.r();
                p.move_to(a, b);
                p.quad_to(a + len * 0.42, b + drop, a + len, b + drop);
                for k in (1..=5).rev() {
                    let t = (k as f32 - 0.45) / 5.;
                    p.line_to(a + len * t, b + drop + h * (0.013 + self.r() * 0.053));
                    p.line_to(a + len * (t - 0.12), b + drop + h * 0.014);
                }
                p.line_to(a, b + h * 0.06);
                p.close();
            }
        }
        self.fill(p, &paint(c, 255));
    }

    fn mountains(&mut self, theme: Theme) {
        let (far, near, veil) = match self.season {
            Season::Spring => (0x819899, 0x203d41, 0xe5dfd6),
            Season::Summer => (0x779998, 0x153537, 0xd6ece6),
            Season::Autumn => (0xa59278, 0x382b27, 0xefd8b9),
            Season::Winter => (0x84929d, 0x172a37, 0xe1ebef),
        };
        let w = self.w;
        // The five ridges recede into alternating washes of pale mist and ink.
        for layer in 0..5 {
            let depth = layer as f32 / 4.;
            let color = shade(far, near, depth);
            let h = [456., 506., 552., 610., 656.][layer];
            let end = [592., 638., 678., 708., 724.][layer];
            let n = (w * 1.45) as usize;
            let mut levels = Vec::with_capacity(n + 1);
            let mut p = PathBuilder::new();
            p.move_to(-2., WATER);
            for j in 0..=n {
                let u = j as f32 / n as f32;
                let x = u * (w + 4.) - 2.;
                let peak = ridge(self.site, u, layer);
                let y = (h + peak + (if theme == Theme::Canal { 23. } else { 0. })).min(702.);
                levels.push(y);
                p.line_to(x, y);
            }
            p.line_to(w + 2., WATER);
            let wash = gradient(
                h - 55.,
                end,
                &[
                    (0., color),
                    (0.38, shade(color, veil, 0.16)),
                    (0.91, shade(color, veil, 0.92 - depth * 0.47)),
                    (1., shade(color, veil, 0.82 - depth * 0.35)),
                ],
            );
            self.fill(p, &wash);
            // Dry brush fissures following the fall line of each rock face.
            let count = (w * 0.26) as usize;
            for _ in 0..count {
                let j = self.rng.usize(1..n - 1);
                let x = j as f32 / n as f32 * (w + 4.) - 2.;
                let y = levels[j] + self.r().powi(2) * 26.;
                if y > 689. {
                    continue;
                }
                let length = (8. + self.r().powi(2) * 108.).min(701. - y);
                let dx = (self.r() - 0.62) * length * 0.72;
                let width = self.r().powi(2) * 15. + 0.7;
                let mut p = PathBuilder::new();
                p.move_to(x, y);
                for k in 1..=8 {
                    let t = k as f32 / 8.;
                    p.line_to(
                        x + dx * t + (self.r() - 0.45) * width * 0.36,
                        y + t * length,
                    );
                }
                p.quad_to(
                    x + width + dx * 0.74,
                    y + length * 0.54,
                    x + width * 0.15,
                    y + length * 0.05,
                );
                let (c, a) = if self.r() > 0.72 {
                    (veil, 12)
                } else {
                    (near, 6 + layer as u8)
                };
                self.fill(p, &paint(c, a));
            }
            if layer >= 2 {
                let density = if theme == Theme::Village { 0.73 } else { 0.46 };
                for _ in 0..(w * density) as usize {
                    let j = self.rng.usize(0..n);
                    let x = j as f32 / n as f32 * w;
                    let size = 2. + self.r().powi(2) * [0., 0., 7., 14., 25.][layer];
                    if levels[j] > 698. {
                        continue;
                    }
                    let c = shade(color, near, 0.15 * self.r());
                    self.pine(x, (levels[j] + 2.).min(702.), size, c);
                }
            }
        }
        if theme == Theme::Ink && matches!(self.site, Site::Huang | Site::Li) {
            let u = (610..880)
                .map(|i| i as f32 / 1000.)
                .min_by_key(|&u| (ridge(self.site, u, 3) * 100.) as i32)
                .unwrap();
            self.traveler(u * w, 610. + ridge(self.site, u, 3) + 2.);
        }
    }
    fn traveler(&mut self, x: f32, y: f32) {
        let c = 0x0a1a20;
        self.poly(
            &[
                (x - 6., y),
                (x - 5., y - 24.),
                (x - 1., y - 30.),
                (x + 5., y - 24.),
                (x + 8., y - 12.),
                (x + 17., y - 5.),
                (x + 7., y - 4.),
                (x + 9., y),
                (x + 3., y),
                (x, y - 7.),
            ],
            c,
            255,
        );
        self.dot(x - 1., y - 30., 3.8, c, 255);
        self.poly(
            &[(x - 11., y - 31.), (x, y - 37.), (x + 10., y - 32.)],
            c,
            255,
        );
        let mut p = line_path(&[(x - 4., y - 27.)]);
        p.cubic_to(x + 14., y - 21., x + 18., y - 36., x + 37., y - 33.);
        p.cubic_to(x + 21., y - 36., x + 16., y - 20., x - 4., y - 24.);
        self.fill(p, &paint(0xb43720, 255));
    }

    fn house(&mut self, x: f32, y: f32, size: f32, floors: usize) {
        let wood = 0x201e1f;
        let mut w = size;
        let mut b = y;
        for i in 0..floors {
            let top = b - w * 0.53;
            self.poly(
                &[
                    (x - w * 0.66, b),
                    (x - w * 0.66, top),
                    (x + w * 0.66, top),
                    (x + w * 0.66, b),
                ],
                wood,
                255,
            );
            for j in -2..=2 {
                let a = x + j as f32 * w * 0.225;
                let pane = if self.r() > 0.33 { 0xf3b368 } else { 0x664937 };
                self.poly(
                    &[
                        (a - w * 0.08, b - w * 0.07),
                        (a - w * 0.08, top + w * 0.11),
                        (a + w * 0.08, top + w * 0.11),
                        (a + w * 0.08, b - w * 0.07),
                    ],
                    pane,
                    245,
                );
                self.line(&[(a, b - w * 0.07), (a, top + w * 0.11)], 0.85, wood, 255);
            }
            self.line(
                &[(x - w * 0.74, b - 1.), (x + w * 0.74, b - 1.)],
                w * 0.055,
                0x372120,
                255,
            );
            let mut roof = line_path(&[(x - w, top - w * 0.19)]);
            roof.quad_to(x - w * 0.63, top, x, top - w * 0.46);
            roof.quad_to(x + w * 0.63, top, x + w, top - w * 0.19);
            roof.quad_to(x + w * 0.94, top + w * 0.07, x, top + w * 0.038);
            roof.quad_to(x - w * 0.94, top + w * 0.07, x - w, top - w * 0.19);
            self.fill(roof, &paint(0x152128, 255));
            for d in [-1., 1.] {
                let mut edge = line_path(&[(x, top - w * 0.46)]);
                edge.quad_to(x + d * w * 0.63, top, x + d * w, top - w * 0.19);
                self.stroke(edge, 1.05, 0xddc4a1, 229);
                self.line(
                    &[
                        (x + d * w, top - w * 0.19),
                        (x + d * w * 1.05, top - w * 0.26),
                    ],
                    1.,
                    wood,
                    255,
                );
            }
            if i + 1 == floors {
                self.line(&[(x, top - w * 0.4), (x, top - w * 0.88)], 1.9, wood, 255);
                self.dot(x, top - w * 0.77, 1.9, 0xc89958, 255);
            }
            b = top - w * 0.19;
            w *= 0.83;
        }
    }
    fn settlement(&mut self, scene: Scene) {
        let w = self.w;
        if scene.theme == Theme::Ink {
            if scene.site == Site::Gu {
                self.house(0.76 * w, 664., 33., 4);
            }
            return;
        }
        let canal = scene.theme == Theme::Canal;
        if canal {
            // White walls, tiled roofs and a stone moon bridge.
            for i in 0..10 {
                let x = w * (0.42 + i as f32 * 0.068);
                let y = 685. - self.r() * 45.;
                let dx = w * 0.045;
                self.poly(
                    &[
                        (x - dx, 704.),
                        (x - dx, y),
                        (x, y - 18.),
                        (x + dx, y),
                        (x + dx, 704.),
                    ],
                    0xd4c7aa,
                    255,
                );
                self.line(
                    &[(x - dx - 3., y), (x, y - 18.), (x + dx + 5., y + 2.)],
                    5.,
                    0x1a232a,
                    255,
                );
                for a in [-0.6, -0.3, 0.3, 0.6] {
                    self.line(
                        &[(x + dx * a, y + 5.), (x + dx * a, y + 18.)],
                        4.1,
                        0x4a3224,
                        255,
                    )
                }
            }
            let mut bridge = line_path(&[(-1., 705.), (-1., 677.)]);
            bridge.quad_to(w * 0.29, 571., w * 0.65, 694.);
            bridge.line_to(w * 0.65, 704.);
            bridge.line_to(w * 0.492, 704.);
            bridge.cubic_to(w * 0.48, 626., w * 0.19, 626., w * 0.17, 704.);
            self.fill(bridge, &paint(0x354147, 255));
            let mut rail = line_path(&[(0., 669.)]);
            rail.quad_to(w * 0.29, 563., w * 0.65, 686.);
            self.stroke(rail, 3., 0x333433, 255);
            for i in 0..23 {
                let t = i as f32 / 22.;
                let x = w * (0.58 * t + 0.07 * t * t);
                let y = 669. - 212. * t + 229. * t * t;
                self.line(&[(x, y + 9.), (x, y - 4.)], 3., 0x3a4240, 255);
            }
        }
        for i in 0..32 {
            let x = w * (0.70 + 0.32 * i as f32 / 32.);
            let h = 15. + self.r() * 58. + (x / w - 0.7) * 190.;
            self.pine(x, 701., h, 0x183138);
        }
        if canal {
            self.house(0.91 * w, 700., 69., 3);
            self.house(0.753 * w, 704., 51., 3);
            for &(u, v) in scene.lanterns() {
                let (x, y) = (u * w, v * 1000.);
                self.line(&[(x, y - 19.), (x, y + 17.)], 1., 0xb23517, 255);
                self.dot(x, y, 9., 0xc43413, 255);
                self.dot(x - 1., y, 6., 0xff8337, 255);
                self.dot(x - 2., y, 3., 0xffda8b, 255);
            }
        } else {
            self.house(w * 0.831, 696., 44., 5);
            self.house(w * 0.94, 697., 39., 2);
        }
        for i in 0..43 {
            let x = w * (0.66 + i as f32 * 0.009);
            let h = 7. + self.r().powi(2) * 54.;
            self.pine(x, 715., h, 0x142528);
        }
        let mut bank = line_path(&[(w * 0.644, 704.)]);
        bank.quad_to(w * 0.82, 665., w + 3., 687.);
        bank.line_to(w + 3., 745.);
        self.fill(bank, &paint(0x142429, 255));
    }
    fn skiff(&mut self) {
        let x = self.w * 0.575;
        let b = 792.;
        let dark = 0x0d1820;
        let gold = 0xfbd9a0;
        let mut hull = line_path(&[(x - 50., b - 10.)]);
        hull.cubic_to(x - 29., b - 3., x + 30., b - 4., x + 51., b - 12.);
        hull.quad_to(x + 39., b + 3., x + 21., b + 5.);
        hull.line_to(x - 28., b + 5.);
        hull.quad_to(x - 41., b + 1., x - 50., b - 10.);
        self.fill(hull, &paint(dark, 255));
        let mut rim = line_path(&[(x - 49., b - 10.)]);
        rim.cubic_to(x - 29., b - 3., x + 30., b - 4., x + 51., b - 12.);
        self.stroke(rim, 1.2, gold, 240);
        let mut cabin = line_path(&[(x - 31., b - 6.)]);
        cabin.cubic_to(x - 30., b - 31., x + 1., b - 30., x + 3., b - 6.);
        self.fill(cabin, &paint(0x3c3028, 255));
        for i in 0..6 {
            let t = i as f32;
            let mut cane = line_path(&[(x - 31. + t * 5., b - 6.)]);
            cane.quad_to(
                x - 30. + t * 4.,
                b - 18. - t * 2.,
                x - 20. + t * 3.,
                b - 23. + t * 0.35,
            );
            self.stroke(cane, 0.86, 0xcc9861, 211);
        }
        self.line(
            &[(x + 3., b - 6.), (x + 3., b - 28.), (x + 11., b - 28.)],
            1.,
            dark,
            255,
        );
        for i in (1..=10).rev() {
            self.dot(x + 9., b - 20., i as f32 * 0.97, 0xff7b13, 23);
        }
        self.dot(x + 9., b - 20., 3.3, 0xffaf3c, 255);
        self.dot(x + 9., b - 20., 1.9, 0xfff3b0, 255);
        self.poly(
            &[
                (x + 14., b - 7.),
                (x + 21., b - 26.),
                (x + 28., b - 24.),
                (x + 31., b - 9.),
            ],
            dark,
            255,
        );
        self.dot(x + 25., b - 28., 4., dark, 255);
        self.poly(
            &[(x + 14., b - 29.), (x + 24., b - 36.), (x + 36., b - 29.)],
            0x422d1f,
            255,
        );
        self.line(
            &[(x + 14., b - 29.), (x + 24., b - 36.), (x + 36., b - 29.)],
            0.95,
            gold,
            215,
        );
        self.line(
            &[(x + 26., b - 24.), (x + 34., b - 17.), (x + 42., b - 18.)],
            3.,
            dark,
            255,
        );
        self.line(&[(x + 23., b - 26.), (x + 66., b + 5.)], 1.4, 0x573721, 255);
        self.line(&[(x + 23., b - 27.), (x + 66., b + 4.)], 0.65, gold, 209);
        for _ in 0..52 {
            let y = b + 6. + self.r().powi(2) * 24.;
            let a = x + 9. + (self.r() - 0.5) * 16.;
            let len = self.r() * 7.;
            self.line(&[(a - len, y), (a + len, y)], 0.64, 0xffb44c, 116);
        }
    }

    fn blossom(&mut self, x: f32, y: f32, r: f32) {
        let flower = match self.season {
            Season::Winter => 0xb91e29,
            Season::Spring => 0xef91a3,
            Season::Summer => 0x447344,
            Season::Autumn => 0xc94816,
        };
        let color = shade(flower, 0xffe8b6, self.r() * 0.35);
        if matches!(self.season, Season::Summer | Season::Autumn) {
            let dx = (self.r() - 0.45) * r * 4.;
            let mut leaf = line_path(&[(x, y)]);
            leaf.quad_to(x + dx - 4., y + 5., x + dx, y + r * 2.6);
            leaf.quad_to(x + dx + 5., y + 4., x, y);
            self.fill(leaf, &paint(color, 243));
        } else {
            let twist = self.r() * 6.;
            for j in 0..5 {
                let a = twist + j as f32 * 1.2566;
                let shade = shade(color, 0xffe2d4, self.r() * 0.27);
                self.dot(
                    x + a.sin() * r * 0.55,
                    y + a.cos() * r * 0.55,
                    r * 0.51,
                    shade,
                    245,
                );
            }
            self.dot(x, y, r * 0.40, flower, 250);
            for _ in 0..5 {
                let u = x + (self.r() - 0.5) * r * 0.68;
                let v = y + (self.r() - 0.5) * r * 0.68;
                self.dot(u, v, r * 0.093, 0xffdf8d, 240);
            }
        }
    }
    fn branch(&mut self, start: Pt, angle: f32, len: f32, r: f32, depth: u8) {
        let mut a = angle;
        let (mut x, mut y) = start;
        for i in 0..7 {
            a += (self.r() - 0.48) * 0.50;
            let u = x + len * a.cos() / 7.;
            let v = y + len * a.sin() / 7.;
            let width = r * (1. - i as f32 * 0.09);
            self.line(&[(x, y), (u, v)], width, 0x201d21, 255);
            self.line(
                &[(x, y - width * 0.35), (u, v - width * 0.35)],
                width * 0.15,
                0x9f8170,
                167,
            );
            (x, y) = (u, v);
            if (i == 3 || i == 6) && depth > 0 {
                let d = if self.r() < 0.55 { -1. } else { 1. };
                let tilt = if i == 3 { d * 0.86 } else { d * 0.34 };
                self.branch((x, y), a + tilt, len * 0.62, r * 0.51, depth - 1)
            }
            if depth <= 1 && self.r() > 0.52 {
                let size = 1.4 + self.r().powi(2) * 5.;
                self.blossom(x, y, size);
            }
        }
    }
    fn bank(&mut self) {
        let w = self.w;
        let mut path = line_path(&[(-2., 1002.)]);
        for i in 0..=720 {
            let x = i as f32 / 720.;
            let y = shore(x) + 2.8 * noise(x * 48.) + 1.2 * noise(x * 226.);
            path.line_to(x * (w + 4.) - 2., y);
        }
        path.line_to(w + 2., 1002.);
        let color = if self.season == Season::Winter {
            0x929fa7
        } else {
            0x3d4641
        };
        self.fill(
            path,
            &gradient(844., 981., &[(0., color), (0.46, 0x16242a), (1., 0x070e14)]),
        );
        let mut reeds = PathBuilder::new();
        for _ in 0..(w * 0.68) as usize {
            let u = self.r();
            let b = shore(u) + self.r() * 36. + 2.;
            let h = (0.23 + 0.77 * (u * 18.4).cos().abs())
                * self.r().powi(2)
                * if u < 0.33 || u > 0.86 { 56. } else { 23. };
            let x = u * w;
            let lean = 0.53 * self.r() * h;
            reeds.move_to(x - 1., b);
            reeds.quad_to(x, b - h * 0.65, x + lean, b - h);
            reeds.quad_to(x + 2., b - h * 0.56, x + 1., b);
            reeds.close();
        }
        self.fill(reeds, &paint(0x112027, 239));
    }
}

fn noise(x: f32) -> f32 {
    let hash = |i: i32| {
        let mut k = (i as u32).wrapping_mul(0x9e3779b9);
        k = (k ^ (k >> 16)).wrapping_mul(0x85ebca6b);
        ((k ^ (k >> 13)) & 65535) as f32 / 32768. - 1.
    };
    let i = x.floor() as i32;
    let t = x - x.floor();
    hash(i) + (hash(i + 1) - hash(i)) * t * t * (3. - 2. * t)
}
fn ridge(site: Site, u: f32, i: usize) -> f32 {
    let z = u + i as f32 * 0.283 + site as u8 as f32 * 1.38;
    let f = match site {
        Site::Lu => 36. * (z * 7.3 - 2.2).cos() + 25. * noise(z * 7.),
        Site::Huang => 33. * (z * 7.5).cos() - 67. * (z * 17.).sin().abs() + 13. * (z * 42.).sin(),
        Site::Li => -125. * (0.5 + 0.5 * (z * 20.).sin()).powf(2.15) + 18. * (z * 11.).cos(),
        Site::Gu => -123. * (-((z.fract() - 0.68) * 5.5).powi(2)).exp() + 21. * (z * 12.).sin(),
        Site::Fuchun => 21. * (z * 6.).sin() + 14. * (z * 17.).cos() + 6. * (z * 37.).sin(),
    };
    let coarse = 16. * noise(z * 17.4)
        + 9. * noise(z * 33.2)
        + 5. * noise(z * 71.)
        + 2.6 * noise(z * 161.)
        + 1.4 * noise(z * 411.);
    let valley = (0.5 - (u - 0.49).abs()).max(0.) * 2.;
    (f + coarse) * (1. - i as f32 * 0.128) + valley * valley * 45. - 9.
}

pub fn paint_scene(scene: Scene, width: u32, height: u32) -> Vec<u8> {
    if scene.theme == Theme::Sumi {
        return sumi::painting(width, height);
    }
    let w = 1000. * width as f32 / height as f32;
    let mut p = Brush {
        image: Pixmap::new(width, height).expect("bounded landscape extent"),
        scale: Transform::from_scale(width as f32 / w, height as f32 / 1000.),
        w,
        season: scene.season,
        site: scene.site,
        rng: fastrand::Rng::with_seed(103 + scene.site as u64),
    };
    p.mountains(scene.theme);
    p.settlement(scene);
    p.skiff();
    p.bank();
    p.rng = fastrand::Rng::with_seed(487 + scene.site as u64);
    p.branch((-8., 422.), -0.37, 127., 12., 4);
    p.branch((-6., 439.), -0.18, 95., 5.2, 3);
    p.image.take()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_at_multiple_resolutions() {
        for &theme in Theme::AVAILABLE {
            let scene = Scene {
                theme,
                site: Site::Lu,
                season: Season::Winter,
            };
            for (w, h) in [(768, 1024), (1920, 1080)] {
                let p = paint_scene(scene, w, h);
                assert_eq!(p.len(), (w * h * 4) as usize);
                if theme == Theme::Sumi {
                    assert!(p.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
                    assert!(p.as_chunks::<4>().0.iter().any(|pixel| pixel[0] < 60));
                    assert!(p.as_chunks::<4>().0.iter().any(|pixel| pixel[0] > 230));
                    continue;
                }
                let p = Pixmap::from_vec(p, tiny_skia::IntSize::from_wh(w, h).unwrap()).unwrap();
                assert_eq!(p.pixel(w / 2, h / 4).unwrap().alpha(), 0);
                assert_eq!(p.pixel(w / 2, h * 99 / 100).unwrap().alpha(), 255);
                assert!(
                    p.pixels()
                        .iter()
                        .filter(|p| (1..255).contains(&p.alpha()))
                        .count()
                        > 500
                );
            }
        }
    }
}
