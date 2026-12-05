use gpui::{
    Context, Div, ElementId, FontWeight, KeyDownEvent, ListHorizontalSizingBehavior, SharedString,
    Stateful, Window, div, prelude::*, px, rgb, uniform_list,
};

use crate::app::{Comparison, Viewer};

const BACKGROUND: u32 = 0x0d1117;
const SIDEBAR: u32 = 0x010409;
const SURFACE: u32 = 0x151b23;
const BORDER: u32 = 0x30363d;
const TEXT: u32 = 0xe6edf3;
const MUTED: u32 = 0x9198a1;
const BLUE: u32 = 0x79c0ff;
const GREEN: u32 = 0x7ee787;
const RED: u32 = 0xffa198;
const GREEN_BG: u32 = 0x12261c;
const RED_BG: u32 = 0x301b21;
const MONO: &str = "DejaVu Sans Mono";

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_width = if window.viewport_size().width < px(850.) {
            214.
        } else {
            258.
        };
        div()
            .id("gitter")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "tab"
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.alt
                    && !event.keystroke.modifiers.platform
                {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev();
                    } else {
                        window.focus_next();
                    }
                    cx.stop_propagation();
                }
            }))
            .size_full()
            .flex()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .font_family("Inter")
            .text_size(px(13.))
            .child(self.sidebar(sidebar_width, cx))
            .child(self.workspace(cx))
    }
}

