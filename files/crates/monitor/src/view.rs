// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! The window: its pages, the list of programs and the graphs.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use arke_ui::{
    assets::Icon,
    components::{Button, ButtonVariant, IconButton, IconButtonSize, Switch, search_frame},
    scrollbar::{ScrollbarDrag, ScrollbarState, scrollbar},
    text_input::TextInput,
    theme,
};
use gpui::{
    AnyElement, AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, PathBuilder, Pixels, Render, RenderImage, Rgba, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, UniformListScrollHandle, Window,
    canvas, div, img, point, prelude::FluentBuilder as _, px, relative, uniform_list,
};
use serene_kit::{figure, glyph, nav_item, pages, root, title_bar};

use crate::sample::{self, Column, Group, History, Reader, Sample, bytes, per_second};
use crate::system::{self, Startup};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Programs,
    Performance,
    Startup,
}

/// One line of the list: a program, or one of its processes when it is open.
enum Line {
    Group(usize),
    Process(usize, usize),
}

pub struct Monitor {
    page: Page,
    search: Entity<TextInput>,
    sample: Sample,
    ready: bool,
    cpu: History,
    memory: History,
    disk: History,
    down: History,
    up: History,
    by: Column,
    descending: bool,
    groups: Rc<Vec<Group>>,
    open: HashSet<String>,
    /// The program picked, and the process of it when one is.
    picked: Option<(String, Option<u32>)>,
    startup: Vec<Startup>,
    note: Option<SharedString>,
    /// Read once for each program file; `None` when it has no icon, or while it is being read.
    icons: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    list: UniformListScrollHandle,
    list_drag: ScrollbarDrag,
    scroll: ScrollHandle,
}

