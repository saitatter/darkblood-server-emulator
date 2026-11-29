"""News & Patches tabs for DarkBloodLauncher (extracted from launcher.py)."""
import tkinter as tk

from darkblood.core import options
from launcher_app.theme import (
    ACCENT, BG_CARD, BG_CARD_ALT, BG_DARK, BG_INPUT, BORDER, GOLD,
    LINK_BLUE, TEXT_DIM, TEXT_MAIN, TEXT_MUTED,
)
from launcher_app.widgets import ScrollFrame


class PagesTabMixin:
    """Mixin implementing the News/Server tab and Modular Patches tab."""

    def _build_news_page(self):
        # Two-column Bifrost layout: Left = News/Commits feed, Right = Server & Account panel
        left_card = tk.Frame(self.news_page, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        left_card.pack(side='left', fill='both', expand=True, padx=(0, 12))

        news_hdr = tk.Frame(left_card, bg=BG_CARD_ALT, height=38)
        news_hdr.pack(fill='x')
        news_hdr.pack_propagate(False)
        tk.Label(news_hdr, text='RELEASE CHANGELOG', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Segoe UI', 9, 'bold')).pack(side='left', padx=12)
        self.news_source_lbl = tk.Label(news_hdr, text='', bg=BG_CARD_ALT, fg=TEXT_MUTED,
                                        font=('Segoe UI', 8))
        self.news_source_lbl.pack(side='left', padx=(4, 0))
        self._make_btn(
            news_hdr, 'Refresh', self._refresh_commits,
            bg=BG_CARD, hover=BORDER, fg=TEXT_DIM, font=('Segoe UI', 8, 'bold'), padx=8, pady=2,
        ).pack(side='right', padx=(4, 8), pady=6)
        self.update_btn = self._make_btn(
            news_hdr, 'Check Updates', self._on_update_click,
            bg=BG_CARD, hover=BORDER, fg=TEXT_DIM, font=('Segoe UI', 8, 'bold'), padx=8, pady=2,
        )
        self.update_btn.pack(side='right', padx=(4, 0), pady=6)
        self._update_status = None

        self.news_scroll = ScrollFrame(left_card, bg=BG_CARD)
        self.news_scroll.pack(fill='both', expand=True, padx=4, pady=(4, 0))

        tk.Frame(left_card, bg=BORDER, height=1).pack(fill='x')
        self.news_pager = tk.Frame(left_card, bg=BG_CARD_ALT, height=34)
        self.news_pager.pack(fill='x')
        self.news_pager.pack_propagate(False)
        self._all_commits = []
        self._commits_page = 1
        self._commits_page_size = 15

        # Right panel: Server Connection + Account + Active Patches summary
        right_col = tk.Frame(self.news_page, bg=BG_DARK, width=320)
        right_col.pack(side='right', fill='y')
        right_col.pack_propagate(False)

        # Server card
        srv_card = tk.Frame(right_col, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        srv_card.pack(fill='x', pady=(0, 12))

        srv_hdr = tk.Frame(srv_card, bg=BG_CARD_ALT, height=34)
        srv_hdr.pack(fill='x')
        srv_hdr.pack_propagate(False)
        tk.Label(srv_hdr, text='SERVER CONNECTION', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Segoe UI', 9, 'bold')).pack(side='left', padx=12)

        srv_body = tk.Frame(srv_card, bg=BG_CARD, padx=12, pady=10)
        srv_body.pack(fill='x')

        self.host_var = tk.StringVar()
        self.port_var = tk.StringVar()
        self.relay_port_var = tk.StringVar()
        self.account_var = tk.StringVar()
        self.clients_var = tk.IntVar(value=1)

        tk.Label(srv_body, text='Server IP / Host', bg=BG_CARD, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).grid(row=0, column=0, columnspan=2, sticky='w')
        self._make_entry(srv_body, self.host_var, width=28).grid(
            row=1, column=0, columnspan=2, sticky='ew', ipady=4, pady=(2, 8))

        tk.Label(srv_body, text='Game Port', bg=BG_CARD, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).grid(row=2, column=0, sticky='w')
        tk.Label(srv_body, text='Relay Port', bg=BG_CARD, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).grid(row=2, column=1, sticky='w', padx=(8, 0))
        self._make_entry(srv_body, self.port_var, width=12).grid(
            row=3, column=0, sticky='ew', ipady=4, pady=(2, 8))
        self._make_entry(srv_body, self.relay_port_var, width=12).grid(
            row=3, column=1, sticky='ew', ipady=4, padx=(8, 0), pady=(2, 8))

        tk.Label(srv_body, text='Account Name', bg=BG_CARD, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).grid(row=4, column=0, sticky='w')
        tk.Label(srv_body, text='Clients (1-4)', bg=BG_CARD, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).grid(row=4, column=1, sticky='w', padx=(8, 0))
        self._make_entry(srv_body, self.account_var, width=16).grid(
            row=5, column=0, sticky='ew', ipady=4, pady=(2, 10))
        spin = tk.Spinbox(
            srv_body, from_=1, to=4, textvariable=self.clients_var, width=6,
            bg=BG_INPUT, fg=TEXT_MAIN, buttonbackground=BG_CARD_ALT,
            insertbackground=TEXT_MAIN, relief='flat', bd=0,
            highlightthickness=1, highlightbackground=BORDER, highlightcolor=ACCENT,
            font=('Segoe UI', 9),
        )
        spin.grid(row=5, column=1, sticky='ew', ipady=4, padx=(8, 0), pady=(2, 10))

        btn_row = tk.Frame(srv_body, bg=BG_CARD)
        btn_row.grid(row=6, column=0, columnspan=2, sticky='ew')
        self._make_btn(btn_row, 'Test Server', self._probe_server_async,
                       bg=BG_CARD_ALT, hover=BORDER, font=('Segoe UI', 8, 'bold'), padx=10, pady=5).pack(
            side='left', fill='x', expand=True, padx=(0, 6))
        self.local_srv_btn = self._make_btn(
            btn_row, 'Start Local Server', self._toggle_local_server,
            bg=BG_CARD_ALT, hover=BORDER, font=('Segoe UI', 8, 'bold'), padx=10, pady=5)
        self.local_srv_btn.pack(side='right', fill='x', expand=True)

        self.conn_detail = tk.Label(srv_body, text='', bg=BG_CARD, fg=TEXT_MUTED,
                                    font=('Segoe UI', 8), wraplength=290, justify='left')
        self.conn_detail.grid(row=7, column=0, columnspan=2, sticky='w', pady=(8, 0))

        srv_body.columnconfigure(0, weight=3)
        srv_body.columnconfigure(1, weight=2)

        # Quick Patches summary card
        patch_card = tk.Frame(right_col, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        patch_card.pack(fill='both', expand=True)

        phdr = tk.Frame(patch_card, bg=BG_CARD_ALT, height=34)
        phdr.pack(fill='x')
        phdr.pack_propagate(False)
        tk.Label(phdr, text='PATCHES & HACKS', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Segoe UI', 9, 'bold')).pack(side='left', padx=12)

        pbody = tk.Frame(patch_card, bg=BG_CARD, padx=12, pady=10)
        pbody.pack(fill='both', expand=True)
        self.patch_summary_lbl = tk.Label(
            pbody, text='', bg=BG_CARD, fg=TEXT_MAIN,
            font=('Segoe UI', 9), justify='left', wraplength=290,
        )
        self.patch_summary_lbl.pack(anchor='w', pady=(0, 10))
        self._make_btn(
            pbody, 'Configure Patches & Hacks  →', lambda: self._switch_tab('patches'),
            bg=BG_CARD_ALT, hover=BORDER, fg=LINK_BLUE, font=('Segoe UI', 9, 'bold'), padx=12, pady=6,
        ).pack(fill='x', side='bottom')

    def _build_patches_page(self):
        card = tk.Frame(self.patches_page, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        card.pack(fill='both', expand=True)

        hdr = tk.Frame(card, bg=BG_CARD_ALT, height=40)
        hdr.pack(fill='x')
        hdr.pack_propagate(False)
        tk.Label(hdr, text='MODULAR PATCHES  (CLIENT HOOKS + SERVER OPTIONS)',
                 bg=BG_CARD_ALT, fg=GOLD, font=('Segoe UI', 9, 'bold')).pack(side='left', padx=12)
        self._make_btn(
            hdr, 'Reset Defaults', self._reset_defaults,
            bg=BG_CARD, hover=BORDER, fg=TEXT_DIM, font=('Segoe UI', 8, 'bold'), padx=10, pady=3,
        ).pack(side='right', padx=10, pady=6)

        self.patches_scroll = ScrollFrame(card, bg=BG_CARD)
        self.patches_scroll.pack(fill='both', expand=True, padx=6, pady=6)

        inner = self.patches_scroll.inner
        for cat_id, cat_title in options.CATEGORIES:
            all_keys = list(options.OPTIONS) + list(options.NUMERIC_OPTIONS)
            keys = [k for k in all_keys if options.PATCH_META.get(k, ('', ''))[0] == cat_id]
            if not keys:
                continue
            tk.Label(inner, text=cat_title.upper(), bg=BG_CARD, fg=GOLD,
                     font=('Segoe UI', 8, 'bold')).pack(anchor='w', padx=10, pady=(10, 4))
            for key in keys:
                if key in options.NUMERIC_OPTIONS:
                    self._build_number_row(inner, key)
                    continue
                _, default, label, desc = options.OPTIONS[key]
                _, src_file = options.PATCH_META[key]
                var = tk.BooleanVar(value=default)
                var.trace_add('write', lambda *_: self._update_patch_summary())
                self._patch_vars[key] = var

                row_card = tk.Frame(inner, bg=BG_CARD_ALT, highlightbackground=BORDER, highlightthickness=1)
                row_card.pack(fill='x', padx=8, pady=3)

                top_row = tk.Frame(row_card, bg=BG_CARD_ALT)
                top_row.pack(fill='x', padx=10, pady=(6, 2))
                cb = tk.Checkbutton(
                    top_row, text=label, variable=var,
                    bg=BG_CARD_ALT, fg=TEXT_MAIN, selectcolor=BG_INPUT,
                    activebackground=BG_CARD_ALT, activeforeground=TEXT_MAIN,
                    font=('Segoe UI', 9, 'bold'), cursor='hand2',
                )
                cb.pack(side='left')
                tk.Label(top_row, text=src_file, bg=BG_INPUT, fg=LINK_BLUE,
                         font=('Consolas', 8), padx=6, pady=1).pack(side='right')

                tk.Label(row_card, text=desc, bg=BG_CARD_ALT, fg=TEXT_DIM,
                         font=('Segoe UI', 8), wraplength=820, justify='left').pack(
                    anchor='w', padx=(34, 10), pady=(0, 7))

    def _build_number_row(self, parent, key):
        """A numeric server option row (e.g. a game multiplier) with an entry and presets."""
        _, default, label, desc, lo, hi = options.NUMERIC_OPTIONS[key]
        _, src_file = options.PATCH_META[key]
        var = tk.StringVar(value=f'{default:g}')
        self._number_vars[key] = var

        row_card = tk.Frame(parent, bg=BG_CARD_ALT, highlightbackground=BORDER, highlightthickness=1)
        row_card.pack(fill='x', padx=8, pady=3)
        top_row = tk.Frame(row_card, bg=BG_CARD_ALT)
        top_row.pack(fill='x', padx=10, pady=(6, 2))
        tk.Label(top_row, text=label, bg=BG_CARD_ALT, fg=TEXT_MAIN,
                 font=('Segoe UI', 9, 'bold')).pack(side='left', padx=(24, 10))
        ent = self._make_entry(top_row, var, width=8)
        ent.configure(font=('Consolas', 9), justify='center')
        ent.pack(side='left', ipady=2)

        def normalize(_e=None):
            var.set(f'{options.clamp_number(key, var.get()):g}')

        ent.bind('<FocusOut>', normalize)
        ent.bind('<Return>', normalize)
        for preset in (0.5, 1, 2, 5, 10):
            if lo <= preset <= hi:
                self._make_btn(
                    top_row, f'x{preset:g}', lambda p=preset: var.set(f'{p:g}'),
                    bg=BG_CARD, hover=BORDER, fg=TEXT_DIM, font=('Segoe UI', 7, 'bold'), padx=6, pady=1,
                ).pack(side='left', padx=(6, 0))
        tk.Label(top_row, text=src_file, bg=BG_INPUT, fg=LINK_BLUE,
                 font=('Consolas', 8), padx=6, pady=1).pack(side='right')
        tk.Label(row_card, text=f'{desc}  Range {lo:g}–{hi:g}, default {default:g}.',
                 bg=BG_CARD_ALT, fg=TEXT_DIM, font=('Segoe UI', 8), wraplength=820, justify='left').pack(
            anchor='w', padx=(34, 10), pady=(0, 7))
