// SPDX-License-Identifier: AGPL-3.0-only
//! Dark Blood GM Commands tab: target character dropdown (multi-client), category
//! dropdown, typed parameter specs with value bounds, live validation, and output log.

use crate::gm::RichGmCommand;
use emu_launcher_ui::{
    ActiveTheme, TextInput, TextInputEvent, Theme,
    components::{button, card, card_body, card_header, list_row, play_button},
};
use gpui::{prelude::*, *};
use std::collections::BTreeSet;

pub enum GmTabEvent {
    Send {
        commands: Vec<String>,
        target: Option<String>,
    },
    RefreshTargets,
}

impl EventEmitter<GmTabEvent> for DarkBloodGmTab {}

struct LogLine {
    text: String,
    ok: bool,
}

pub struct DarkBloodGmTab {
    catalog: Vec<RichGmCommand>,
    categories: Vec<String>,
    selected_category: Option<String>,
    category_dropdown_open: bool,
    targets: Vec<String>,
    selected_target: Option<String>,
    target_dropdown_open: bool,
    search: Entity<TextInput>,
    command_input: Entity<TextInput>,
    selected_cmd: Option<usize>,
    validation_error: Option<String>,
    output: Vec<LogLine>,
    _subscriptions: Vec<Subscription>,
}

impl DarkBloodGmTab {
    pub fn new(cx: &mut Context<Self>, catalog: Vec<RichGmCommand>) -> Self {
        let cat_set: BTreeSet<String> = catalog.iter().map(|c| c.category.clone()).collect();
        let categories: Vec<String> = cat_set.into_iter().collect();

        let search = cx.new(|cx| TextInput::new(cx, "").placeholder("Filter commands..."));
        let command_input = cx.new(|cx| {
            TextInput::new(cx, "")
                .placeholder("Type GM command (e.g. %lv 20 or %itemcall IbagU160,1; %ar 50000)")
        });

        let subscriptions = vec![
            cx.subscribe(&search, |_, _, event, cx| {
                if matches!(event, TextInputEvent::Changed) {
                    cx.notify();
                }
            }),
            cx.subscribe(&command_input, |view, input, event, cx| match event {
                TextInputEvent::Changed => {
                    let text = input.read(cx).text().to_string();
                    view.sync_selection_from_input(&text);
                    view.validation_error = view.validate_input(&text).err();
                    cx.notify();
                }
                _ => view.trigger_send(cx),
            }),
        ];

        Self {
            selected_cmd: (!catalog.is_empty()).then_some(0),
            catalog,
            categories,
            selected_category: None,
            category_dropdown_open: false,
            targets: Vec::new(),
            selected_target: None,
            target_dropdown_open: false,
            search,
            command_input,
            validation_error: None,
            output: Vec::new(),
            _subscriptions: subscriptions,
        }
    }

    pub fn set_targets(&mut self, targets: Vec<String>, cx: &mut Context<Self>) {
        if let Some(ref cur) = self.selected_target
            && !targets.contains(cur)
        {
            self.selected_target = None;
        }
        self.targets = targets;
        cx.notify();
    }

    pub fn push_output(&mut self, text: String, ok: bool, cx: &mut Context<Self>) {
        self.output.push(LogLine { text, ok });
        if self.output.len() > 80 {
            self.output.remove(0);
        }
        cx.notify();
    }