impl Monitor {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new("Search programs", cx));
        cx.observe(&search, |this, _, cx| {
            this.sort(cx);
            cx.notify();
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let mut reader = cx.background_spawn(async { Reader::new() }).await;
            loop {
                let (back, sample) = cx
                    .background_spawn(async move {
                        let sample = reader.read();
                        (reader, sample)
                    })
                    .await;
                reader = back;
                if this.update(cx, |this, cx| this.take(sample, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(1)).await;
            }
        })
        .detach();
        let page = match std::env::args().skip_while(|a| a != "--page").nth(1).as_deref() {
            Some("performance") => Page::Performance,
            Some("startup") => Page::Startup,
            _ => Page::Programs,
        };
        Self {
            page,
            search,
            sample: Sample::default(),
            ready: false,
            cpu: History::default(),
            memory: History::default(),
            disk: History::default(),
            down: History::default(),
            up: History::default(),
            by: Column::Memory,
            descending: true,
            groups: Rc::default(),
            open: HashSet::new(),
            picked: None,
            startup: system::startup(),
            note: None,
            icons: HashMap::new(),
            list: UniformListScrollHandle::new(),
            list_drag: Rc::new(ScrollbarState::default()),
            scroll: ScrollHandle::new(),
        }
    }

    fn take(&mut self, sample: Sample, cx: &mut Context<Self>) {
        self.cpu.push(sample.cpu);
        self.memory.push(sample.memory_used as f32 / sample.memory_total.max(1) as f32);
        self.disk.push(sample.disk as f32);
        self.down.push(sample.down as f32);
        self.up.push(sample.up as f32);
        self.sample = sample;
        self.ready = true;
        self.read_icons(cx);
        self.sort(cx);
        cx.notify();
    }

    fn read_icons(&mut self, cx: &mut Context<Self>) {
        let mut new = vec![];
        for exe in self.sample.procs.iter().filter_map(|p| p.exe.as_ref()) {
            if !self.icons.contains_key(exe) {
                self.icons.insert(exe.clone(), None);
                new.push(exe.clone());
            }
        }
        if new.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let read = cx.background_spawn(async move { new.into_iter().filter_map(|exe| picture(&exe).map(|i| (exe, i))).collect::<Vec<_>>() }).await;
            let _ = this.update(cx, |this, cx| {
                this.icons.extend(read.into_iter().map(|(exe, image)| (exe, Some(image))));
                cx.notify();
            });
        })
        .detach();
    }

    fn sort(&mut self, cx: &Context<Self>) {
        let filter = self.search.read(cx).text().to_owned();
        self.groups = Rc::new(sample::groups(&self.sample.procs, &filter, self.by, self.descending));
    }

    fn sort_by(&mut self, by: Column, cx: &mut Context<Self>) {
        // Names read down from A, numbers from the biggest.
        self.descending = if self.by == by { !self.descending } else { by != Column::Name };
        self.by = by;
        self.sort(cx);
        cx.notify();
    }

    fn lines(&self) -> Vec<Line> {
        let mut out = Vec::with_capacity(self.groups.len());
        for (i, group) in self.groups.iter().enumerate() {
            out.push(Line::Group(i));
            if group.procs.len() > 1 && self.open.contains(&group.name) {
                out.extend((0..group.procs.len()).map(|p| Line::Process(i, p)));
            }
        }
        out
    }

    fn picked_pids(&self) -> Vec<u32> {
        match &self.picked {
            Some((_, Some(pid))) => vec![*pid],
            Some((name, None)) => self
                .groups
                .iter()
                .find(|g| g.name == *name)
                .map(|g| g.procs.iter().map(|p| p.pid).collect())
                .unwrap_or_default(),
            None => vec![],
        }
    }

    fn end_picked(&mut self, cx: &mut Context<Self>) {
        let Some((name, _)) = self.picked.clone() else { return };
        let pids = self.picked_pids();
        let left = pids.iter().filter(|&&pid| !system::end(pid)).count();
        self.note = Some(if left == 0 {
            format!("{name} was ended").into()
        } else if left == pids.len() {
            format!("Windows did not let {name} be ended").into()
        } else {
            format!("{name}: {left} of {} parts could not be ended", pids.len()).into()
        });
        self.picked = None;
        cx.notify();
    }

    fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        if page == Page::Startup {
            self.startup = system::startup();
        }
        cx.notify();
    }

    fn search_box(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let typed = !self.search.read(cx).text().is_empty();
        let focused = self.search.focus_handle(cx).is_focused(window);
        search_frame(focused, typed)
            .w(theme::scaled_px(320.))
            .child(glyph(Icon::Search).text_color(theme::text_subtle()))
            .child(div().flex_1().min_w_0().child(self.search.clone()))
            .when(typed, |d| {
                d.child(IconButton::new("clear", Icon::Close, "Clear").size(IconButtonSize::Small).on_click(
                    cx.listener(|this, _, _, cx| this.search.update(cx, |s, cx| s.set_text("", cx))),
                ))
            })
    }

    // ---- Programs ----

    fn head(&self, by: Column, label: &'static str, width: Option<Pixels>, now: Option<String>, cx: &Context<Self>) -> impl IntoElement {
        let on = self.by == by;
        div()
            .id(label)
            .h_full()
            .px(theme::s_12())
            .flex()
            .flex_col()
            .justify_center()
            .when_some(width, |d, w| d.flex_none().w(w).items_end())
            .when(width.is_none(), |d| d.flex_1().min_w_0())
            .hover(|s| s.bg(theme::wash()))
            .on_click(cx.listener(move |this, _, _, cx| this.sort_by(by, cx)))
            .children(now.map(|n| div().text_size(theme::fs_15()).text_color(theme::text()).child(n)))
            .child(
                theme::type_caption(div())
                    .text_color(if on { theme::signal() } else { theme::text_muted() })
                    .child(format!("{label}{}", if !on { "" } else if self.descending { " ↓" } else { " ↑" })),
            )
    }

    fn programs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.sample;
        let count = self.lines().len();
        let picked = self.picked.is_some();
        let show = self.picked_pids().first().and_then(|pid| s.procs.iter().find(|p| p.pid == *pid)).and_then(|p| p.exe.clone());
        let memory = s.memory_used * 100 / s.memory_total.max(1);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .h(theme::scaled_px(52.))
                    .flex()
                    .border_b_1()
                    .border_color(theme::line())
                    .child(self.head(Column::Name, "Name", None, None, cx))
                    .child(self.head(Column::Cpu, "Processor", Some(wide()), Some(format!("{:.0}%", s.cpu)), cx))
                    .child(self.head(Column::Memory, "Memory", Some(wide()), Some(format!("{memory}%")), cx))
                    .child(self.head(Column::Disk, "Disk", Some(wide()), Some(per_second(s.disk)), cx)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        uniform_list(
                            "programs",
                            count,
                            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                                let lines = this.lines();
                                range.filter_map(|i| lines.get(i).map(|l| this.line(l, cx))).collect::<Vec<_>>()
                            }),
                        )
                        .size_full()
                        .py(theme::s_4())
                        .track_scroll(&self.list),
                    )
                    .child(scrollbar(self.list.0.borrow().base_handle.clone(), self.list_drag.clone()))
                    .when(self.ready && count == 0, |d| d.child(empty("No program has that name"))),
            )
            .child(
                div()
                    .flex_none()
                    .h(theme::scaled_px(48.))
                    .px(theme::s_12())
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .border_t_1()
                    .border_color(theme::line())
                    .child(div().flex_1().min_w_0().truncate().text_color(theme::text_subtle()).child(
                        self.note.clone().unwrap_or_else(|| format!("{} programs, {} processes", self.groups.len(), s.procs.len()).into()),
                    ))
                    .child(Button::new("show", "Open file location").variant(ButtonVariant::Subtle).disabled(show.is_none()).on_click(
                        move |_, _, _| {
                            if let Some(path) = &show {
                                system::show_file(path);
                            }
                        },
                    ))
                    .child(Button::new("end", "End task").variant(ButtonVariant::Primary).disabled(!picked).on_click(cx.listener(|this, _, _, cx| this.end_picked(cx)))),
            )
    }

    fn line(&self, line: &Line, cx: &Context<Self>) -> AnyElement {
        let (group, process) = match *line {
            Line::Group(g) => (&self.groups[g], None),
            Line::Process(g, p) => (&self.groups[g], Some(&self.groups[g].procs[p])),
        };
        let name = group.name.clone();
        let pid = process.map(|p| p.pid);
        let many = process.is_none() && group.procs.len() > 1;
        let open = many && self.open.contains(&group.name);
        let on = self.picked.as_ref().is_some_and(|(n, p)| *n == name && *p == pid);
        let (cpu, memory, disk) = process.map_or((group.cpu, group.memory, group.disk), |p| (p.cpu, p.memory, p.disk));
        let label: SharedString = match process {
            Some(p) => format!("Process {}", p.pid).into(),
            None if many => format!("{name} ({})", group.procs.len()).into(),
            None => name.clone().into(),
        };
        let toggle = name.clone();
        let pick = (name.clone(), pid);
        let share = memory as f32 / self.sample.memory_total.max(1) as f32;
        let row = div()
            .id(SharedString::from(format!("{name}/{}", pid.unwrap_or(0))))
            .w_full()
            .h(theme::h_row())
            .flex()
            .items_center()
            .rounded(theme::r_row())
            .when(on, |d| d.bg(theme::list_selection(true)))
            .when(!on, |d| d.hover(|s| s.bg(theme::wash())))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.picked = Some(pick.clone());
                this.note = None;
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pl(if process.is_some() { theme::scaled_px(52.) } else { theme::s_4() })
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .when(process.is_none(), |d| {
                        d.child(if many {
                            IconButton::new("open", Icon::ChevronRight, if open { "Close" } else { "Open" })
                                .size(IconButtonSize::Small)
                                .turn(if open { std::f32::consts::FRAC_PI_2 } else { 0. })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if !this.open.remove(&toggle) {
                                        this.open.insert(toggle.clone());
                                    }
                                    cx.stop_propagation();
                                    cx.notify();
                                }))
                                .into_any_element()
                        } else {
                            div().w(theme::s_20()).flex_none().into_any_element()
                        })
                        .child(match group.procs.iter().find_map(|p| self.icons.get(p.exe.as_ref()?)?.clone()) {
                            Some(image) => img(image).size(theme::icon()).flex_none().into_any_element(),
                            None => glyph(Icon::Window).text_color(theme::text_subtle()).into_any_element(),
                        })
                    })
                    .child(div().min_w_0().truncate().when(process.is_some(), |d| d.text_color(theme::text_muted())).child(label)),
            )
            .child(cell(format!("{cpu:.1}%"), heat(cpu / 50.)))
            .child(cell(bytes(memory), heat(share * 4.)))
            .child(cell(per_second(disk), heat(disk as f32 / 50e6)));
        div().w_full().pl(theme::s_4()).child(row).into_any_element()
    }

    // ---- Performance ----

    fn performance(&self) -> impl IntoElement {
        let s = &self.sample;
        let part = |n: u64, of: u64| n as f32 / of.max(1) as f32;
        div()
            .id("performance")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(theme::s_16())
            .flex()
            .flex_col()
            .gap(theme::s_12())
            .child(graph("Processor", format!("{:.0}%", s.cpu), format!("{} · {} cores, {} threads · {:.1} GHz · on for {}", s.cpu_name, s.cores, s.threads, s.mhz as f64 / 1000., sample::uptime(s.uptime)), vec![(self.cpu.scaled(Some(100.)), theme::signal())], 150.))
            .child(graph("Memory", format!("{} of {}", bytes(s.memory_used), bytes(s.memory_total)), format!("{:.0}% in use", part(s.memory_used, s.memory_total) * 100.), vec![(self.memory.scaled(Some(1.)), theme::diff_unique())], 110.))
            .child(
                div()
                    .flex()
                    .gap(theme::s_12())
                    .child(graph("Disk", per_second(s.disk), "Read and written by all programs".into(), vec![(self.disk.scaled(None), theme::synced())], 90.).flex_1())
                    .child(graph("Network", format!("↓ {}", per_second(s.down)), format!("↑ {}", per_second(s.up)), vec![(self.down.scaled(None), theme::diff_changed()), (self.up.scaled(None), theme::text_subtle())], 90.).flex_1()),
            )
            .child(card().gap(theme::s_12()).child(theme::type_card_heading(div()).child("Drives")).children(s.drives.iter().map(|(name, used, total)| {
                let share = part(*used, *total);
                div()
                    .flex()
                    .items_center()
                    .gap(theme::s_12())
                    .child(div().w(theme::scaled_px(48.)).flex_none().child(name.clone()))
                    .child(div().flex_1().h(theme::s_6()).rounded_full().bg(theme::wash_strong()).child(div().h_full().rounded_full().w(relative(share)).bg(theme::usage_fill(share))))
                    .child(div().flex_none().text_color(theme::text_muted()).child(format!("{} free of {}", bytes(total.saturating_sub(*used)), bytes(*total))))
            })))
    }

    // ---- Startup ----

    fn startup(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("startup")
            .size_full()
            .overflow_y_scroll()
            .p(theme::s_16())
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .child(theme::type_page_title(div()).child("Programs that start with Windows"))
            .child(div().text_color(theme::text_muted()).pb(theme::s_8()).child("Turn off what you don't need: Windows starts sooner and less runs in the background."))
            .when(self.startup.is_empty(), |d| d.child(div().text_color(theme::text_subtle()).child("Nothing starts by itself")))
            .children(self.startup.iter().enumerate().map(|(i, item)| {
                card()
                    .flex_row()
                    .items_center()
                    .gap(theme::s_16())
                    .child(
                        div().flex_1().min_w_0().child(div().truncate().child(item.name.clone())).child(theme::type_detail(div()).truncate().text_color(theme::text_subtle()).child(item.command.clone())),
                    )
                    .child(Switch::new(("startup", i), item.on).label(item.name.clone()).on_toggle({
                        let view = cx.entity();
                        move |on, _, cx| {
                            view.update(cx, |this, cx| {
                                if this.startup.get(i).is_some_and(|item| system::set_startup(item, on)) {
                                    this.startup = system::startup();
                                }
                                cx.notify();
                            });
                        }
                    }))
            }))
    }
}

