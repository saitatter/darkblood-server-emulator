// SPDX-License-Identifier: AGPL-3.0-only
use super::*;
use emu_launcher_core::options::{OptionKind, active_labels};
use emu_launcher_ui::{ActiveTheme, components::*, shell};

impl Launcher {
    fn tab_button(
        &self,
        t: &Theme,
        tab: Tab,
        id: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        nav_tab(t, id, label, self.tab == tab).on_click(cx.listener(move |view, _, _, cx| {
            view.tab = tab;
            if tab == Tab::Gm {
                view.probe_now(cx);
            }
            cx.notify();
        }))
    }

    fn emblem(&self, t: &Theme) -> AnyElement {
        shell::image_emblem(t, &self.paths.emblem, "DB")
    }

    fn render_header(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let online = self.game_latency.is_some();
        let endpoint = format!("{}:{}", self.settings.host, self.settings.port);
        let (dot, label) = if online {
            (
                t.ok,
                format!("{endpoint}  {}", probe::describe(self.game_latency)),
            )
        } else if self.local_server.is_some() {
            (t.warn, format!("{endpoint}  Starting..."))
        } else {
            (t.err, format!("{endpoint}  Offline"))
        };
        let (badge, color) = match self.client_state {
            ClientState::Missing => ("Client Missing  \u{2022}  Click to Set Up", t.err),
            ClientState::HookMissing => ("Client OK  \u{2022}  Build & Deploy the Hook", t.warn),
            ClientState::HashMismatch => {
                ("Client Hash Mismatch  \u{2022}  Click to Set Up", t.warn)
            }
            ClientState::Ready => ("Client Verified  \u{2022}  Hook Ready", t.ok),
        };
        let detail = div()
            .id("client-badge")
            .cursor_pointer()
            .text_size(px(11.5))
            .text_color(rgb(color))
            .child(badge)
            .on_click(cx.listener(|view, _, _, cx| view.setup_client(cx)));
        let status = shell::header_status(
            t,
            "server-pill",
            dot,
            label,
            cx.listener(|view, _, _, cx| view.probe_now(cx)),
            detail,
        );
        let mut tabs = div()
            .h_full()
            .flex()
            .child(self.tab_button(t, Tab::News, "tab-news", "NEWS & SERVER", cx))
            .child(self.tab_button(t, Tab::Patches, "tab-patches", "PATCHES & HACKS", cx));
        if self.settings.gm_enabled(&self.schema) {
            tabs = tabs.child(self.tab_button(t, Tab::Gm, "tab-gm", "GM COMMANDS", cx));
        }
        shell::header(t, &self.brand, self.emblem(t), tabs, status)
    }

