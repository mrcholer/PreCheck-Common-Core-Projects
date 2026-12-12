use crate::{View, catalog::*, design::*, runner::Row};
use eframe::egui::*;
use egui_phosphor::regular as ico;

pub fn checklist(ui: &mut Ui, tasks: &[&str], done: &mut Vec<String>) -> bool {
    let header = row(ui, 46.);
    strong(
        ui.painter(),
        header.left_center(),
        "Review checklist",
        16.,
        TEXT,
    );
    let count = tasks
        .iter()
        .filter(|t| done.iter().any(|s| s == **t))
        .count();
    text(
        ui.painter(),
        header.right_center() - vec2(88., 0.),
        &format!("{count} / {} done", tasks.len()),
        13.,
        MUTED,
    );
    line(ui.painter(), header.left_bottom(), header.right_bottom());
    let mut changed = false;
    ScrollArea::vertical().show(ui, |ui| {
        for &task in tasks {
            let r = row(ui, 54.);
            let hit = click(ui, r);
            let p = ui.painter();
            if hit.hovered() {
                p.rect_filled(r, 4, HOVER);
            }
            let checked = done.iter().position(|s| s == task);
            icon(
                p,
                r.left_center() + vec2(15., 0.),
                if checked.is_some() {
                    ico::CHECK_SQUARE
                } else {
                    ico::SQUARE
                },
                21.,
                if checked.is_some() { MINT } else { MUTED },
            );
            text(p, r.left_center() + vec2(39., 0.), task, 14., TEXT);
            line(p, r.left_bottom(), r.right_bottom());
            if hit.clicked() {
                if let Some(idx) = checked {
                    done.remove(idx);
                } else {
                    done.push(task.to_owned());
                }
                changed = true;
            }
        }
        ui.add_space(18.);
        ui.colored_label(
            MUTED,
            "Manual review only. This project has no automated test profile.",
        );
    });
    changed
}

