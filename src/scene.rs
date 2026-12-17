use crate::background::{Scene, Season, Theme};
use crate::lighting::Light;
use crate::{
    Msg,
    atmosphere::{Atmosphere, Weather},
};
use iced::{Event, Rectangle, mouse, wgpu as gpu, widget::shader};
const N: usize = 256;
const EVENTS: usize = 8;
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Sky {
    #[default]
    Clear,
    Cloud,
    Rain,
    Snow,
    Fog,
    Storm,
}
impl Sky {
    pub fn of(code: u16) -> Self {
        Weather::of(code).sky()
    }
}
pub struct World {
    pub scene: Scene,
    pub sky: Sky,
    pub light: Light,
    pub air: Atmosphere,
    pub temp: i32,
    pub clock: f32,
    pub disabled: bool,
    pub clear_view: bool,
    pub bright: bool,
    pub paper_light: f32,
    // Integrated horizontal displacement, wave phase, speed and gust amplitude.
    flow: [f32; 4],
    snow: [f32; N],
    events: [[f32; 4]; EVENTS],
    index: usize,
    seed: u32,
}
impl Default for World {
    fn default() -> Self {
        Self {
            scene: Scene {
                theme: Theme::Canal,
                season: Season::Spring,
                site: Default::default(),
            },
            sky: Sky::Cloud,
            light: Light::at(
                12.,
                crate::weather::Solar::daylight(6., 18.),
                None,
                Sky::Cloud,
            ),
            air: Atmosphere::default(),
            temp: 24,
            clock: 0.,
            disabled: false,
            clear_view: false,
            bright: false,
            paper_light: 0.,
            flow: [0.; 4],
            snow: [0.; N],
            events: [[0., 0., -100., 0.]; EVENTS],
            index: 0,
            seed: 21,
        }
    }
}
impl World {
    pub fn star_strength(&self) -> f32 {
        self.light.stars
            * match self.sky {
                Sky::Clear => 1.,
                Sky::Cloud if self.air.weather == Weather::Overcast => 0.,
                Sky::Cloud => (1. - self.air.clouds).powi(2),
                _ => 0.,
            }
    }
    pub fn set_scene(&mut self, scene: Scene) {
        if scene != self.scene {
            self.scene = scene;
            self.events = [[0., 0., -100., 0.]; EVENTS];
        }
    }
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    pub fn tick(&mut self, dt: f32) {
        self.clock += dt;
        let target = self.bright as u8 as f32;
        let delta = dt / 1.6;
        self.paper_light = if self.scene.theme == Theme::Sumi {
            target.clamp(self.paper_light - delta, self.paper_light + delta)
        } else {
            target
        };
        let pulse =
            (0.5 + 0.32 * (self.clock * 1.67).sin() + 0.18 * (self.clock * 3.13).cos()).powi(2);
        let speed = self.air.speed + self.air.gust * pulse;
        let lateral = if self.air.speed > 0.01 {
            self.air.cross * speed / self.air.speed
        } else {
            0.
        };
        let eddy = (speed - lateral.abs()).max(0.) * 0.31 * (self.clock * 0.87).sin();
        self.flow[0] += (lateral + eddy) * dt;
        self.flow[1] += (0.32 + speed * 0.17) * dt;
        self.flow[2] = (speed / 20.).clamp(0., 1.);
        self.flow[3] = pulse;
        let cold = self.sky == Sky::Snow && self.air.weather != Weather::Sleet;
        let snowfall = self.air.density
            * if self.air.weather == Weather::Flurry {
                0.56 + 0.44 * (self.clock * 0.69).sin()
            } else {
                1.
            };
        let previous = self.snow;
        for (i, &h) in previous.iter().enumerate() {
            let slope = (previous[i.saturating_sub(1)] + previous[(i + 1).min(N - 1)]) * 0.5 - h;
            let depth = 0.046 + 0.008 * (i as f32 * 0.18).sin() + 0.006 * (i as f32 * 0.091).cos();
            let change = if cold {
                snowfall * (1. - h / depth).max(0.) * (0.001 + 0.009 * self.rand())
            } else if matches!(self.sky, Sky::Rain | Sky::Storm)
                || self.air.weather == Weather::Sleet
            {
                -0.009
            } else if self.temp > 0 {
                -0.004
            } else {
                0.
            };
            self.snow[i] = (h + dt * (change + 3.8 * slope)).clamp(0., 0.067);
        }
    }
    fn effect(&mut self, x: f32, y: f32, kind: f32) {
        self.events[self.index] = [x, y, self.clock, kind];
        self.index = (self.index + 1) % EVENTS;
    }
    pub fn touch(&mut self, x: f32, y: f32, drag: bool) {
        let i = ((x * N as f32) as usize).min(N - 1);
        if y > 0.998 - self.snow[i] && self.snow[i] > 0.0006 {
            for (j, h) in self.snow.iter_mut().enumerate() {
                let d = (j.abs_diff(i) as f32 / 8.).min(1.);
                *h *= 0.09 + 0.91 * d * d;
            }
            self.effect(x, y, 1.);
        } else if self.scene.water(x, y) {
            self.effect(
                x,
                y,
                if self.scene.theme == Theme::Sumi {
                    5.
                } else {
                    0.
                },
            );
        } else if !drag {
            // In the ink theme every click leaves a short-lived, expanding
            // splash. It keeps the scene tactile without changing navigation.
            if self.scene.theme == Theme::Sumi {
                self.effect(x, y, 5.);
                return;
            }
            if let Some(&(cx, cy)) = self
                .scene
                .lanterns()
                .iter()
                .find(|&&(a, b)| (x - a).abs() < 0.035 && (y - b).abs() < 0.06)
            {
                self.effect(cx, cy, 2.)
            } else if self.star_strength() > 0.1 && y < 0.43 && (x > 0.32 || y < 0.29) {
                self.effect(x, y, 4.)
            } else if (x < 0.42 && y < 0.58) || (x > 0.52 && y < 0.42) {
                self.effect(x, y, 3.)
            }
        }
    }
}
#[derive(Default)]
pub struct Pointer {
    drag: bool,
    last: f32,
}
#[derive(Debug)]
pub struct Frame(Vec<u8>, Scene, Rectangle);
impl shader::Program<Msg> for World {
    type State = Pointer;
    type Primitive = Frame;
    fn update(
        &self,
        p: &mut Pointer,
        event: &Event,
        b: Rectangle,
        c: mouse::Cursor,
    ) -> Option<shader::Action<Msg>> {
        if self.disabled {
            p.drag = false;
            return None;
        }
        let drag = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                p.drag = true;
                false
            }
            Event::Mouse(mouse::Event::ButtonReleased(_) | mouse::Event::CursorLeft)
            | Event::Window(iced::window::Event::Unfocused) => {
                p.drag = false;
                return None;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
                if p.drag && self.clock - p.last > 0.045 =>
            {
                true
            }
            _ => return None,
        };
        let point = c.position_in(b)?;
        p.last = self.clock;
        Some(shader::Action::publish(Msg::Touch(
            point.x / b.width,
            point.y / b.height,
            drag,
        )))
    }
    fn draw(&self, _: &Pointer, _: mouse::Cursor, bounds: Rectangle) -> Frame {
        let l = self.light;
        let mut values = vec![
            self.clock,
            l.day,
            self.air.cross,
            self.sky as u8 as f32,
            self.clear_view as u8 as f32,
            l.disk,
            if self.scene.theme == Theme::Sumi {
                self.paper_light
            } else {
                self.bright as u8 as f32
            },
            l.moon,
            self.air.density,
            self.scene.theme as u8 as f32,
            self.scene.season as u8 as f32,
            self.air.weather as u16 as f32,
        ];
        let orbit_x = if self.scene.theme == Theme::Sumi {
            l.phase
        } else {
            l.x
        };
        values.extend([orbit_x, l.y, l.stars, bounds.width / bounds.height.max(1.)]);
        for (color, extra) in [
            (l.zenith, self.air.clouds),
            (l.horizon, self.air.veil),
            (l.sun, self.air.speed),
        ] {
            values.extend(color);
            values.push(extra);
        }
        values.extend(self.flow);

        values.extend(self.events.iter().flatten());
        values.extend(self.snow);
        Frame(
            values.into_iter().flat_map(f32::to_ne_bytes).collect(),
            self.scene,
            bounds,
        )
    }
}
pub struct Pipeline {
    render: gpu::RenderPipeline,
    bind: Option<((Scene, u32, u32), gpu::BindGroup)>,
    params: gpu::Buffer,
}
impl Pipeline {
    fn texture(
        &self,
        (scene, w, h): (Scene, u32, u32),
        dev: &gpu::Device,
        q: &gpu::Queue,
    ) -> gpu::BindGroup {
        use gpu::util::DeviceExt;
        let picture = crate::landscape::paint_scene(scene, w, h);
        let tex = dev.create_texture_with_data(
            q,
            &gpu::TextureDescriptor {
                label: Some(scene.theme.name()),
                size: gpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: gpu::TextureDimension::D2,
                format: gpu::TextureFormat::Rgba8Unorm,
                usage: gpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            gpu::util::TextureDataOrder::LayerMajor,
            &picture,
        );
        let view = tex.create_view(&Default::default());
        let sampler = dev.create_sampler(&gpu::SamplerDescriptor {
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            ..Default::default()
        });
        dev.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &self.render.get_bind_group_layout(0),
            entries: &[
                gpu::BindGroupEntry {
                    binding: 0,
                    resource: self.params.as_entire_binding(),
                },
                gpu::BindGroupEntry {
                    binding: 1,
                    resource: gpu::BindingResource::TextureView(&view),
                },
                gpu::BindGroupEntry {
                    binding: 2,
                    resource: gpu::BindingResource::Sampler(&sampler),
                },
            ],
        })
    }
}
impl shader::Pipeline for Pipeline {
    fn new(dev: &gpu::Device, _: &gpu::Queue, fmt: gpu::TextureFormat) -> Self {
        let params = dev.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: ((32 + EVENTS * 4 + N) * 4) as u64,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let module = dev.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("Canal"),
            source: gpu::ShaderSource::Wgsl(include_str!("scene.wgsl").into()),
        });
        let render = dev.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: gpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(gpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(fmt.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            render,
            bind: None,
            params,
        }
    }
}
// Round up to size classes, not individual resize events. Bound GPU memory on large displays.
fn extent(w: f32, h: f32, scale: f32, limit: u32) -> (u32, u32) {
    let ratio = ((w / h.max(1.) * 16.).round() / 16.).clamp(0.5, 3.);
    let rows = ((h * scale / 384.).ceil() as u32).max(4) * 384;
    let height = rows.min(2688).min(limit);
    let width = (height as f32 * ratio).round() as u32;
    (width.min(4096).min(limit), height)
}
impl shader::Primitive for Frame {
    type Pipeline = Pipeline;
    fn prepare(
        &self,
        p: &mut Pipeline,
        dev: &gpu::Device,
        q: &gpu::Queue,
        _: &Rectangle,
        viewport: &shader::Viewport,
    ) {
        let (w, h) = extent(
            self.2.width,
            self.2.height,
            viewport.scale_factor(),
            dev.limits().max_texture_dimension_2d,
        );
        let key = if self.1.theme == Theme::Sumi {
            (self.1, 1536, 1024)
        } else {
            (self.1, w, h)
        };
        if p.bind.as_ref().is_none_or(|(prev, _)| *prev != key) {
            p.bind = Some((key, p.texture(key, dev, q)));
        }
        q.write_buffer(&p.params, 0, &self.0);
    }
    fn draw(&self, p: &Pipeline, pass: &mut gpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&p.render);
        let Some((_, bind)) = &p.bind else {
            return false;
        };
        pass.set_bind_group(0, bind, &[]);
        pass.draw(0..3, 0..1);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wind_drives_drift_and_waves_at_each_strength() {
        let report = crate::weather::Report::demo();
        let flows = crate::atmosphere::Wind::ALL.map(|wind| {
            let mut w = World {
                air: Atmosphere::resolve(&report, None, Some(wind)),
                ..World::default()
            };
            for _ in 0..60 {
                w.tick(1. / 60.);
            }
            w.flow
        });
        assert_eq!(flows[0][0], 0.);
        for pair in flows.windows(2) {
            assert!(pair[0][0] < pair[1][0]);
            assert!(pair[0][1] < pair[1][1]);
            assert!(pair[0][2] < pair[1][2]);
        }
    }
    #[test]
    fn sumi_transition_reverses_without_jumping() {
        let mut w = World {
            bright: true,
            ..World::default()
        };
        w.scene.theme = Theme::Sumi;
        w.tick(0.8);
        assert!((w.paper_light - 0.5).abs() < 1e-5);
        w.bright = false;
        w.tick(0.4);
        assert!((w.paper_light - 0.25).abs() < 1e-5);
        w.tick(0.8);
        assert_eq!(w.paper_light, 0.);
        w.bright = true;
        w.tick(1.7);
        assert_eq!(w.paper_light, 1.);
    }
    #[test]
    fn snow_depth_tracks_intensity_and_sleet_melts_it() {
        let report = crate::weather::Report::demo();
        let [light, mut heavy] = [Weather::LightSnow, Weather::Blizzard].map(|weather| {
            let mut w = World {
                sky: weather.sky(),
                air: Atmosphere::resolve(&report, Some(weather), None),
                temp: -3,
                ..World::default()
            };
            for _ in 0..100 {
                w.tick(0.05);
            }
            w
        });
        assert!(heavy.snow.iter().sum::<f32>() > light.snow.iter().sum::<f32>());
        heavy.air.weather = Weather::Sleet;
        for _ in 0..200 {
            heavy.tick(0.05);
        }
        assert!(heavy.snow.iter().all(|&v| v == 0.));
    }
    #[test]
    fn meteors_only_in_visible_night_sky() {
        let mut w = World {
            sky: Sky::Clear,
            light: Light::at(
                23.,
                crate::weather::Solar::daylight(6., 18.),
                None,
                Sky::Clear,
            ),
            ..World::default()
        };
        w.touch(0.5, 0.23, false);
        assert_eq!(w.events[0][3], 4.);
        w.touch(0.5, 0.23, true);
        assert_eq!(w.index, 1);
        w.touch(0.2, 0.4, false);
        assert_eq!(w.events[1][3], 3.);
        w.sky = Sky::Rain;
        w.touch(0.5, 0.23, false);
        assert_eq!(w.index, 2);
        assert_eq!(w.star_strength(), 0.);
        w.sky = Sky::Clear;
        w.light = Light::at(
            12.,
            crate::weather::Solar::daylight(6., 18.),
            None,
            Sky::Clear,
        );
        w.touch(0.5, 0.23, false);
        assert_eq!(w.index, 2);
    }
    #[test]
    fn display_extent_tracks_dpi_and_aspect() {
        let panel = extent(458., 636., 1.5, 8192);
        assert!(panel.0 >= 687 && panel.1 >= 954);
        let full = extent(1920., 1080., 2., 8192);
        assert!(full.0 >= 3840 && full.1 >= 2160);
        let limited = extent(3200., 1800., 2., 2048);
        assert!(limited.0 <= 2048 && limited.1 <= 2048);
    }
    #[test]
    fn snow_and_ripples() {
        let mut w = World {
            sky: Sky::Snow,
            ..Default::default()
        };
        for _ in 0..900 {
            w.tick(0.05)
        }
        assert!(w.snow.iter().all(|&v| v > 0.02 && v < 0.07));
        w.touch(0.5, 0.99, false);
        assert!(w.snow[128] < 0.007 && w.events[0][3] == 1.);
        w.set_scene(Scene {
            theme: Theme::Canal,
            season: Season::Summer,
            site: Default::default(),
        });
        w.touch(0.575, 0.79, false);
        assert_eq!(w.index, 1);
        w.touch(0.18, 0.71, false);
        assert_eq!(w.index, 2);
        w.sky = Sky::Rain;
        for _ in 0..200 {
            w.tick(0.05)
        }
        assert_eq!(w.snow[0], 0.);
    }
}