impl Viewer {
    fn sidebar(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let name = self
            .directory
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Repository");
        let mut sidebar = column()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .h(px(52.))
                    .flex()
                    .items_center()
                    .px_4()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(16.))
                    .child("Gitter"),
            )
            .child(
                column()
                    .px_3()
                    .gap_1()
                    .child(
                        nav("changes", "Changes", !self.history)
                            .on_click(cx.listener(|view, _, _, cx| view.show_history(false, cx))),
                    )
                    .child(
                        nav("history", "History", self.history)
                            .on_click(cx.listener(|view, _, _, cx| view.show_history(true, cx))),
                    ),
            )
            .child(
                div()
                    .px_4()
                    .pt_5()
                    .pb_2()
                    .truncate()
                    .text_color(rgb(MUTED))
                    .child(name.to_owned()),
            );

        if self.history && !self.commits.is_empty() {
            let history = uniform_list(
                "commits",
                self.commits.len(),
                cx.processor(|view, range: std::ops::Range<usize>, _, cx| {
                    let mut rows = Vec::new();
                    for index in range {
                        let commit = &view.commits[index];
                        let label = if commit.title.is_empty() {
                            "(No commit message)"
                        } else {
                            &commit.title
                        };
                        let row = nav(
                            ElementId::from(("commit", index)),
                            label.to_owned(),
                            view.commit == Some(index),
                        )
                        .h(px(44.))
                        .items_start()
                        .flex_col()
                        .justify_center()
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_family(MONO)
                                .text_color(rgb(MUTED))
                                .child(commit.id.chars().take(8).collect::<String>()),
                        )
                        .on_click(cx.listener(move |view, _, _, cx| view.select_commit(index, cx)));
                        rows.push(row);
                    }
                    rows
                }),
            )
            .track_scroll(self.commit_scroll.clone())
            .size_full();
            sidebar = sidebar
                .child(div().h(px(156.)).min_h_0().mx_3().mb_2().child(history))
                .child(div().mx_3().border_t_1().border_color(rgb(BORDER)));
        }

        let files = uniform_list(
            "files",
            self.files.len(),
            cx.processor(|view, range: std::ops::Range<usize>, _, cx| {
                let mut rows = Vec::new();
                for index in range {
                    let file = &view.files[index];
                    let (folder, filename) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
                    let color = match file.status {
                        'A' => GREEN,
                        'D' => RED,
                        _ => BLUE,
                    };
                    let row = control(ElementId::from(("file", index)), view.file == Some(index))
                        .h(px(42.))
                        .gap_2()
                        .w_full()
                        .child(
                            div()
                                .font_family(MONO)
                                .text_size(px(12.))
                                .text_color(rgb(color))
                                .child(file.status.to_string()),
                        )
                        .child(
                            column()
                                .min_w_0()
                                .child(div().truncate().child(filename.to_owned()))
                                .when(!folder.is_empty(), |row| {
                                    row.child(
                                        div()
                                            .truncate()
                                            .text_size(px(11.))
                                            .text_color(rgb(MUTED))
                                            .child(folder.to_owned()),
                                    )
                                }),
                        )
                        .on_click(cx.listener(move |view, _, _, cx| view.select_file(index, cx)));
                    rows.push(row);
                }
                rows
            }),
        )
        .track_scroll(self.file_scroll.clone())
        .size_full();

        let count = format!("{} files", self.files.len());
        sidebar
            .child(div().flex_1().min_h_0().px_3().child(files))
            .child(
                div()
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .px_4()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .text_size(px(12.))
                    .text_color(rgb(MUTED))
                    .child(if self.pending {
                        "Loading…".into()
                    } else {
                        count
                    }),
            )
    }

    fn workspace(&self, cx: &mut Context<Self>) -> Div {
        let mut toolbar = div()
            .h(px(53.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .border_b_1()
            .border_color(rgb(BORDER));

        if self.history {
            let title = self
                .commit
                .and_then(|index| self.commits.get(index))
                .map(|commit| commit.title.clone())
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| "Commit history".into());
            toolbar =
                toolbar
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .when(self.commit_url.is_some(), |bar| {
                        bar.child(action("open-commit", "Open on GitHub", false).on_click(
                            cx.listener(|view, _, _, cx| {
                                if let Some(url) = &view.commit_url {
                                    cx.open_url(url);
                                }
                            }),
                        ))
                    });
        } else {
            for comparison in [
                Comparison::StagedToDisk,
                Comparison::CommittedToStaged,
                Comparison::CommittedToDisk,
            ] {
                toolbar = toolbar.child(
                    action(
                        comparison.label(),
                        comparison.label(),
                        self.comparison == comparison,
                    )
                    .on_click(
                        cx.listener(move |view, _, _, cx| view.set_comparison(comparison, cx)),
                    ),
                );
            }
            toolbar = toolbar.child(div().flex_1());
        }

        toolbar = toolbar
            .child(
                action("refresh", "Refresh", false)
                    .on_click(cx.listener(|view, _, _, cx| view.refresh(cx))),
            )
            .child(
                action("open", "Open folder", false)
                    .on_click(cx.listener(|view, _, _, cx| view.open_folder(cx))),
            );

        column()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(toolbar)
            .child(div().flex_1().min_h_0().p_4().child(self.diff_panel(cx)))
    }

    fn diff_panel(&self, cx: &mut Context<Self>) -> Div {
        let panel = column()
            .size_full()
            .overflow_hidden()
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_lg();

        if let Some(error) = &self.error {
            return panel.child(message(format!("Could not read changes\n{error}"), RED));
        }
        if self.pending {
            return panel.child(message("Reading repository…", MUTED));
        }
        let Some(file) = self.file.and_then(|index| self.files.get(index)) else {
            let text = if self.history && self.commits.is_empty() {
                "No commits yet"
            } else {
                "No changes to show"
            };
            return panel.child(message(text, MUTED));
        };

        let added = self.lines.iter().filter(|line| line.sign == '+').count();
        let removed = self.lines.len() - added;
        let header = div()
            .h(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .bg(rgb(SURFACE))
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(MONO)
                    .child(file.path.clone()),
            )
            .child(div().text_color(rgb(GREEN)).child(format!("+{added}")))
            .child(div().text_color(rgb(RED)).child(format!("−{removed}")));

        let panel = panel.child(header);
        if self.lines.is_empty() {
            let label = if gitter::diff::text_versions(&file.old, &file.new).is_none() {
                "Line diff unavailable for binary or non-UTF-8 files"
            } else {
                "No text changes"
            };
            return panel.child(message(label, MUTED));
        }

        let widest_line = self
            .lines
            .iter()
            .enumerate()
            .max_by_key(|(_, line)| line.text.len())
            .map(|(index, _)| index);
        let lines = uniform_list(
            "diff-lines",
            self.lines.len(),
            cx.processor(|view, range: std::ops::Range<usize>, _, _| {
                let mut rows = Vec::new();
                for index in range {
                    let line = &view.lines[index];
                    let (background, tint) = if line.sign == '+' {
                        (GREEN_BG, GREEN)
                    } else {
                        (RED_BG, RED)
                    };
                    rows.push(
                        div()
                            .w_full()
                            .h(px(23.))
                            .flex()
                            .items_center()
                            .bg(rgb(background))
                            .font_family(MONO)
                            .text_size(px(12.))
                            .line_height(px(23.))
                            .child(
                                div()
                                    .w(px(52.))
                                    .flex_shrink_0()
                                    .pr_3()
                                    .text_right()
                                    .text_color(rgb(MUTED))
                                    .child(line.number.to_string()),
                            )
                            .child(
                                div()
                                    .w(px(22.))
                                    .flex_shrink_0()
                                    .text_color(rgb(tint))
                                    .child(line.sign.to_string()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .whitespace_nowrap()
                                    .child(line.text.clone()),
                            ),
                    );
                }
                rows
            }),
        )
        .with_width_from_item(widest_line)
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(self.diff_scroll.clone())
        .size_full();

        panel.child(div().flex_1().min_h_0().child(lines))
    }
}

fn column() -> Div {
    div().flex().flex_col()
}

fn message(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .text_center()
        .text_color(rgb(color))
        .child(text.into())
}

fn control(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    let background = if selected { SURFACE } else { SIDEBAR };
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .px_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(background))
        .bg(rgb(background))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(SURFACE)))
        .focus(|style| style.border_color(rgb(BLUE)))
}

fn nav(id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    control(id, selected)
        .w_full()
        .h(px(32.))
        .child(div().w_full().truncate().child(label.into()))
}

fn action(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    control(id, selected)
        .h(px(30.))
        .flex_shrink_0()
        .bg(rgb(if selected { SURFACE } else { BACKGROUND }))
        .border_color(rgb(if selected { BORDER } else { BACKGROUND }))
        .text_color(rgb(if selected { TEXT } else { MUTED }))
        .whitespace_nowrap()
        .child(label)
}
