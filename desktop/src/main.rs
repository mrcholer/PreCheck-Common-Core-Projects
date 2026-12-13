mod catalog;
mod design;
mod results;
mod runner;
mod workspace;

use catalog::{Checks, PROJECTS, Project};
use design::*;
use eframe::egui::*;
use egui_file_dialog::{DialogState, FileDialog};
use egui_phosphor::regular as ico;
use runner::Run;
use std::{collections::HashMap, path::PathBuf, time::Duration};
use workspace::Workspace;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/precheck.png"))
        .expect("embedded PreCheck icon");
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("precheck")
            .with_icon(icon)
            .with_inner_size([1200., 805.])
            .with_min_inner_size([870., 565.]),
        ..Default::default()
    };
    eframe::run_native(
        "PreCheck — 42 Common Core",
        options,
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

#[derive(Default)]
struct View {
    mode: usize,
    output: bool,
    failures: bool,
    expanded: Option<usize>,
    run: Option<Run>,
}

struct App {
    workspace: Workspace,
    selected: usize,
    views: HashMap<usize, View>,
    active: Option<usize>,
    query: String,
    linked: bool,
    collapsed: [bool; 7],
    dialog: FileDialog,
    picking: usize,
    help: bool,
    read_only: bool,
    notice: Option<String>,
}

impl App {
    fn new() -> Self {
        let (mut workspace, notice) = match Workspace::load() {
            Ok(ws) => (ws, None),
            Err(e) => (
                Workspace::default(),
                Some(format!(
                    "Cannot read workspace. Changes will be temporary. {e}"
                )),
            ),
        };
        let selected = PROJECTS
            .iter()
            .position(|p| p.name == workspace.selected)
            .unwrap_or(0);
        for project in PROJECTS {
            workspace.projects.entry(project.name.into()).or_default();
        }
        Self {
            workspace,
            selected,
            views: HashMap::new(),
            active: None,
            query: String::new(),
            linked: false,
            collapsed: [false; 7],
            dialog: FileDialog::new(),
            picking: selected,
            help: false,
            read_only: notice.is_some(),
            notice,
        }
    }
    fn save(&mut self) {
        if !self.read_only
            && let Err(err) = self.workspace.save()
        {
            self.notice = Some(format!("Could not save progress. {err}"));
        }
    }
    fn select(&mut self, id: usize) {
        self.selected = id;
        self.workspace.selected = PROJECTS[id].name.into();
        self.collapsed[PROJECTS[id].rank as usize] = false;
        self.save();
    }
    fn matches(&self, p: &Project) -> bool {
        (!self.linked || self.workspace.projects[p.name].folder.is_some())
            && p.name
                .to_lowercase()
                .contains(&self.query.trim().to_lowercase())
    }
    fn link(&mut self, id: usize, folder: Option<PathBuf>) {
        if self.active == Some(id) {
            return;
        }
        let entry = self.workspace.projects.get_mut(PROJECTS[id].name).unwrap();
        if entry.folder != folder {
            entry.folder = folder;
            self.views.remove(&id);
            self.save();
        }
    }
    fn browse(&mut self) {
        self.picking = self.selected;
        let mut dialog = FileDialog::new()
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show_devices(false);
        if let Some(folder) = &self.workspace.projects[PROJECTS[self.selected].name].folder {
            dialog = dialog.initial_directory(folder.clone());
        }
        dialog.pick_directory();
        self.dialog = dialog;
    }
    fn run(&mut self) {
        if self.active.is_some() {
            return;
        }
        let id = self.selected;
        let project = &PROJECTS[id];
        let Some(profile) = project.checks.profile() else {
            return;
        };
        let Some(folder) = self.workspace.projects[project.name].folder.clone() else {
            return;
        };
        if !folder.is_dir() {
            self.notice = Some("Folder unavailable. Open a different project folder.".into());
            return;
        }
        let view = self.views.entry(id).or_default();
        let mode = view.mode;
        *view = View {
            mode,
            output: true,
            run: Some(Run::start(profile, folder, project.checks.modes()[mode])),
            ..Default::default()
        };
        self.active = Some(id);
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(id) = self.active else {
            return;
        };
        let view = self.views.get_mut(&id).unwrap();
        let run = view.run.as_mut().unwrap();
        run.poll();
        if let Some(outcome) = &run.outcome {
            view.output = outcome.is_err();
            view.failures = outcome
                .as_ref()
                .is_ok_and(|r| r.results.iter().any(runner::Row::failed));
            view.expanded = None;
            self.active = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(90));
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                run.stop();
                self.notice = Some(
                    "Stopping checks. Close the window again once the runner has stopped.".into(),
                );
            }
        }
    }
    fn top(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let y = r.center().y;
        let p = ui.painter().clone();
        logo(&p, pos2(29., y + 2.));
        strong(&p, pos2(52., y), "PreCheck", 19., TEXT);
        let w = (r.width() * 0.36).clamp(300., 460.);
        let field = Rect::from_center_size(r.center(), vec2(w, 32.));
        p.rect(
            field,
            6,
            BG,
            Stroke::new(1., rgb(0x353c47)),
            StrokeKind::Inside,
        );
        icon(
            &p,
            pos2(field.left() + 18., y),
            ico::MAGNIFYING_GLASS,
            17.,
            MUTED,
        );
        let mut edit = field.shrink2(vec2(35., 5.));
        edit.max.x -= 22.;
        let search = ui.put(
            edit,
            TextEdit::singleline(&mut self.query)
                .hint_text("Search projects")
                .frame(false)
                .desired_width(edit.width()),
        );
        if !self.help
            && self.dialog.state() != &DialogState::Open
            && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K))
        {
            search.request_focus();
        }
        if self.query.is_empty() {
            let key = area(field.right() - 54., y - 10., 46., 20.);
            p.rect_filled(key, 4, HOVER);
            p.text(
                key.center(),
                Align2::CENTER_CENTER,
                "Ctrl K",
                FontId::proportional(11.5),
                MUTED,
            );
        } else if icon_button(
            ui,
            pos2(field.right() - 17., y),
            ico::X,
            "Clear search",
            false,
        ) || (search.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)))
        {
            self.query.clear();
        }
        if search.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && let Some(id) = PROJECTS.iter().position(|p| self.matches(p))
        {
            self.select(id);
            self.query.clear();
        }
        icon(&p, pos2(r.right() - 186., y), ico::GRADUATION_CAP, 20., SUB);
        strong(&p, pos2(r.right() - 168., y), "42 Common Core", 13., SUB);
        line(
            &p,
            pos2(r.right() - 55., y - 10.),
            pos2(r.right() - 55., y + 10.),
        );
        if icon_button(ui, pos2(r.right() - 28., y), ico::QUESTION, "Help", false) {
            self.help = true;
        }
        line(&p, r.left_bottom(), r.right_bottom());
    }
    fn explorer(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let header = row(ui, 54.);
        let y = header.center().y;
        strong(&p, pos2(20., y), "PROJECTS", 12., SUB);
        if icon_button(
            ui,
            pos2(r.right() - 60., y),
            ico::FUNNEL,
            "Show linked folders only",
            self.linked,
        ) {
            self.linked = !self.linked;
        }
        let expand = self.collapsed.iter().all(|v| *v);
        if icon_button(
            ui,
            pos2(r.right() - 28., y),
            if expand {
                ico::ARROWS_OUT_LINE_VERTICAL
            } else {
                ico::ARROWS_IN_LINE_VERTICAL
            },
            if expand { "Expand all" } else { "Collapse all" },
            false,
        ) {
            self.collapsed.fill(!expand);
            self.query.clear();
        }
        ScrollArea::vertical()
            .id_salt("explorer")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut any = false;
                for rank in 0..=6 {
                    let items: Vec<_> = PROJECTS
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.rank as usize == rank && self.matches(p))
                        .collect();
                    if items.is_empty() {
                        continue;
                    }
                    any = true;
                    let h = row(ui, 33.).shrink2(vec2(9., 1.));
                    let res = click(ui, h);
                    if res.clicked() {
                        self.collapsed[rank] = !self.collapsed[rank];
                    }
                    let open = !self.collapsed[rank] || !self.query.is_empty();
                    let p = ui.painter().clone();
                    if res.hovered() {
                        p.rect_filled(h, 4, HOVER);
                    }
                    let at = |x| pos2(x, h.center().y);
                    icon(&p, at(25.), caret(open), 14., MUTED);
                    strong(&p, at(41.), &format!("Rank {rank:02}"), 13., MUTED);
                    if !open {
                        continue;
                    }
                    for (id, project) in items {
                        let item = row(ui, 35.).shrink2(vec2(9., 1.));
                        let res = click(ui, item);
                        let selected = self.selected == id;
                        if selected {
                            p.rect_filled(item, 5, rgb(0x1c3937));
                        } else if res.hovered() {
                            p.rect_filled(item, 5, HOVER);
                        }
                        let at = |x| pos2(x, item.center().y);
                        let c = if selected { MINT } else { SUB };
                        icon(&p, at(48.), project.icon, 18., c);
                        text(
                            &p,
                            at(66.),
                            project.name,
                            14.,
                            if selected { MINT } else { TEXT },
                        );
                        let entry = &self.workspace.projects[project.name];
                        let end = at(r.right() - 27.);
                        if self.active == Some(id) {
                            icon(&p, end, ico::TIMER, 16., GOLD);
                        } else if entry.completed {
                            icon(&p, end, ico::CHECK_CIRCLE, 16., MINT);
                        } else if entry.folder.is_some() {
                            icon(&p, end, ico::FOLDER_OPEN, 16., BLUE);
                        }
                        if res.clicked() {
                            self.select(id);
                        }
                    }
                    ui.add_space(7.);
                }
                if !any {
                    let msg = if self.linked {
                        "No linked projects match."
                    } else {
                        "No matching projects."
                    };
                    let r = row(ui, 40.);
                    text(
                        ui.painter(),
                        r.left_center() + vec2(20., 0.),
                        msg,
                        14.,
                        MUTED,
                    );
                    if button(
                        ui,
                        area(20., r.bottom(), 134., 34.),
                        ico::X,
                        "Clear filters",
                        false,
                    )
                    .clicked()
                    {
                        self.query.clear();
                        self.linked = false;
                    }
                }
            });
        line(&p, r.right_top(), r.right_bottom());
    }
    fn footer(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let y = r.center().y;
        let p = ui.painter().clone();
        line(&p, r.left_top(), r.right_top());
        let (done, linked) = PROJECTS.iter().fold((0, 0), |(done, linked), pr| {
            let entry = &self.workspace.projects[pr.name];
            (
                done + entry.completed as usize,
                linked + entry.folder.is_some() as usize,
            )
        });
        icon(&p, pos2(19., y), ico::CHECK_CIRCLE, 15., MINT);
        text(&p, pos2(33., y), &format!("{done} completed"), 12., SUB);
        icon(&p, pos2(142., y), ico::FOLDER_OPEN, 15., SUB);
        text(&p, pos2(156., y), &format!("{linked} linked"), 12., SUB);
        if let Some(id) = self.active {
            let resp = click(ui, area(248., r.top(), 270., r.height()));
            text(
                &p,
                pos2(263., y),
                &format!("Running {} checks…", PROJECTS[id].name),
                12.,
                MINT,
            );
            if resp.clicked() {
                self.select(id);
            }
        }
        p.circle_filled(pos2(r.right() - 133., y), 3., MINT);
        text(&p, pos2(r.right() - 123., y), "Local workspace", 12., SUB);
    }
    fn project(&mut self, ui: &mut Ui) {
        let id = self.selected;
        let pr = &PROJECTS[id];
        let r = row(ui, 47.);
        let p = ui.painter().clone();
        let x = r.left();
        let y = r.center().y;
        icon(&p, pos2(x + 9., y), ico::FOLDER_OPEN, 17., MUTED);
        text(&p, pos2(x + 26., y), "Projects", 13., MUTED);
        icon(&p, pos2(x + 89., y), ico::CARET_RIGHT, 12., MUTED);
        text(
            &p,
            pos2(x + 103., y),
            &format!("Rank {:02}", pr.rank),
            13.,
            MUTED,
        );
        icon(&p, pos2(x + 168., y), ico::CARET_RIGHT, 12., MUTED);
        text(&p, pos2(x + 182., y), pr.name, 13., TEXT);
        let entry = self.workspace.projects.get_mut(pr.name).unwrap();
        let done = entry.completed;
        let mark = area(r.right() - 135., y - 15., 135., 30.);
        let res =
            click(ui, mark).on_hover_text("Track your own progress separately from check results");
        if res.hovered() {
            p.rect_filled(mark, 5, HOVER);
        }
        let c = if done { MINT } else { SUB };
        icon(
            &p,
            mark.left_center() + vec2(13., 0.),
            if done { ico::CHECK_CIRCLE } else { ico::CIRCLE },
            17.,
            c,
        );
        text(
            &p,
            mark.left_center() + vec2(29., 0.),
            if done { "Completed" } else { "Mark complete" },
            13.,
            c,
        );
        if res.clicked() {
            entry.completed = !done;
            self.save();
        }

        let hero = row(ui, 184.);
        let top = hero.top();
        if hero.width() > 725. {
            artwork(
                &p.with_clip_rect(hero),
                pos2(hero.right() - hero.width().min(990.) * 0.214, top + 90.),
            );
        }
        let folder = self.workspace.projects[pr.name].folder.clone();
        let sample = runner::root().join("examples/broken_libft");
        let demo = folder.as_ref() == Some(&sample);
        let label = strong(&p, pos2(x, top + 35.), pr.name, 35., TEXT);
        let badge = match pr.checks {
            Checks::Libft => "C  ·  v19.3",
            Checks::Printf => "C  ·  v12.1",
            Checks::Manual(_) => "Manual",
        };
        let tag = area(label.right() + 16., top + 24., 77., 24.);
        p.rect(tag, 5, CHROME, Stroke::new(1., LINE), StrokeKind::Inside);
        p.text(
            tag.center(),
            Align2::CENTER_CENTER,
            badge,
            FontId::proportional(12.5),
            SUB,
        );
        text(&p, pos2(x, top + 76.), pr.description, 15., SUB);
        let at = |offset, w| area(x + offset, top + 105., w, 37.);
        let auto = pr.checks.profile().is_some();
        if folder.is_none() {
            if button(ui, at(0., 147.), ico::FOLDER_PLUS, "Open folder", true).clicked() {
                self.browse();
            }
            if matches!(pr.checks, Checks::Libft)
                && button(ui, at(158., 147.), ico::FLASK, "Try example", false)
                    .on_hover_text("Load the included Libft with deliberate bugs")
                    .clicked()
            {
                self.link(id, Some(sample));
            }
        } else if let Some(path) = folder {
            if self.active == Some(id) {
                let run = self.views.get_mut(&id).unwrap().run.as_mut().unwrap();
                if button(
                    ui,
                    at(0., 148.),
                    ico::STOP,
                    if run.stopping {
                        "Stopping…"
                    } else {
                        "Stop checks"
                    },
                    false,
                )
                .clicked()
                {
                    run.stop();
                }
                text(
                    &p,
                    pos2(x + 165., top + 123.),
                    &format!("{:.1} s elapsed", run.duration.as_secs_f32()),
                    14.,
                    SUB,
                );
            } else {
                let offset = if auto {
                    if self.active.is_some() {
                        text(&p,pos2(x,top+123.),"Runner in use",14.,GOLD);
                    } else if button(ui,at(0.,145.),ico::PLAY,"Run checks",true)
                        .on_hover_text("Runs the project's Makefile and code in a temporary copy. Use trusted folders only.").clicked() {
                        self.run();
                    }
                    156.
                } else {
                    0.
                };
                if button(
                    ui,
                    at(offset, 164.),
                    ico::FOLDER_OPEN,
                    "Change folder",
                    false,
                )
                .clicked()
                {
                    self.browse();
                }
                if icon_button(
                    ui,
                    at(offset + 173., 29.).center(),
                    ico::LINK_BREAK,
                    "Unlink folder without deleting files",
                    false,
                ) {
                    self.link(id, None);
                }
            }
            let caption = if demo {
                "Example  /  broken_libft  ·  Deliberate bugs".into()
            } else {
                path.display().to_string()
            };
            let bounds = area(x, top + 149., hero.width().min(475.), 27.);
            let path_painter = p.with_clip_rect(bounds);
            icon(
                &path_painter,
                pos2(x + 7., top + 161.),
                ico::FOLDER,
                14.,
                MUTED,
            );
            text(
                &path_painter,
                pos2(x + 21., top + 161.),
                &caption,
                12.5,
                if demo { GOLD } else { MUTED },
            );
            if click(ui, bounds)
                .on_hover_text(format!("Copy path\n{}", path.display()))
                .clicked()
            {
                ui.ctx().copy_text(path.display().to_string());
            }
        }
        match pr.checks {
            Checks::Manual(tasks) => {
                let entry = self.workspace.projects.get_mut(pr.name).unwrap();
                if results::checklist(ui, tasks, &mut entry.tasks) {
                    self.save();
                }
            }
            _ => results::suites(
                ui,
                id,
                self.views.entry(id).or_default(),
                self.active == Some(id),
            ),
        }
    }

    fn dialogs(&mut self, ctx: &Context) {
        self.dialog.update(ctx);
        if let Some(path) = self.dialog.take_picked() {
            self.link(self.picking, Some(path));
            self.select(self.picking);
        }
        if self.help || self.notice.is_some() {
            let res=Modal::new("help".into()).show(ctx,|ui|{
                ui.set_width(420.);
                ui.add_space(10.);
                ui.heading(if self.notice.is_some(){"Workspace"}else{"PreCheck  /  Quick start"});
                ui.add_space(15.);
                if let Some(msg)=&self.notice {
                    ui.label(msg);
                }else{
                    for msg in ["Search with Ctrl K. Select a project in the classic 42 Common Core list. The filter shows only your linked folders.",
                        "For Libft or ft_printf, open your project root and run checks. To explore Libft without a project, try the bundled broken example.",
                        "Only run trusted projects. PreCheck executes Makefiles and compiled code locally in a temporary copy, without security isolation.",
                        "Other projects have manual study checklists. Mark completion yourself. Folder links and progress persist locally. Run reports last until you close the app."] {
                        ui.label(msg);ui.add_space(12.);
                    }
                }
                ui.add_space(12.);
                if ui.button(" Close ").clicked(){ui.close();}
            });
            if res.should_close() {
                self.help = false;
                self.notice = None;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        TopBottomPanel::top("toolbar")
            .exact_height(56.)
            .frame(Frame::NONE.fill(CHROME))
            .show(ctx, |ui| self.top(ui));
        TopBottomPanel::bottom("status")
            .exact_height(27.)
            .frame(Frame::NONE.fill(CHROME))
            .show(ctx, |ui| self.footer(ui));
        SidePanel::left("explorer")
            .exact_width(244.)
            .resizable(false)
            .frame(Frame::NONE.fill(SIDE))
            .show(ctx, |ui| self.explorer(ui));
        let margin = if ctx.content_rect().width() < 1000. {
            20
        } else {
            34
        };
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(BG)
                    .inner_margin(Margin::symmetric(margin, 0)),
            )
            .show(ctx, |ui| self.project(ui));
        self.dialogs(ctx);
    }
}