    fn sync_selection_from_input(&mut self, text: &str) {
        let first = text
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .trim_start_matches('%')
            .split_whitespace()
            .next()
            .unwrap_or_default();
        if first.is_empty() {
            return;
        }
        let target_name = format!("%{}", first.to_ascii_lowercase());
        if let Some(idx) = self
            .catalog
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(&target_name))
        {
            self.selected_cmd = Some(idx);
        }
    }

    fn validate_input(&self, text: &str) -> Result<Vec<String>, String> {
        let parts: Vec<String> = text
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        if parts.is_empty() {
            return Err("Enter a GM command to send.".into());
        }
        for part in &parts {
            let cmd_name = part
                .trim_start_matches('%')
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let key = format!("%{cmd_name}");
            if let Some(spec) = self
                .catalog
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(&key))
            {
                spec.validate(part)?;
            }
        }
        Ok(parts)
    }

    fn trigger_send(&mut self, cx: &mut Context<Self>) {
        let raw = self.command_input.read(cx).text().to_string();
        match self.validate_input(&raw) {
            Ok(commands) => {
                self.validation_error = None;
                cx.emit(GmTabEvent::Send {
                    commands,
                    target: self.selected_target.clone(),
                });
            }
            Err(err) => {
                self.validation_error = Some(err.clone());
                self.push_output(err, false, cx);
            }
        }
        cx.notify();
    }

    fn filtered_indices(&self, cx: &Context<Self>) -> Vec<usize> {
        let query = self.search.read(cx).text().trim().to_ascii_lowercase();
        self.catalog
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                if let Some(ref cat) = self.selected_category
                    && &c.category != cat
                {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                c.name.to_ascii_lowercase().contains(&query)
                    || c.description.to_ascii_lowercase().contains(&query)
                    || c.raw_params.to_ascii_lowercase().contains(&query)
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn render_target_dropdown(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let current = match (&self.selected_target, self.targets.len()) {
            (Some(name), _) => format!("Target: {name}  \u{25BE}"),
            (None, 0) => "Target: Auto (0 online)  \u{25BE}".into(),
            (None, 1) => format!("Target: Auto ({})  \u{25BE}", self.targets[0]),
            (None, n) => format!("Target: Auto ({n} online — select)  \u{25BE}"),
        };

        let mut wrap = div().relative().flex().items_center().gap(px(6.)).child(
            button(t, "gm-target-dd", current).on_click(cx.listener(|view, _, _, cx| {
                view.target_dropdown_open = !view.target_dropdown_open;
                view.category_dropdown_open = false;
                cx.notify();
            })),
        );

        wrap = wrap.child(
            button(t, "gm-refresh-targets", "Refresh").on_click(cx.listener(|_, _, _, cx| {
                cx.emit(GmTabEvent::RefreshTargets);
            })),
        );

        if self.target_dropdown_open {
            let mut menu = div()
                .id("gm-target-menu")
                .absolute()
                .top(px(34.))
                .left_0()
                .w(px(240.))
                .max_h(px(220.))
                .overflow_y_scroll()
                .bg(rgb(t.bg_card))
                .border_1()
                .border_color(rgb(t.border))
                .rounded(px(t.radius))
                .p(px(4.))
                .flex()
                .flex_col()
                .gap(px(2.));

            menu = menu.child(
                div()
                    .id("gm-target-auto")
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_main))
                    .hover(|s| s.bg(rgb(t.bg_card_alt)))
                    .child("Auto (sole online client)")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.selected_target = None;
                        view.target_dropdown_open = false;
                        cx.notify();
                    })),
            );

            for (idx, name) in self.targets.iter().enumerate() {
                let target_name = name.clone();
                menu = menu.child(
                    div()
                        .id(("gm-target-opt", idx))
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(px(4.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_main))
                        .hover(|s| s.bg(rgb(t.bg_card_alt)))
                        .child(name.clone())
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.selected_target = Some(target_name.clone());
                            view.target_dropdown_open = false;
                            cx.notify();
                        })),
                );
            }
            wrap = wrap.child(menu);
        }
        wrap
    }

    fn render_category_dropdown(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let label = match &self.selected_category {
            Some(cat) => format!("Category: {cat}  \u{25BE}"),
            None => format!("Category: All ({})  \u{25BE}", self.catalog.len()),
        };

        let mut wrap = div()
            .relative()
            .child(
                button(t, "gm-category-dd", label).on_click(cx.listener(|view, _, _, cx| {
                    view.category_dropdown_open = !view.category_dropdown_open;
                    view.target_dropdown_open = false;
                    cx.notify();
                })),
            );

        if self.category_dropdown_open {
            let mut menu = div()
                .id("gm-category-menu")
                .absolute()
                .top(px(34.))
                .left_0()
                .w(px(250.))
                .max_h(px(260.))
                .overflow_y_scroll()
                .bg(rgb(t.bg_card))
                .border_1()
                .border_color(rgb(t.border))
                .rounded(px(t.radius))
                .p(px(4.))
                .flex()
                .flex_col()
                .gap(px(2.));

            menu = menu.child(
                div()
                    .id("gm-cat-all")
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_main))
                    .hover(|s| s.bg(rgb(t.bg_card_alt)))
                    .child("All Categories")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.selected_category = None;
                        view.category_dropdown_open = false;
                        cx.notify();
                    })),
            );

            for (idx, cat) in self.categories.iter().enumerate() {
                let count = self.catalog.iter().filter(|c| &c.category == cat).count();
                let chosen = cat.clone();
                menu = menu.child(
                    div()
                        .id(("gm-cat-opt", idx))
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(px(4.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_main))
                        .hover(|s| s.bg(rgb(t.bg_card_alt)))
                        .child(format!("{cat} ({count})"))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.selected_category = Some(chosen.clone());
                            view.category_dropdown_open = false;
                            cx.notify();
                        })),
                );
            }
            wrap = wrap.child(menu);
        }
        wrap
    }

    fn render_selected_doc(&self, t: &Theme) -> Div {
        let Some(cmd) = self.selected_cmd.and_then(|i| self.catalog.get(i)) else {
            return card(t)
                .child(card_header(t, "COMMAND DETAILS & PARAMETER LIMITS"))
                .child(
                    card_body().child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child("Select a command on the left to view its typed parameters and limits."),
                    ),
                );
        };

        let sep_note = if cmd.params.is_empty() {
            "No parameters"
        } else if cmd.comma_separated {
            "Separator: comma `,` (required by client parser)"
        } else {
            "Separator: space"
        };

        let mut param_pills = div().flex().flex_wrap().gap(px(6.));
        if cmd.params.is_empty() {
            param_pills = param_pills.child(
                div()
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(4.))
                    .bg(rgb(t.bg_card_alt))
                    .text_size(px(11.5))
                    .text_color(rgb(t.text_muted))
                    .child("No arguments"),
            );
        } else {
            for p in &cmd.params {
                let req_tag = if p.required { "required" } else { "optional" };
                let def_tag = p
                    .default_val
                    .as_ref()
                    .map(|d| format!(", default={d}"))
                    .unwrap_or_default();
                let label = format!("{}: {} ({req_tag}{def_tag})", p.name, p.kind.label());
                param_pills = param_pills.child(
                    div()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(4.))
                        .bg(rgb(t.bg_card_alt))
                        .border_1()
                        .border_color(rgb(if p.required { t.accent } else { t.border }))
                        .text_size(px(11.5))
                        .text_color(rgb(t.text_main))
                        .child(label),
                );
            }
        }

        let mut body = card_body()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(t.text_main))
                            .child(cmd.name.clone()),
                    )
                    .child(
                        div()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .bg(rgb(t.bg_card_alt))
                            .text_size(px(11.))
                            .text_color(rgb(t.text_muted))
                            .child(cmd.category.clone()),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_main))
                    .child(cmd.description.clone()),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(t.text_muted))
                    .child(format!(
                        "Syntax: {} {}  \u{2022}  {sep_note}",
                        cmd.name, cmd.raw_params
                    )),
            )
            .child(param_pills);

        if !cmd.example.is_empty() {
            body = body.child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(t.link))
                    .child(format!("Example: {}", cmd.example)),
            );
        }

        if let Some(ref err) = self.validation_error {
            body = body.child(
                div()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(t.err))
                    .child(format!("Validation: {err}")),
            );
        }

        card(t)
            .child(card_header(t, "DOCUMENTED PARAMETERS & LIMITS"))
            .child(body)
    }
}