    fn render_footer(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let config = format!("Config: {}", self.paths.display(&self.paths.options_ini));
        let status = if self.message.is_empty() {
            config
        } else {
            format!("{config}  \u{2022}  {}", self.message)
        };
        let mut actions = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                button(t, "export-diag", "Diagnostics").on_click(cx.listener(|view, _, _, cx| {
                    view.export_diagnostics(cx);
                })),
            )
            .child(
                button(t, "save-config", "Save Config").on_click(cx.listener(|view, _, _, cx| {
                    view.save_config(cx);
                })),
            );
        if self.paths.hook_build.is_file() || self.paths.hook_dll.is_file() {
            let label = if self.building {
                "Building..."
            } else {
                "Build & Deploy Hook"
            };
            actions = actions.child(
                button(t, "build-hook", label)
                    .on_click(cx.listener(|view, _, _, cx| view.build_hook(cx))),
            );
        }
        let play = if self.launching {
            "\u{25B6}  LAUNCHING...".to_string()
        } else {
            format!("\u{25B6}  {}", self.brand.play_label)
        };
        actions = actions.child(
            play_button(t, "play", play).on_click(cx.listener(|view, _, _, cx| view.launch(cx))),
        );
        shell::footer(t, status, actions)
    }

    fn changelog(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let total = self.commits.len();
        let total_pages = total.div_ceil(COMMITS_PER_PAGE).max(1);
        let page = self.page.min(total_pages - 1);
        let start = page * COMMITS_PER_PAGE;
        let end = (start + COMMITS_PER_PAGE).min(total);
        let mut list = div()
            .id("changelog-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.changelog_scroll)
            .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(6.));
        if self.commits.is_empty() {
            list = list.child(
                div()
                    .p(px(4.))
                    .text_size(px(12.))
                    .text_color(rgb(t.err))
                    .child("Could not load commits (no Git history next to the launcher)."),
            );
        }
        for commit in &self.commits[start..end] {
            list = list.child(
                list_row(t)
                    .flex_none()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(commit_badge(t, &commit.kind, &commit.scope))
                            .child(div().flex_1())
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(t.text_muted))
                                    .child(commit.date.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(t.link))
                                    .underline()
                                    .child(commit.hash.clone()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(t.text_main))
                            .child(commit.summary.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.text_muted))
                            .child(format!("by {}", commit.author)),
                    ),
            );
        }
        let mut pager = div().flex().items_center().gap(px(4.)).child(
            page_button(t, "page-prev", "\u{2039}", false, page == 0).on_click(cx.listener(
                |view, _, _, cx| {
                    view.page = view.page.saturating_sub(1);
                    view.changelog_scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                },
            )),
        );
        for (slot, entry) in page_window(page, total_pages).into_iter().enumerate() {
            pager = pager.child(match entry {
                Some(target) => page_button(
                    t,
                    ("page", target),
                    (target + 1).to_string(),
                    target == page,
                    false,
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.page = target;
                    view.changelog_scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                })),
                None => page_button(t, ("page-gap", slot), "\u{2026}", false, true),
            });
        }
        pager = pager.child(
            page_button(t, "page-next", "\u{203A}", false, page + 1 >= total_pages).on_click(
                cx.listener(move |view, _, _, cx| {
                    if view.page + 1 < total_pages {
                        view.page += 1;
                        view.changelog_scroll.set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    }
                }),
            ),
        );
        card(t)
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                card_header(t, "RELEASE CHANGELOG")
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(t.text_muted))
                            .child(format!("({}, {total})", self.branch)),
                    )
                    .child(div().flex_1())
                    .child(
                        header_button(
                            t,
                            "check-updates",
                            if self.updating {
                                "Updating...".to_string()
                            } else if let Some(ref rel) = self.available_update {
                                format!("Install {}", rel.tag)
                            } else {
                                "Check Updates".to_string()
                            },
                        )
                        .on_click(cx.listener(|view, _, _, cx| view.check_or_install_update(cx))),
                    )
                    .child(
                        header_button(t, "refresh-changelog", "Refresh")
                            .on_click(cx.listener(|view, _, _, cx| view.refresh_changelog(cx))),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(list)
                    .child(vertical_scrollbar(
                        t,
                        "changelog-scrollbar",
                        self.changelog_scroll.clone(),
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .h(px(36.))
                    .px(px(10.))
                    .bg(rgb(t.bg_card_alt))
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(pager)
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(t.text_muted))
                            .child(format!(
                                "Page {}/{total_pages}  \u{2022}  {total} changes",
                                page + 1
                            )),
                    ),
            )
    }

    fn server_card(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let count = self.settings.clients;
        let clients = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                page_button(t, "clients-dec", "\u{2212}", false, count <= 1).on_click(cx.listener(
                    |view, _, _, cx| {
                        view.settings.clients = view.settings.clients.saturating_sub(1).max(1);
                        cx.notify();
                    },
                )),
            )
            .child(
                value_box(t, count.to_string())
                    .flex_1()
                    .flex()
                    .justify_center(),
            )
            .child(
                page_button(t, "clients-inc", "+", false, count >= 4).on_click(cx.listener(
                    |view, _, _, cx| {
                        view.settings.clients = (view.settings.clients + 1).min(4);
                        cx.notify();
                    },
                )),
            );
        let server_label = if self.local_server.is_some() {
            "Stop Local Server"
        } else {
            "Start Local Server"
        };
        let probe_color = if self.game_latency.is_some() {
            t.ok
        } else {
            t.text_muted
        };
        card(t)
            .flex_none()
            .child(card_header(t, "SERVER CONNECTION"))
            .child(
                card_body()
                    .child(field(t, "Server IP / Host", self.inputs.host.clone()))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(field(t, "Game Port", self.inputs.port.clone()))
                            .child(field(t, "Relay Port", self.inputs.relay_port.clone())),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(field(t, "Account Name", self.inputs.account.clone()))
                            .child(field(t, "Clients (1-4)", clients)),
                    )
                    .child(
                        div()
                            .pt(px(2.))
                            .flex()
                            .gap(px(6.))
                            .child(
                                button(t, "test-server", "Test Server")
                                    .flex_1()
                                    .on_click(cx.listener(|view, _, _, cx| view.probe_now(cx))),
                            )
                            .child(button(t, "toggle-server", server_label).flex_1().on_click(
                                cx.listener(|view, _, _, cx| view.toggle_local_server(cx)),
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(probe_color))
                            .child(self.probe_summary()),
                    ),
            )
    }

    fn patches_card(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let toggles = self
            .schema
            .specs
            .iter()
            .filter(|s| matches!(s.kind, OptionKind::Toggle { .. }))
            .count();
        let enabled = self
            .schema
            .specs
            .iter()
            .filter(|s| {
                matches!(s.kind, OptionKind::Toggle { .. }) && s.is_active(&self.settings.options)
            })
            .count();
        let active = active_labels(&self.schema.specs, &self.settings.options);
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .text_size(px(12.))
            .text_color(rgb(t.text_main));
        for label in active.iter().take(6) {
            list = list.child(div().truncate().child(format!("\u{2022} {label}")));
        }
        if active.len() > 6 {
            list = list.child(format!("\u{2022} +{} more\u{2026}", active.len() - 6));
        }
        card(t)
            .flex_1()
            .min_h_0()
            .child(card_header(t, "PATCHES & HACKS"))
            .child(
                card_body()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_main))
                            .child(format!("{enabled} / {toggles} enabled")),
                    )
                    .child(list)
                    .child(div().flex_1())
                    .child(
                        button(
                            t,
                            "configure-patches",
                            "Configure Patches & Hacks  \u{2192}",
                        )
                        .text_color(rgb(t.link))
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.tab = Tab::Patches;
                            cx.notify();
                        })),
                    ),
            )
    }

    fn render_news(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .child(self.changelog(t, cx))
            .child(
                div()
                    .w(px(320.))
                    .flex_none()
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(self.server_card(t, cx))
                    .child(self.patches_card(t, cx)),
            )
    }
}

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = *cx.theme();
        let page = match self.tab {
            Tab::News => self.render_news(&t, cx).into_any_element(),
            Tab::Patches => self.options.clone().into_any_element(),
            Tab::Gm => self.gm.clone().into_any_element(),
        };
        shell::window_root(&t)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.blur())
            .child(self.render_header(&t, cx))
            .child(shell::accent_rule(&t))
            .child(shell::body().child(page))
            .child(self.render_footer(&t, cx))
    }
}