impl Render for Monitor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let nav = [
            ("programs", Icon::Window, "Programs", Page::Programs),
            ("performance", Icon::Bolt, "Performance", Page::Performance),
            ("startup", Icon::Power, "Startup", Page::Startup),
        ]
        .map(|(id, icon, label, page)| {
            nav_item(id, icon, label, self.page == page, cx.listener(move |this, _, _, cx| this.go(page, cx))).into_any_element()
        })
        .into_iter()
        // Services, graphics card, clean-up: the older window has more tools than this one yet.
        .chain([
            div().flex_1().into_any_element(),
            nav_item("more", Icon::More, "More tools", false, |_, _, _| system::more_tools()).into_any_element(),
        ]);
        let page = match self.page {
            Page::Programs => self.programs(cx).into_any_element(),
            Page::Performance => self.performance().into_any_element(),
            Page::Startup => self.startup(cx).into_any_element(),
        };
        root()
            .child(title_bar(crate::TITLE, self.search_box(window, cx), window))
            .child(pages(nav, page))
    }
}

/// A program's icon as GPUI draws it (BGRA).
fn picture(exe: &std::path::Path) -> Option<Arc<RenderImage>> {
    let (width, height, rgba) = system::icon(exe)?;
    let mut pixels = image::RgbaImage::from_raw(width, height, rgba)?;
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// The width of a number's column.
fn wide() -> Pixels {
    theme::scaled_px(112.)
}

fn cell(text: String, heat: Rgba) -> impl IntoElement {
    div().flex_none().w(wide()).h_full().px(theme::s_12()).flex().items_center().justify_end().bg(heat).child(text)
}

/// Behind a number, stronger the more of the computer it takes.
fn heat(share: f32) -> Rgba {
    let mut color = theme::signal();
    color.a = if share < 0.02 { 0. } else { 0.04 + 0.30 * share.clamp(0., 1.) };
    color
}

fn empty(text: &'static str) -> impl IntoElement {
    div().absolute().inset_0().flex().items_center().justify_center().text_color(theme::text_subtle()).child(text)
}

fn card() -> gpui::Div {
    div().flex_none().p(theme::s_16()).flex().flex_col().rounded(theme::r_8()).border_1().border_color(theme::line()).bg(theme::card())
}

fn graph(title: &'static str, value: String, detail: String, lines: Vec<(Vec<f32>, Rgba)>, high: f32) -> gpui::Div {
    card()
        .min_w_0()
        .gap(theme::s_8())
        .child(div().flex().items_center().child(theme::type_card_heading(div()).flex_1().child(title)).child(figure(value)))
        .child(theme::type_detail(div()).truncate().text_color(theme::text_subtle()).child(detail))
        .child(
            canvas(|_, _, _| (), move |b, (), window, _| {
                let step = b.size.width / (sample::POINTS - 1) as f32;
                for quarter in 0..=4 {
                    let y = b.top() + b.size.height * (quarter as f32 / 4.);
                    window.paint_quad(gpui::fill(gpui::Bounds::new(point(b.left(), y), gpui::size(b.size.width, px(1.))), theme::line()));
                }
                for (values, color) in &lines {
                    if values.len() < 2 {
                        continue;
                    }
                    let left = b.right() - step * (values.len() - 1) as f32;
                    let at = |i: usize| point(left + step * i as f32, b.bottom() - b.size.height * values[i]);
                    let (mut area, mut line) = (PathBuilder::fill(), PathBuilder::stroke(px(1.75)));
                    area.move_to(point(left, b.bottom()));
                    line.move_to(at(0));
                    for i in 0..values.len() {
                        area.line_to(at(i));
                        line.line_to(at(i));
                    }
                    area.line_to(point(b.right(), b.bottom()));
                    area.close();
                    let mut soft = *color;
                    soft.a = 0.16;
                    if let Ok(path) = area.build() {
                        window.paint_path(path, soft);
                    }
                    if let Ok(path) = line.build() {
                        window.paint_path(path, *color);
                    }
                }
            })
            .w_full()
            .h(theme::scaled_px(high)),
        )
}