impl Render for DarkBloodGmTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = *cx.theme();
        let filtered = self.filtered_indices(cx);

        let mut cmd_list = div()
            .id("gm-command-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(6.))
            .flex()
            .flex_col()
            .gap(px(4.));

        for idx in filtered {
            let cmd = &self.catalog[idx];
            let selected = self.selected_cmd == Some(idx);
            let example_or_name = if cmd.example.is_empty() {
                cmd.name.clone()
            } else {
                cmd.example.clone()
            };
            let mut row = list_row(&t)
                .id(("gm-cmd-row", idx))
                .cursor_pointer()
                .flex_none()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(t.text_main))
                                .child(cmd.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(t.text_muted))
                                .child(cmd.raw_params.clone()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(t.text_muted))
                        .child(cmd.description.clone()),
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.selected_cmd = Some(idx);
                    view.validation_error = None;
                    view.command_input.update(cx, |input, cx| {
                        input.set_text(example_or_name.clone(), cx);
                    });
                    cx.notify();
                }));
            if selected {
                row = row.border_color(rgb(t.accent));
            }
            cmd_list = cmd_list.child(row);
        }

        let mut log_box = div()
            .id("gm-output-log")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(4.));
        for entry in self.output.iter().rev() {
            log_box = log_box.child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(if entry.ok { t.ok } else { t.err }))
                    .child(entry.text.clone()),
            );
        }

        let left_panel = card(&t)
            .flex_1()
            .min_h_0()
            .child(card_header(&t, "GM COMMAND CATALOG"))
            .child(
                div()
                    .p(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(self.render_category_dropdown(&t, cx))
                    .child(div().flex_1().child(self.search.clone())),
            )
            .child(cmd_list);

        let right_panel = div()
            .w(px(420.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                card(&t)
                    .child(card_header(&t, "TARGET CLIENT & EXECUTION"))
                    .child(
                        card_body()
                            .gap(px(8.))
                            .child(self.render_target_dropdown(&t, cx))
                            .child(self.command_input.clone())
                            .child(
                                play_button(&t, "gm-send-btn", "\u{25B6}  SEND TO GAME")
                                    .on_click(cx.listener(|view, _, _, cx| view.trigger_send(cx))),
                            ),
                    ),
            )
            .child(self.render_selected_doc(&t))
            .child(
                card(&t)
                    .flex_1()
                    .min_h_0()
                    .child(card_header(&t, "OUTPUT"))
                    .child(log_box),
            );

        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .child(left_panel)
            .child(right_panel)
    }
}
