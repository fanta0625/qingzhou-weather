use crate::{
    Msg,
    app::{App, Form},
    atmosphere::{Weather, Wind},
    palette::Palette,
};
use iced::{
    Alignment, Background, Border, Color, Element, Fill,
    widget::{
        button, canvas, column, container, opaque, row, scrollable, shader, space, stack, text,
        text_input,
    },
};
type El<'a> = Element<'a, Msg>;
fn glass(p: Palette, alpha: f32, r: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color {
            a: alpha,
            ..p.paper
        })),
        border: Border {
            radius: r.into(),
            width: 1.,
            color: p.rule,
        },
        text_color: Some(p.ink),
        ..Default::default()
    }
}
fn pill(p: Palette, label: &str, msg: Msg, active: bool) -> El<'static> {
    control(p, label, msg, active, false)
}
fn control(p: Palette, label: &str, msg: Msg, active: bool, compact: bool) -> El<'static> {
    button(text(label.to_owned()).size(14).center())
        .width(if compact { Fill } else { iced::Length::Shrink })
        .padding(if compact { [5, 2] } else { [7, 14] })
        .on_press(msg)
        .style(move |_, s| {
            let hover = matches!(s, button::Status::Hovered | button::Status::Pressed);
            let bg = if active {
                p.focus
            } else if hover {
                p.selected
            } else {
                p.panel
            };
            button::Style {
                background: Some(bg.into()),
                text_color: if active { p.paper } else { p.ink },
                border: glass(p, 1., 22.).border,
                ..Default::default()
            }
        })
        .into()
}
impl App {
    pub fn view(&self, _: iced::window::Id) -> El<'_> {
        use crate::background::{Season, Theme as Art};
        use crate::lighting::Period;
        let p = self.palette();
        let scene = shader(&self.world);
        if self.world.clear_view {
            return scene.width(Fill).height(Fill).into();
        }
        let (_, h) = self.size;
        use iced::Length::FillPortion;
        let bg = container(column![
            space().height(FillPortion(88)),
            row![
                scene.width(FillPortion(687)).height(Fill),
                space().width(FillPortion(961))
            ]
            .height(FillPortion(960))
        ])
        .height(Fill)
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(p.paper.into()),
            ..Default::default()
        });
        let mut layers = stack![
            bg,
            canvas(crate::dashboard::Board(self))
                .width(Fill)
                .height(Fill)
        ];
        if self.menu {
            let mut arts = row![].spacing(6);
            for &theme in Art::AVAILABLE {
                arts = arts.push(pill(
                    p,
                    theme.name(),
                    Msg::Art(crate::background::Choice {
                        theme,
                        ..self.choice
                    }),
                    self.choice.theme == theme,
                ));
            }
            let mut seasons = row![].spacing(6);
            for season in [
                None,
                Some(Season::Spring),
                Some(Season::Summer),
                Some(Season::Autumn),
                Some(Season::Winter),
            ] {
                let choice = crate::background::Choice {
                    season,
                    ..self.choice
                };
                seasons = seasons.push(pill(
                    p,
                    season.map_or("随月份", Season::name),
                    Msg::Art(choice),
                    self.choice.season == season,
                ))
            }
            let mut opts = column![].spacing(5);
            let items: Vec<_> = std::iter::once(None)
                .chain(Weather::ALL.into_iter().map(Some))
                .collect();
            for group in items.chunks(7) {
                let mut buttons = row![].spacing(5);
                for &item in group {
                    buttons = buttons.push(control(
                        p,
                        item.map_or("实况", Weather::name),
                        Msg::Select(item),
                        self.preview == item,
                        true,
                    ));
                }
                opts = opts.push(buttons);
            }
            let mut winds = row![control(
                p,
                "实况",
                Msg::Wind(None),
                self.wind_preview.is_none(),
                true
            )]
            .spacing(5);
            for wind in Wind::ALL {
                winds = winds.push(control(
                    p,
                    wind.name(),
                    Msg::Wind(Some(wind)),
                    self.wind_preview == Some(wind),
                    true,
                ));
            }
            let mut form = column![
                row![
                    text("画境").size(21),
                    space().width(14),
                    pill(p, "恢复实况", Msg::Live, false),
                    space().width(Fill),
                    pill(p, "收起", Msg::Menu, false)
                ]
                .align_y(Alignment::Center),
                arts
            ]
            .spacing(9);
            {
                form = form
                    .push(
                        text("时令   ·   切换季节保留实况天气")
                            .size(13)
                            .color(p.secondary),
                    )
                    .push(seasons)
            }
            let mut times =
                row![pill(p, "自动", Msg::Time(None), self.period.is_none())].spacing(5);
            for period in Period::ALL {
                times = times.push(pill(
                    p,
                    period.name(),
                    Msg::Time(Some(period)),
                    self.period == Some(period),
                ));
            }
            let poem = &self.poems.current;
            let card = container(
                form.push(
                    text("时光   ·   自动跟随当地日出日落")
                        .size(13)
                        .color(p.secondary),
                )
                .push(times)
                .push(
                    text("风力   ·   选择秋季看落叶随风翻转")
                        .size(13)
                        .color(p.secondary),
                )
                .push(winds)
                .push(
                    text("天气   ·   仅预览画面，预报数据保持不变")
                        .size(13)
                        .color(p.secondary),
                )
                .push(opts)
                .push(
                    row![
                        text("题诗").size(14),
                        space().width(Fill),
                        text(self.poems.note).size(13).color(p.secondary),
                        pill(p, "换一首", Msg::Shuffle, false),
                        pill(p, "联网取诗", Msg::FetchPoem, false)
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .push(
                    text(format!("{}《{}》", poem.author, poem.title))
                        .size(14)
                        .color(p.ink),
                )
                .push(
                    text(if self.world.star_strength() > 0.1 {
                        "点星空划出流星   ·   点水面泛起涟漪   ·   空格沉浸"
                    } else {
                        "点击河面或枝头   ·   拖动底边扫雪   ·   空格沉浸"
                    })
                    .size(13)
                    .color(p.secondary),
                ),
            )
            .width(464)
            .padding(18)
            .style(move |_| glass(p, 0.99, 10.));
            layers = layers.push(
                container(opaque(
                    scrollable(card).width(476).height(iced::Length::Shrink),
                ))
                .align_right(Fill)
                .padding(iced::Padding::new(14.).top(h * 0.084 + 3.)),
            )
        }
        if let Some(f) = &self.settings {
            let panel = scrollable(self.form(f)).height(iced::Length::Shrink);
            layers = layers.push(opaque(container(panel).center(Fill).padding(10).style(
                |_| container::Style {
                    background: Some(Color::from_rgba(0.01, 0.03, 0.04, 0.74).into()),
                    ..Default::default()
                },
            )))
        }
        layers.into()
    }
    fn form<'a>(&self, f: &'a Form) -> El<'a> {
        let p = self.palette();
        if f.about {
            return container(
                column![
                    row![
                        text("关于晴舟").size(24),
                        space().width(Fill),
                        pill(p, "返回设置", Msg::About, false)
                    ]
                    .align_y(Alignment::Center),
                    text(format!("当前版本  v{}", crate::version()))
                        .size(15)
                        .color(p.secondary),
                    text(concat!(
                        "开源协议   GNU GPL v3  ·  ",
                        env!("CARGO_PKG_LICENSE")
                    ))
                    .size(15),
                    text("GitHub 仓库").size(15),
                    text(crate::REPOSITORY).size(15).color(p.ink),
                    pill(
                        p,
                        if f.copied {
                            "已复制"
                        } else {
                            "复制仓库地址"
                        },
                        Msg::CopyRepository,
                        true
                    )
                ]
                .spacing(14),
            )
            .width(484)
            .padding(24)
            .style(move |_| glass(p, 0.98, 22.))
            .into();
        }
        let mut form = column![
            row![
                text("天气设置").size(24),
                space().width(Fill),
                pill(p, "关于晴舟", Msg::About, false),
                space().width(8),
                pill(p, "返回", Msg::Close, false)
            ]
            .align_y(Alignment::Center),
            row![
                pill(p, "Open-Meteo", Msg::OpenMeteo(true), f.open_meteo),
                pill(p, "和风天气", Msg::OpenMeteo(false), !f.open_meteo)
            ]
            .spacing(10)
        ]
        .spacing(12);
        if f.open_meteo {
            form = form.push(
                text("免 Key · 仅限非商业使用 · 空气质量采用美国 AQI")
                    .color(p.secondary)
                    .size(14),
            );
            if f.saved_key {
                form = form.push(
                    text("已保存的和风凭据保留在本机。")
                        .color(p.secondary)
                        .size(13),
                );
            }
        } else {
            form = form
                .push(text("和风天气  ·  API Host").color(p.secondary).size(14))
                .push(
                    text_input("控制台 → 设置 → 专属 API Host", &f.host)
                        .on_input(Msg::Host)
                        .padding(10),
                )
                .push(text(crate::store::KEY_LABEL).color(p.secondary).size(14))
                .push(
                    text_input(
                        if f.saved_key {
                            "留空沿用当前 Key"
                        } else {
                            "输入和风天气 Key"
                        },
                        &f.key,
                    )
                    .secure(true)
                    .on_input(Msg::Key)
                    .padding(10),
                );
        }
        form = form.push(
            row![
                pill(p, "自动定位", Msg::Auto(true), f.auto),
                pill(p, "手动城市", Msg::Auto(false), !f.auto)
            ]
            .spacing(10),
        );
        if f.auto {
            form = form.push(
                text(if cfg!(windows) {
                    "优先使用系统位置，无法获取时按 IP 估算。"
                } else {
                    "按 IP 估算位置，不准确时可手动选城市。"
                })
                .color(p.secondary)
                .size(14),
            )
        } else {
            form = form.push(
                text_input(
                    if f.open_meteo {
                        "城市、拼音或纬度,经度"
                    } else {
                        "城市、区县或 Location ID"
                    },
                    &f.city,
                )
                .padding(10)
                .on_input(Msg::City)
                .on_submit(Msg::Save),
            )
        }
        form = form
            .push(
                row![
                    text("自动刷新").size(14).color(p.secondary),
                    pill(p, "30 分钟", Msg::Hourly(false), !f.hourly),
                    pill(p, "1 小时", Msg::Hourly(true), f.hourly)
                ]
                .align_y(Alignment::Center)
                .spacing(10),
            )
            .push(
                text(format!(
                    "本机自动请求上限   {} 次 / 小时   ·   {} 次 / 24 小时",
                    crate::limits::PER_HOUR,
                    crate::limits::PER_DAY
                ))
                .size(13)
                .color(p.secondary),
            );
        let info = if self.loading {
            "正在请求天气，请稍候…"
        } else if !f.warning.is_empty() {
            f.warning
        } else if f.confirm {
            "清除本地配置和缓存后，Open-Meteo 将重新定位。"
        } else {
            "空格切换沉浸模式   ·   Esc 返回"
        };
        form = form.push(
            text(info)
                .size(13)
                .color(if f.warning.is_empty() && !f.confirm {
                    p.secondary
                } else {
                    p.focus
                }),
        );
        let mut footer = row![].align_y(Alignment::Center).spacing(10);
        if !self.loading {
            footer = footer
                .push(pill(p, "保存并更新", Msg::Save, true))
                .push(space().width(Fill));
            if self.configured || !self.notice.is_empty() {
                if f.confirm {
                    footer = footer.push(pill(p, "确认清除", Msg::Forget, true))
                }
                footer = footer.push(pill(
                    p,
                    if f.confirm {
                        "取消"
                    } else {
                        "清除本地数据"
                    },
                    Msg::Reset,
                    false,
                ))
            }
        }
        container(form.push(footer))
            .padding(24)
            .width(484)
            .style(move |_| glass(p, 0.98, 22.))
            .into()
    }
}