pub(super) fn suites(ui: &mut Ui, id: usize, view: &mut View, running: bool) {
    let project = &PROJECTS[id];
    let modes = project.checks.modes();
    let header = row(ui, 49.);
    let p = ui.painter().clone();
    line(&p, header.left_bottom(), header.right_bottom());
    let x = header.left();
    let y = header.center().y;
    for (offset, w, output, glyph, title) in [
        (0., 120., false, ico::LIST_CHECKS, "Check suites"),
        (146., 84., true, ico::TERMINAL_WINDOW, "Output"),
    ] {
        let rect = area(x + offset, y - 22., w, 44.);
        let res = click(ui, rect);
        if res.clicked() {
            view.output = output;
        }
        let selected = view.output == output;
        let c = if selected {
            MINT
        } else if res.hovered() {
            TEXT
        } else {
            MUTED
        };
        icon(&p, pos2(rect.left() + 10., y), glyph, 19., c);
        strong(&p, pos2(rect.left() + 28., y), title, 14., c);
        if selected {
            p.rect_filled(area(rect.left(), header.bottom() - 2., w, 2.), 1, MINT);
        }
    }
    let right = header.right();
    text(&p, pos2(right - 186., y), "Mode", 13., MUTED);
    ui.new_child(UiBuilder::new().max_rect(area(right - 138., y - 15., 138., 31.)))
        .add_enabled_ui(!running, |ui| {
            ComboBox::from_id_salt("mode")
                .width(138.)
                .selected_text(modes[view.mode].0)
                .show_ui(ui, |ui| {
                    for (i, (label, _)) in modes.iter().enumerate() {
                        ui.selectable_value(&mut view.mode, i, *label);
                    }
                });
        });
    if view.output {
        ui.add_space(14.);
        let r = row(ui, 30.);
        if let Some(run) = &view.run {
            strong(
                &p,
                r.left_center(),
                &format!(
                    "{}   /   {}   /   {:.1} s",
                    project.name,
                    run.mode,
                    run.duration.as_secs_f32()
                ),
                13.,
                SUB,
            );
            if icon_button(
                ui,
                r.right_center() - vec2(16., 0.),
                ico::COPY,
                "Copy log",
                false,
            ) {
                ui.ctx().copy_text(run.log.join("\n"));
            }
            ui.add_space(8.);
            let line_height = 19.;
            ui.spacing_mut().item_spacing.y = 0.;
            ScrollArea::both()
                .id_salt(("output", id))
                .stick_to_bottom(true)
                .show_rows(ui, line_height, run.log.len(), |ui, range| {
                    for i in range {
                        let s = &run.log[i];
                        let c = if s.contains("[PASS]") {
                            MINT
                        } else if s.contains("[WARN]") {
                            GOLD
                        } else if s.starts_with("==") {
                            BLUE
                        } else if [
                            "[FAIL]",
                            "[MISSING]",
                            "[LEAK]",
                            "[TIMEOUT]",
                            "[CRASH]",
                            "[MEMORY]",
                        ]
                        .iter()
                        .any(|st| s.contains(st))
                            || s.starts_with("prtest:")
                        {
                            RED
                        } else {
                            SUB
                        };
                        let galley =
                            ui.painter()
                                .layout_no_wrap(s.clone(), FontId::monospace(13.), c);
                        let (bounds, _) = ui.allocate_exact_size(
                            vec2(galley.size().x, line_height),
                            Sense::hover(),
                        );
                        ui.painter().galley(bounds.min, galley, c);
                    }
                });
        } else {
            text(
                &p,
                r.left_center(),
                "Run checks to see live output here.",
                14.,
                MUTED,
            );
        }
        return;
    }

    let report = view
        .run
        .as_ref()
        .and_then(|r| r.outcome.as_ref())
        .and_then(|out| out.as_ref().ok());
    let suites = match project.checks {
        Checks::Libft => LIBFT,
        _ => PRINTF,
    };
    let mut failures = 0;
    if let Some(run) = &view.run {
        let summary = row(ui, 43.);
        let at = |x| summary.left_center() + vec2(x, 0.);
        if let Some(report) = report {
            let passed = report.results.iter().filter(|r| r.status == "PASS").count();
            failures = report.results.iter().filter(|r| r.failed()).count();
            let warnings = report.results.iter().filter(|r| r.status == "WARN").count();
            strong(&p, at(0.), &format!("{passed} passed"), 13., MINT);
            strong(
                &p,
                at(100.),
                &format!("{failures} failed"),
                13.,
                if failures > 0 { RED } else { SUB },
            );
            text(
                &p,
                at(185.),
                &format!("{warnings} warnings"),
                13.,
                if warnings > 0 { GOLD } else { SUB },
            );
            text(
                &p,
                at(299.),
                &format!("{}  ·  {:.1} s", run.mode, run.duration.as_secs_f32()),
                12.,
                MUTED,
            );
            if failures > 0 {
                let rect = area(right - 116., summary.top() + 6., 116., 31.);
                if click(ui, rect).clicked() {
                    view.failures = !view.failures;
                    view.expanded = None;
                }
                icon(
                    &p,
                    rect.left_center() + vec2(10., 0.),
                    if view.failures {
                        ico::CHECK_SQUARE
                    } else {
                        ico::SQUARE
                    },
                    17.,
                    MINT,
                );
                text(
                    &p,
                    rect.left_center() + vec2(25., 0.),
                    "Failures only",
                    13.,
                    SUB,
                );
            }
        } else {
            text(
                &p,
                at(0.),
                if running {
                    "Running checks… See Output for live progress."
                } else {
                    "Run incomplete. See Output for details."
                },
                14.,
                if running { MINT } else { GOLD },
            );
        }
    }
    ui.add_space(9.);
    let filter = view.failures && failures > 0;
    ScrollArea::vertical()
        .id_salt(("suites", id, filter))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (idx, suite) in suites.iter().enumerate() {
                let rows: Vec<_> = report
                    .iter()
                    .flat_map(|report| report.results.iter())
                    .filter(|r| r.cat == suite.0 && (!filter || r.failed()))
                    .collect();
                if filter && rows.is_empty() {
                    continue;
                }
                if suite.0 == "bonus" && rows.is_empty() && modes[view.mode].1 != "--bonus" {
                    continue;
                }
                let rect = row(ui, 53.);
                let hit = click(ui, rect);
                let p = ui.painter();
                let opened = view.expanded == Some(idx);
                if hit.hovered() || opened {
                    p.rect_filled(rect, 6, CHROME);
                }
                let at = |dx| rect.left_center() + vec2(dx, 0.);
                let col = COLORS[idx];
                p.rect_filled(
                    Rect::from_center_size(at(20.), vec2(32., 32.)),
                    7,
                    col.gamma_multiply(0.13),
                );
                icon(p, at(20.), suite.2, 19., col);
                strong(p, at(52.), suite.1, 14., TEXT);
                if rect.width() > 640. {
                    let preview = if rows.is_empty() {
                        if suite.0 == "project" {
                            "Makefile, headers, symbols".into()
                        } else if suite.0 == "printf" {
                            "Formats, values, return counts".into()
                        } else if suite.0 == "bonus" {
                            "Flags, width, precision".into()
                        } else {
                            format!("{} functions", suite.3.split(',').count())
                        }
                    } else if rows.len() == 1 {
                        "1 case".into()
                    } else {
                        format!("{} cases", rows.len())
                    };
                    text(p, at(rect.width() * 0.48), &preview, 13., MUTED);
                }
                let (status, c) = if rows.iter().any(|r| r.failed()) {
                    ("Failed", RED)
                } else if rows.iter().any(|r| r.status == "WARN") {
                    ("Warning", GOLD)
                } else if rows.iter().any(|r| r.status == "PASS") {
                    ("Passed", MINT)
                } else if rows.is_empty() {
                    ("Not run", MUTED)
                } else {
                    ("Skipped", SUB)
                };
                let sx = rect.width() - 113.;
                if rows.is_empty() {
                    p.circle_stroke(at(sx), 4., Stroke::new(1.3, rgb(0x5d6879)));
                } else {
                    p.circle_filled(at(sx), 4., c);
                }
                text(p, at(sx + 13.), status, 13., c);
                icon(
                    p,
                    rect.right_center() - vec2(16., 0.),
                    caret(opened),
                    15.,
                    MUTED,
                );
                line(p, rect.left_bottom(), rect.right_bottom());
                if hit.clicked() {
                    view.expanded = if opened { None } else { Some(idx) };
                }
                if opened {
                    Frame::NONE
                        .fill(SIDE)
                        .inner_margin(Margin::symmetric(22, 12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if rows.is_empty() {
                                ui.colored_label(SUB, suite.3);
                            }
                            for row in rows {
                                result_row(ui, row);
                            }
                        });
                }
            }
            ui.add_space(18.);
        });
}

fn result_row(ui: &mut Ui, r: &Row) {
    let color = match r.status.as_str() {
        "PASS" => MINT,
        "WARN" => GOLD,
        _ if r.failed() => RED,
        _ => MUTED,
    };
    ui.add_space(6.);
    ui.horizontal_top(|ui| {
        ui.add_sized(
            [74., 20.],
            Label::new(RichText::new(&r.status).monospace().color(color)),
        );
        ui.vertical(|ui| {
            let label = if r.cat == "project" {
                r.name.clone()
            } else {
                format!("{}   /   {}", r.func, r.name)
            };
            ui.label(label);
            for (name, value) in [
                ("Call", &r.call),
                ("Expected", &r.expected),
                ("Actual", &r.actual),
                ("Hint", &r.hint),
            ] {
                if !value.is_empty() {
                    ui.add_space(3.);
                    ui.add(
                        Label::new(
                            RichText::new(format!("{name}: {value}"))
                                .monospace()
                                .color(SUB),
                        )
                        .wrap()
                        .selectable(true),
                    );
                }
            }
        });
    });
    ui.add_space(7.);
}
