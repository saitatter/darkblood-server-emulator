"""GM Commands tab, parameter builder, and pinned macro editor for DarkBloodLauncher."""
import re
import threading
import time
import tkinter as tk
from tkinter import ttk

from launcher_app.client_ops import (
    parse_gm_commands_doc,
    query_gm_bridge,
    run_gm_command,
)
from launcher_app.gm_catalogs import (
    clamp_param_value,
    join_command_args,
    load_gm_pins,
    move_item,
    parse_command_params,
    save_gm_pins,
    split_command_args,
    suggest_pin_label,
)
from launcher_app.theme import (
    ACCENT,
    ACCENT_HOVER,
    BG_CARD,
    BG_CARD_ALT,
    BG_INPUT,
    BORDER,
    ERR_RED,
    GOLD,
    LINK_BLUE,
    OK_GREEN,
    TEXT_DIM,
    TEXT_MAIN,
    TEXT_MUTED,
    WARN_AMBER,
)
from launcher_app.widgets import SearchableIdPicker, Tooltip

GM_MACRO_STEP_DELAY = 0.3  # seconds between pinned-macro steps so the client applies each one


class GmTabMixin:
    """GM Commands tab, live parameter bar, and pinned macro editor."""

    def _build_gm_page(self):
        """Build the searchable GM Commands console & live execution tab (visible when gm_mode=1)."""
        self._gm_commands = parse_gm_commands_doc()
        self._gm_pins = load_gm_pins()
        self._gm_players = []
        self._gm_clients = []
        self._gm_target_char_id = None
        self._gm_selected_cmd = None

        card = tk.Frame(self.gm_page, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        card.pack(fill='both', expand=True)

        # Header + Search + Target Player selector
        hdr = tk.Frame(card, bg=BG_CARD_ALT, height=44)
        hdr.pack(fill='x')
        hdr.pack_propagate(False)
        tk.Label(hdr, text='GM COMMANDS', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Segoe UI', 9, 'bold')).pack(side='left', padx=(12, 10))

        self.gm_search_var = tk.StringVar()
        self.gm_search_var.trace_add('write', lambda *_: self._render_gm_list())
        tk.Label(hdr, text='Search:', bg=BG_CARD_ALT, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).pack(side='left', padx=(4, 4))
        search_entry = self._make_entry(hdr, self.gm_search_var, width=24)
        search_entry.pack(side='left', ipady=3, pady=8)

        self.gm_cat_var = tk.StringVar(value='All')
        cats = ['All'] + sorted({c['category'] for c in self._gm_commands})
        cat_menu = tk.OptionMenu(hdr, self.gm_cat_var, *cats, command=lambda *_: self._render_gm_list())
        cat_menu.configure(
            bg=BG_INPUT, fg=TEXT_MAIN, activebackground=BORDER, activeforeground=TEXT_MAIN,
            highlightthickness=1, highlightbackground=BORDER, relief='flat', bd=0,
            font=('Segoe UI', 8), cursor='hand2',
        )
        cat_menu['menu'].configure(bg=BG_CARD_ALT, fg=TEXT_MAIN, activebackground=ACCENT, activeforeground='white')
        cat_menu.pack(side='left', padx=(8, 4), pady=8)

        self._make_btn(
            hdr, 'Refresh Players', self._refresh_gm_players_async,
            bg=BG_CARD, hover=BORDER, fg=TEXT_DIM, font=('Segoe UI', 8, 'bold'), padx=8, pady=3,
        ).pack(side='right', padx=(4, 10), pady=8)

        self.gm_player_var = tk.StringVar(value='Auto (active character)')
        self.gm_player_btn = tk.Menubutton(
            hdr, textvariable=self.gm_player_var, indicatoron=True, direction='below',
            bg=BG_INPUT, fg=TEXT_MAIN, activebackground=BORDER, activeforeground=TEXT_MAIN,
            highlightthickness=1, highlightbackground=BORDER, relief='flat', bd=0,
            font=('Segoe UI', 8), cursor='hand2', padx=8, pady=3,
        )
        self.gm_player_menu = tk.Menu(
            self.gm_player_btn, tearoff=0,
            bg=BG_CARD_ALT, fg=TEXT_MAIN, activebackground=ACCENT, activeforeground='white',
            disabledforeground=TEXT_MUTED,
        )
        self.gm_player_menu.add_command(
            label='Auto (active character)',
            command=lambda: self._select_gm_target(None, 'Auto (active character)'),
        )
        self.gm_player_btn.configure(menu=self.gm_player_menu)
        self.gm_player_btn.pack(side='right', padx=(4, 4), pady=8)
        tk.Label(hdr, text='Target:', bg=BG_CARD_ALT, fg=TEXT_DIM,
                 font=('Segoe UI', 8, 'bold')).pack(side='right', padx=(8, 2))

        # Pinned favorite commands bar (auto-hidden when empty)
        self.gm_pins_sep = tk.Frame(card, bg=BORDER, height=1)
        self.gm_pins_bar = tk.Frame(card, bg=BG_CARD_ALT, padx=10, pady=5)

        # Main split: Left = command list, Right = command details
        self._gm_split = tk.Frame(card, bg=BG_CARD)
        split = self._gm_split
        split.pack(fill='both', expand=True, padx=8, pady=(8, 6))

        list_wrap = tk.Frame(split, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        list_wrap.pack(side='left', fill='both', expand=True, padx=(0, 8))

        self.gm_listbox = tk.Listbox(
            list_wrap, bg=BG_CARD_ALT, fg=TEXT_MAIN,
            selectbackground=ACCENT, selectforeground='white',
            activestyle='none', relief='flat', bd=0, highlightthickness=0,
            font=('Consolas', 9),
        )
        gm_sb = ttk.Scrollbar(list_wrap, orient='vertical', command=self.gm_listbox.yview,
                              style='Dark.Vertical.TScrollbar')
        self.gm_listbox.configure(yscrollcommand=gm_sb.set)
        self.gm_listbox.pack(side='left', fill='both', expand=True)
        gm_sb.pack(side='right', fill='y')
        self.gm_listbox.bind('<<ListboxSelect>>', self._on_gm_select)
        self.gm_listbox.bind('<Double-Button-1>', lambda e: self._fill_gm_example())

        detail_card = tk.Frame(split, bg=BG_CARD_ALT, width=320,
                               highlightbackground=BORDER, highlightthickness=1)
        detail_card.pack(side='right', fill='y')
        detail_card.pack_propagate(False)

        self.gm_detail_title = tk.Label(
            detail_card, text='Select a GM command', bg=BG_CARD_ALT, fg=GOLD,
            font=('Consolas', 11, 'bold'), anchor='w',
        )
        self.gm_detail_title.pack(fill='x', padx=12, pady=(12, 4))

        self.gm_detail_badge = tk.Label(
            detail_card, text='', bg=BG_CARD_ALT, fg=TEXT_DIM,
            font=('Segoe UI', 8, 'bold'), anchor='w',
        )
        self.gm_detail_badge.pack(fill='x', padx=12, pady=(0, 8))

        self.gm_detail_body = tk.Label(
            detail_card,
            text='Search any command on the left.\n\n'
                 "Send to Game runs the command in the selected character's client, exactly as if it "
                 'had been typed in chat with %. Arguments shown with commas need the commas.',
            bg=BG_CARD_ALT, fg=TEXT_MAIN, font=('Segoe UI', 9),
            justify='left', wraplength=294, anchor='nw',
        )
        self.gm_detail_body.pack(fill='both', expand=True, padx=12, pady=(0, 8))

        self.gm_count_lbl = tk.Label(
            detail_card, text='', bg=BG_CARD_ALT, fg=TEXT_MUTED,
            font=('Segoe UI', 8), anchor='w',
        )
        self.gm_count_lbl.pack(fill='x', padx=12, pady=(0, 10))

        # Dynamic interactive parameter bar (searchable ID dropdowns / choice menus / inputs)
        self.gm_params_sep = tk.Frame(card, bg=BORDER, height=1)
        self.gm_params_bar = tk.Frame(card, bg=BG_CARD_ALT, padx=10, pady=6)
        self._gm_param_controls = []

        # Bottom execution bar
        self._gm_exec_sep = tk.Frame(card, bg=BORDER, height=1)
        self._gm_exec_sep.pack(fill='x')
        exec_bar = tk.Frame(card, bg=BG_CARD_ALT, padx=10, pady=8)
        exec_bar.pack(fill='x')

        tk.Label(exec_bar, text='%', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Consolas', 10, 'bold')).pack(side='left', padx=(0, 4))
        self.gm_cmd_var = tk.StringVar()
        cmd_entry = self._make_entry(exec_bar, self.gm_cmd_var, width=42)
        cmd_entry.pack(side='left', fill='x', expand=True, ipady=4, padx=(0, 8))
        cmd_entry.bind('<Return>', lambda e: self._send_gm_command())

        self._make_btn(
            exec_bar, '★ Pin', self._prompt_pin_gm_command,
            bg=BG_CARD, hover=BORDER, fg=GOLD, font=('Segoe UI', 8, 'bold'), padx=10, pady=5,
        ).pack(side='left', padx=(0, 6))
        self._make_btn(
            exec_bar, 'Copy %cmd', self._copy_gm_command,
            bg=BG_CARD, hover=BORDER, fg=TEXT_DIM, font=('Segoe UI', 8, 'bold'), padx=10, pady=5,
        ).pack(side='left', padx=(0, 6))
        self.gm_send_btn = self._make_btn(
            exec_bar, '▶ Send to Game', self._send_gm_command,
            bg=ACCENT, hover=ACCENT_HOVER, fg='white', font=('Segoe UI', 8, 'bold'), padx=14, pady=5,
        )
        self.gm_send_btn.pack(side='left')

        self.gm_result_lbl = tk.Label(
            card, text='Ready — start the game and log in a character to run commands.',
            bg=BG_CARD, fg=TEXT_MUTED, font=('Segoe UI', 8), anchor='w', padx=12, pady=4,
        )
        self.gm_result_lbl.pack(fill='x')

        self._gm_filtered = []
        self._render_gm_pins()
        self._render_gm_list()

    def _render_gm_list(self):
        q = (self.gm_search_var.get() or '').strip().lower()
        cat = self.gm_cat_var.get()
        filtered = []
        for c in self._gm_commands:
            if cat != 'All' and c['category'] != cat:
                continue
            if q:
                hay = f"{c['name']} {c['description']} {c['params']} {c['category']}".lower()
                if q not in hay:
                    continue
            filtered.append(c)
        self._gm_filtered = filtered
        self.gm_listbox.delete(0, 'end')
        for c in filtered:
            self.gm_listbox.insert('end', f" {c['name']:<18}  {c['description']}")
        self.gm_count_lbl.config(text=f'{len(filtered)} commands shown')

    def _on_gm_select(self, _event=None):
        sel = self.gm_listbox.curselection()
        if not sel:
            return
        idx = sel[0]
        if idx >= len(self._gm_filtered):
            return
        c = self._gm_filtered[idx]
        self._gm_selected_cmd = c
        self.gm_detail_title.config(text=f"%{c['name']}")
        self.gm_detail_badge.config(text=f"● {c['category']}", fg=OK_GREEN)
        body = (
            f"{c['description']}\n\n"
            f"Parameters:\n  {c['params']}\n\n"
            f"Example:\n  {c['example']}"
        )
        self.gm_detail_body.config(text=body)
        self._fill_gm_example()
        self._build_gm_param_bar(c)

    def _fill_gm_example(self):
        c = self._gm_selected_cmd
        if not c:
            return
        ex = c['example'].split('—')[0].split('/')[0].strip()
        if ex.startswith('%'):
            ex = ex[1:].strip()
        self.gm_cmd_var.set(ex if ex else c['name'])

    def _build_gm_param_bar(self, cmd: dict):
        """Render interactive parameter controls (searchable ID pickers, dropdowns, entries) above %cmd."""
        for child in self.gm_params_bar.winfo_children():
            child.destroy()
        self._gm_param_controls = []

        specs = parse_command_params(cmd.get('params', ''), cmd.get('name', ''))
        if not specs:
            self.gm_params_sep.pack_forget()
            self.gm_params_bar.pack_forget()
            return

        # Seed initial parameter values from the example command line
        ex_line = (self.gm_cmd_var.get() or '').strip().lstrip('%')
        ex_name, _, ex_rest = ex_line.partition(' ')
        ex_args = split_command_args(ex_rest) if ex_name.lower() == cmd['name'].lower() else []

        tk.Label(self.gm_params_bar, text='Params:', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Segoe UI', 8, 'bold')).pack(side='left', padx=(0, 8))

        for idx, spec in enumerate(specs):
            init_val = ex_args[idx] if idx < len(ex_args) else spec.default
            hint = spec.hint
            # '<0..100>' style tokens carry only the range; show them as 'value'.
            name = 'value' if re.fullmatch(r'-?\d+\s*\.\.\s*-?\d+', spec.name) else spec.name
            rng = hint.range_label() if hint else ''
            lbl_text = name + (f' ({rng})' if rng else '') + ('' if spec.required else ' (opt)')
            lbl = tk.Label(self.gm_params_bar, text=f'{lbl_text}:', bg=BG_CARD_ALT, fg=TEXT_DIM,
                           font=('Segoe UI', 8), cursor='question_arrow' if hint and hint.desc else '')
            lbl.pack(side='left', padx=(0, 4))
            tip = self._gm_param_tooltip(name, spec, hint)
            Tooltip(lbl, tip)

            if hint and hint.kind == 'bool':
                bool_var = tk.IntVar(value=1 if clamp_param_value(hint, init_val or '0') == '1' else 0)
                chk = tk.Checkbutton(
                    self.gm_params_bar, variable=bool_var, onvalue=1, offvalue=0,
                    command=self._sync_gm_cmd_from_params,
                    bg=BG_CARD_ALT, activebackground=BG_CARD_ALT, selectcolor=BG_INPUT,
                    fg=TEXT_MAIN, highlightthickness=0, bd=0, cursor='hand2',
                )
                chk.pack(side='left', padx=(0, 10))
                Tooltip(chk, tip)
                self._gm_param_controls.append((spec, lambda v=bool_var: str(v.get())))
            elif hint and hint.kind in ('int', 'float') and not spec.catalog and not spec.choices:
                num_var = tk.StringVar(value=clamp_param_value(hint, init_val))
                if hint.min is not None and hint.max is not None:
                    ctl = tk.Spinbox(
                        self.gm_params_bar, textvariable=num_var, width=7,
                        from_=hint.min, to=hint.max, increment=1 if hint.kind == 'int' else 0.1,
                        bg=BG_INPUT, fg=TEXT_MAIN, insertbackground=TEXT_MAIN, buttonbackground=BG_CARD,
                        relief='flat', bd=0, highlightthickness=1, highlightbackground=BORDER,
                        highlightcolor=ACCENT, font=('Segoe UI', 9),
                    )
                    # Spinbox resets an out-of-range textvariable; keep the clamped value instead.
                    num_var.set(clamp_param_value(hint, init_val))
                else:
                    ctl = self._make_entry(self.gm_params_bar, num_var, width=10)

                def _clamp(_e=None, v=num_var, h=hint):
                    clamped = clamp_param_value(h, v.get())
                    if clamped != v.get():
                        v.set(clamped)

                num_var.trace_add('write', lambda *_: self._sync_gm_cmd_from_params())
                ctl.bind('<FocusOut>', _clamp)
                ctl.bind('<Return>', lambda e, c=_clamp: (c(), self._send_gm_command()))
                ctl.pack(side='left', ipady=3, padx=(0, 10))
                Tooltip(ctl, tip)
                self._gm_param_controls.append((spec, lambda v=num_var, h=hint: clamp_param_value(h, v.get())))
            elif spec.catalog:
                picker = SearchableIdPicker(
                    self.gm_params_bar,
                    catalog=spec.catalog,
                    initial_value=init_val,
                    extra_choices=spec.choices,
                    on_change=lambda _val: self._sync_gm_cmd_from_params(),
                    bg=BG_CARD_ALT,
                )
                picker.pack(side='left', padx=(0, 10))
                Tooltip(picker, tip)
                self._gm_param_controls.append((spec, picker.get))
            elif spec.choices:
                var = tk.StringVar(value=init_val if init_val in spec.choices else spec.choices[0])
                menu = tk.OptionMenu(
                    self.gm_params_bar, var, *spec.choices,
                    command=lambda _v: self._sync_gm_cmd_from_params(),
                )
                menu.configure(
                    bg=BG_INPUT, fg=TEXT_MAIN, activebackground=BORDER, activeforeground=TEXT_MAIN,
                    highlightthickness=1, highlightbackground=BORDER, relief='flat', bd=0,
                    font=('Consolas', 8), cursor='hand2',
                )
                menu['menu'].configure(bg=BG_CARD_ALT, fg=TEXT_MAIN, activebackground=ACCENT, activeforeground='white')
                menu.pack(side='left', padx=(0, 10))
                Tooltip(menu, tip)
                self._gm_param_controls.append((spec, var.get))
            else:
                var = tk.StringVar(value=init_val)
                var.trace_add('write', lambda *_: self._sync_gm_cmd_from_params())
                ent = self._make_entry(self.gm_params_bar, var, width=10)
                ent.pack(side='left', ipady=3, padx=(0, 10))
                Tooltip(ent, tip)
                ent.bind('<Return>', lambda _e: self._send_gm_command())
                self._gm_param_controls.append((spec, var.get))

        # Pack right above the bottom execution bar
        self.gm_params_sep.pack(fill='x', before=self._gm_exec_sep)
        self.gm_params_bar.pack(fill='x', before=self._gm_exec_sep)

    @staticmethod
    def _gm_param_tooltip(name, spec, hint):
        """Hover text for a GM argument: description, accepted range and default."""
        lines = [name + ('' if spec.required else ' (optional)')]
        if hint and hint.desc:
            lines.append(hint.desc)
        if hint and hint.kind == 'bool':
            lines.append('Flag: 0 or 1.')
        elif hint and hint.range_label():
            lines.append(f'Range: {hint.range_label()} (values outside are clamped).')
        if spec.choices:
            lines.append('Choices: ' + ', '.join(spec.choices))
        if spec.default:
            lines.append(f'Default: {spec.default}')
        return '\n'.join(lines)

    def _sync_gm_cmd_from_params(self):
        cmd = self._gm_selected_cmd
        if not cmd or not self._gm_param_controls:
            return
        args = []
        for spec, getter in self._gm_param_controls:
            val = (getter() or '').strip()
            if val:
                args.append((spec, val))
            elif spec.required:
                args.append((spec, ''))
        # Trim trailing empty optional arguments
        while args and not args[-1][1]:
            args.pop()
        line = cmd['name'] + (' ' + join_command_args(args) if args else '')
        self.gm_cmd_var.set(line)

    def _render_gm_pins(self):
        """Render the pinned GM macros bar (wrapped rows of 1-click pills)."""
        for child in self.gm_pins_bar.winfo_children():
            child.destroy()
        if not self._gm_pins:
            self.gm_pins_sep.pack_forget()
            self.gm_pins_bar.pack_forget()
            return

        row = tk.Frame(self.gm_pins_bar, bg=BG_CARD_ALT)
        row.pack(fill='x', pady=1)
        tk.Label(row, text='★ PINNED:', bg=BG_CARD_ALT, fg=GOLD,
                 font=('Segoe UI', 8, 'bold')).pack(side='left', padx=(0, 6))
        row_chars = 10

        for idx, pin in enumerate(self._gm_pins):
            commands = pin['commands']
            text = f'▶ {pin["label"]}' + (f'  ·{len(commands)}' if len(commands) > 1 else '')
            pill_chars = len(text) + 4
            if row_chars + pill_chars > 96 and row_chars > 10:
                row = tk.Frame(self.gm_pins_bar, bg=BG_CARD_ALT)
                row.pack(fill='x', pady=2)
                row_chars = 0
            row_chars += pill_chars

            pill = tk.Frame(row, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
            pill.pack(side='left', padx=(0, 6), pady=1)

            run_lbl = tk.Label(
                pill, text=text, bg=BG_CARD, fg=TEXT_MAIN,
                font=('Segoe UI', 8, 'bold'), padx=7, pady=2, cursor='hand2',
            )
            run_lbl.pack(side='left')
            preview = '  →  '.join(f'%{c}' for c in commands)
            run_lbl.bind('<Button-1>', lambda _e, i=idx: self._run_pinned_gm(i))
            run_lbl.bind('<Button-3>', lambda _e, i=idx: self._edit_gm_pin(i))
            run_lbl.bind('<Enter>', lambda _e, w=run_lbl, p=pill, t=preview: (
                w.configure(bg=ACCENT, fg='white'),
                p.configure(highlightbackground=ACCENT),
                self.gm_result_lbl.config(text=f'{t}   (Left-click: Run  •  Right-click: Edit)', fg=TEXT_DIM),
            ))
            run_lbl.bind('<Leave>', lambda _e, w=run_lbl, p=pill: (
                w.configure(bg=BG_CARD, fg=TEXT_MAIN),
                p.configure(highlightbackground=BORDER),
            ))

            del_lbl = tk.Label(
                pill, text='✕', bg=BG_CARD, fg=TEXT_MUTED,
                font=('Segoe UI', 7, 'bold'), padx=5, pady=2, cursor='hand2',
            )
            del_lbl.pack(side='left')
            del_lbl.bind('<Button-1>', lambda _e, i=idx: self._unpin_gm_command(i))
            del_lbl.bind('<Enter>', lambda _e, w=del_lbl: w.configure(fg=ERR_RED))
            del_lbl.bind('<Leave>', lambda _e, w=del_lbl: w.configure(fg=TEXT_MUTED))

        self.gm_pins_sep.pack(fill='x', before=self._gm_split)
        self.gm_pins_bar.pack(fill='x', before=self._gm_split)

    def _run_pinned_gm(self, index: int):
        if not 0 <= index < len(self._gm_pins):
            return
        pin = self._gm_pins[index]
        commands = list(pin['commands'])
        if len(commands) == 1:
            self.gm_cmd_var.set(commands[0])
            self._send_gm_command()
            return
        self._run_gm_macro(pin['label'], commands)

    def _run_gm_macro(self, label: str, commands):
        """Execute a pinned macro's commands in order on a worker thread, stopping at the first error."""
        if getattr(self, '_gm_macro_running', False):
            self.gm_result_lbl.config(text='A macro is already running.', fg=WARN_AMBER)
            return
        self._gm_macro_running = True
        char_id = self._selected_gm_char_id()
        total = len(commands)
        self.gm_send_btn.config(state='disabled')

        def status(text, color):
            self.after(0, lambda: self.gm_result_lbl.config(text=text, fg=color))

        def worker():
            done = 0
            failure = None
            for step, cmd in enumerate(commands, 1):
                status(f'Macro "{label}" {step}/{total}: %{cmd}...', TEXT_DIM)
                resp = run_gm_command(cmd, char_id)
                if resp.get('ok'):
                    done += 1
                else:
                    failure = (step, cmd, resp.get('message', 'failed'))
                    break
                if step < total:
                    time.sleep(GM_MACRO_STEP_DELAY)
            self.after(0, lambda: self._on_gm_macro_done(label, total, done, failure))

        threading.Thread(target=worker, daemon=True).start()

    def _on_gm_macro_done(self, label, total, done, failure):
        self._gm_macro_running = False
        self.gm_send_btn.config(state='normal')
        if failure:
            step, cmd, msg = failure
            self.gm_result_lbl.config(
                text=f'✗ Macro "{label}" stopped at {step}/{total} (%{cmd}): {msg}', fg=ERR_RED)
        else:
            self.gm_result_lbl.config(text=f'✓ Macro "{label}": {done}/{total} step(s) executed', fg=OK_GREEN)
        if done:
            self._refresh_gm_players_async()

    def _unpin_gm_command(self, index: int):
        if 0 <= index < len(self._gm_pins):
            removed = self._gm_pins.pop(index)
            save_gm_pins(self._gm_pins)
            self._render_gm_pins()
            self.gm_result_lbl.config(text=f'Unpinned "{removed["label"]}".', fg=TEXT_MUTED)

    def _add_gm_pin(self, label: str, command: str, target_index=None):
        """Pin ``command`` as a new macro, or append it as a step of macro ``target_index``."""
        cmd = (command or '').strip().lstrip('%').strip()
        if not cmd:
            return
        if target_index is not None and 0 <= target_index < len(self._gm_pins):
            pin = self._gm_pins[target_index]
            pin['commands'].append(cmd)
            msg = f'★ Added %{cmd} to "{pin["label"]}" (step {len(pin["commands"])}).'
        else:
            lbl = (label or '').strip() or suggest_pin_label(cmd) or cmd
            self._gm_pins.append({'label': lbl, 'commands': [cmd]})
            msg = f'★ Pinned "{lbl}" (%{cmd}).'
        save_gm_pins(self._gm_pins)
        self._render_gm_pins()
        self.gm_result_lbl.config(text=msg, fg=GOLD)

    def _gm_dialog(self, title: str, w: int, h: int):
        dlg = tk.Toplevel(self)
        dlg.title(title)
        dlg.configure(bg=BG_CARD)
        dlg.resizable(False, False)
        dlg.transient(self)
        dlg.grab_set()
        self.update_idletasks()
        x = self.winfo_rootx() + (self.winfo_width() - w) // 2
        y = self.winfo_rooty() + (self.winfo_height() - h) // 2
        dlg.geometry(f'{w}x{h}+{max(20, x)}+{max(20, y)}')
        dlg.bind('<Escape>', lambda _e: dlg.destroy())
        body = tk.Frame(dlg, bg=BG_CARD, padx=16, pady=12)
        body.pack(fill='both', expand=True)
        return dlg, body

    def _dark_option_menu(self, parent, var, choices, command=None):
        menu = tk.OptionMenu(parent, var, *choices, command=command)
        menu.configure(
            bg=BG_INPUT, fg=TEXT_MAIN, activebackground=BORDER, activeforeground=TEXT_MAIN,
            highlightthickness=1, highlightbackground=BORDER, relief='flat', bd=0,
            font=('Segoe UI', 8), cursor='hand2',
        )
        menu['menu'].configure(bg=BG_CARD_ALT, fg=TEXT_MAIN, activebackground=ACCENT, activeforeground='white')
        return menu

    def _prompt_pin_gm_command(self):
        cmd = (self.gm_cmd_var.get() or '').strip().lstrip('%').strip()
        if not cmd:
            self.gm_result_lbl.config(text='Enter or select a GM command first before pinning.', fg=WARN_AMBER)
            return

        dlg, body = self._gm_dialog('Pin GM Command', 440, 195)
        tk.Label(body, text='PIN FAVORITE GM COMMAND', bg=BG_CARD, fg=GOLD,
                 font=('Segoe UI', 9, 'bold'), anchor='w').pack(fill='x', pady=(0, 4))
        tk.Label(body, text=f'Command:  %{cmd}', bg=BG_CARD, fg=TEXT_DIM,
                 font=('Consolas', 8), anchor='w').pack(fill='x', pady=(0, 10))

        new_choice = 'New pin'
        choices = [new_choice] + [f'Add to: {p["label"]}' for p in self._gm_pins]
        target_var = tk.StringVar(value=new_choice)
        label_var = tk.StringVar(value=suggest_pin_label(cmd))

        trow = tk.Frame(body, bg=BG_CARD)
        trow.pack(fill='x', pady=(0, 8))
        tk.Label(trow, text='Pin as:', bg=BG_CARD, fg=TEXT_MAIN, width=12, anchor='w',
                 font=('Segoe UI', 9)).pack(side='left', padx=(0, 8))

        lrow = tk.Frame(body, bg=BG_CARD)
        lrow.pack(fill='x', pady=(0, 12))
        tk.Label(lrow, text='Custom label:', bg=BG_CARD, fg=TEXT_MAIN, width=12, anchor='w',
                 font=('Segoe UI', 9)).pack(side='left', padx=(0, 8))
        ent = self._make_entry(lrow, label_var, width=28)
        ent.pack(side='left', fill='x', expand=True, ipady=3)
        ent.select_range(0, 'end')

        def on_target(_v=None):
            ent.configure(state='normal' if target_var.get() == new_choice else 'disabled')

        self._dark_option_menu(trow, target_var, choices, command=on_target).pack(side='left', fill='x', expand=True)

        def confirm(_e=None):
            choice = target_var.get()
            target = choices.index(choice) - 1 if choice in choices and choice != new_choice else None
            self._add_gm_pin(label_var.get(), cmd, target)
            dlg.destroy()

        btns = tk.Frame(body, bg=BG_CARD)
        btns.pack(fill='x')
        self._make_btn(btns, '★ Save Pin', confirm, bg=ACCENT, hover=ACCENT_HOVER, fg='white',
                       font=('Segoe UI', 8, 'bold'), padx=14, pady=5).pack(side='right')
        self._make_btn(btns, 'Cancel', dlg.destroy, bg=BG_CARD_ALT, hover=BORDER, fg=TEXT_DIM,
                       font=('Segoe UI', 8, 'bold'), padx=12, pady=5).pack(side='right', padx=(0, 8))
        ent.bind('<Return>', confirm)
        ent.focus_set()

    def _edit_gm_pin(self, index: int):
        """Macro editor: rename, reorder/edit/remove steps, move the pin, or run it."""
        if not 0 <= index < len(self._gm_pins):
            return
        pin_ref = self._gm_pins[index]
        steps = list(pin_ref['commands'])

        dlg, body = self._gm_dialog('Edit Pinned Macro', 560, 400)
        tk.Label(body, text='EDIT PINNED MACRO', bg=BG_CARD, fg=GOLD,
                 font=('Segoe UI', 9, 'bold'), anchor='w').pack(fill='x', pady=(0, 6))

        lrow = tk.Frame(body, bg=BG_CARD)
        lrow.pack(fill='x', pady=(0, 8))
        tk.Label(lrow, text='Label:', bg=BG_CARD, fg=TEXT_MAIN, font=('Segoe UI', 9)).pack(side='left', padx=(0, 8))
        label_var = tk.StringVar(value=pin_ref['label'])
        self._make_entry(lrow, label_var, width=30).pack(side='left', fill='x', expand=True, ipady=3)

        mid = tk.Frame(body, bg=BG_CARD)
        mid.pack(fill='both', expand=True, pady=(0, 8))
        lb_wrap = tk.Frame(mid, bg=BG_CARD, highlightbackground=BORDER, highlightthickness=1)
        lb_wrap.pack(side='left', fill='both', expand=True, padx=(0, 8))
        lb = tk.Listbox(
            lb_wrap, bg=BG_CARD_ALT, fg=TEXT_MAIN, selectbackground=ACCENT, selectforeground='white',
            activestyle='none', relief='flat', bd=0, highlightthickness=0, font=('Consolas', 9),
            exportselection=False,
        )
        lb.pack(fill='both', expand=True)

        step_var = tk.StringVar()

        def refresh(select=None):
            lb.delete(0, 'end')
            for i, c in enumerate(steps, 1):
                lb.insert('end', f'{i:>2}. %{c}')
            if select is not None and steps:
                select = max(0, min(len(steps) - 1, select))
                lb.selection_set(select)
                lb.see(select)

        def selected():
            sel = lb.curselection()
            return sel[0] if sel else None

        def move(delta):
            i = selected()
            if i is not None:
                refresh(move_item(steps, i, delta))

        def remove():
            i = selected()
            if i is not None:
                steps.pop(i)
                refresh(i)

        def on_select(_e=None):
            i = selected()
            if i is not None:
                step_var.set(steps[i])

        def add_step(cmd_text):
            c = (cmd_text or '').strip().lstrip('%').strip()
            if c:
                i = selected()
                pos = len(steps) if i is None else i + 1
                steps.insert(pos, c)
                refresh(pos)

        def update_step():
            i = selected()
            c = (step_var.get() or '').strip().lstrip('%').strip()
            if i is not None and c:
                steps[i] = c
                refresh(i)

        lb.bind('<<ListboxSelect>>', on_select)

        side = tk.Frame(mid, bg=BG_CARD)
        side.pack(side='left', fill='y')
        for text, fn in (('▲ Up', lambda: move(-1)), ('▼ Down', lambda: move(1)), ('✕ Remove', remove)):
            self._make_btn(side, text, fn, bg=BG_CARD_ALT, hover=BORDER, fg=TEXT_DIM,
                           font=('Segoe UI', 8, 'bold'), padx=10, pady=4).pack(fill='x', pady=(0, 4))
        self._make_btn(side, '+ Current %cmd', lambda: add_step(self.gm_cmd_var.get()),
                       bg=BG_CARD_ALT, hover=BORDER, fg=GOLD,
                       font=('Segoe UI', 8, 'bold'), padx=10, pady=4).pack(fill='x', pady=(8, 4))

        erow = tk.Frame(body, bg=BG_CARD)
        erow.pack(fill='x', pady=(0, 10))
        tk.Label(erow, text='%', bg=BG_CARD, fg=GOLD, font=('Consolas', 10, 'bold')).pack(side='left')
        step_ent = self._make_entry(erow, step_var, width=30)
        step_ent.configure(font=('Consolas', 9))
        step_ent.pack(side='left', fill='x', expand=True, ipady=3, padx=(2, 8))
        step_ent.bind('<Return>', lambda _e: add_step(step_var.get()))
        self._make_btn(erow, 'Update', update_step, bg=BG_CARD_ALT, hover=BORDER, fg=TEXT_DIM,
                       font=('Segoe UI', 8, 'bold'), padx=10, pady=4).pack(side='right')
        self._make_btn(erow, 'Add', lambda: add_step(step_var.get()), bg=BG_CARD_ALT, hover=BORDER,
                       fg=TEXT_DIM, font=('Segoe UI', 8, 'bold'), padx=10, pady=4).pack(side='right', padx=(0, 6))

        def current_index():
            for i, p in enumerate(self._gm_pins):
                if p is pin_ref:
                    return i
            return None

        def apply():
            i = current_index()
            if i is None:
                return None
            if not steps:
                self._gm_pins.pop(i)
                save_gm_pins(self._gm_pins)
                self._render_gm_pins()
                self.gm_result_lbl.config(text=f'Unpinned "{pin_ref["label"]}" (no steps left).', fg=TEXT_MUTED)
                return None
            pin_ref['label'] = (label_var.get() or '').strip() or steps[0]
            pin_ref['commands'] = list(steps)
            save_gm_pins(self._gm_pins)
            self._render_gm_pins()
            return i

        def move_pin(delta):
            i = current_index()
            if i is not None:
                move_item(self._gm_pins, i, delta)
                save_gm_pins(self._gm_pins)
                self._render_gm_pins()

        def save():
            if apply() is not None:
                self.gm_result_lbl.config(text=f'★ Saved macro "{pin_ref["label"]}" ({len(steps)} step(s)).', fg=GOLD)
            dlg.destroy()

        def save_and_run():
            i = apply()
            dlg.destroy()
            if i is not None:
                self._run_pinned_gm(i)

        btns = tk.Frame(body, bg=BG_CARD)
        btns.pack(fill='x')
        self._make_btn(btns, '◀ Pin', lambda: move_pin(-1), bg=BG_CARD_ALT, hover=BORDER, fg=TEXT_DIM,
                       font=('Segoe UI', 8, 'bold'), padx=10, pady=5).pack(side='left')
        self._make_btn(btns, 'Pin ▶', lambda: move_pin(1), bg=BG_CARD_ALT, hover=BORDER, fg=TEXT_DIM,
                       font=('Segoe UI', 8, 'bold'), padx=10, pady=5).pack(side='left', padx=(6, 0))
        self._make_btn(btns, 'Save', save, bg=ACCENT, hover=ACCENT_HOVER, fg='white',
                       font=('Segoe UI', 8, 'bold'), padx=14, pady=5).pack(side='right')
        self._make_btn(btns, '▶ Save & Run', save_and_run, bg=BG_CARD_ALT, hover=BORDER, fg=OK_GREEN,
                       font=('Segoe UI', 8, 'bold'), padx=12, pady=5).pack(side='right', padx=(0, 8))
        self._make_btn(btns, 'Cancel', dlg.destroy, bg=BG_CARD_ALT, hover=BORDER, fg=TEXT_DIM,
                       font=('Segoe UI', 8, 'bold'), padx=12, pady=5).pack(side='right', padx=(0, 8))

        refresh(0)
        on_select()

    def _select_gm_target(self, char_id, label):
        self._gm_target_char_id = char_id
        self.gm_player_var.set(label)

    def _refresh_gm_players_async(self):
        def worker():
            resp = query_gm_bridge({'action': 'status'})
            self.after(0, lambda: self._apply_gm_players(resp))
        threading.Thread(target=worker, daemon=True).start()

    def _apply_gm_players(self, resp):
        menu = self.gm_player_menu
        menu.delete(0, 'end')
        self._gm_players = resp.get('players', []) if resp.get('ok') else []
        self._gm_clients = resp.get('clients', []) if resp.get('ok') else []

        menu.add_command(
            label='Auto (active character)',
            command=lambda: self._select_gm_target(None, 'Auto (active character)'),
        )

        # Fallback: if talking to an older server without 'clients', build minimal entries from 'players'
        clients = self._gm_clients
        if not clients and self._gm_players:
            clients = [
                {
                    'account': p.get('account') or f"Client#{p['char_id']}",
                    'active_char_id': p['char_id'],
                    'active_char_name': p['name'],
                    'active_char_level': p['level'],
                    'characters': [{
                        'char_id': p['char_id'],
                        'name': p['name'],
                        'level': p['level'],
                        'active': True,
                    }],
                }
                for p in self._gm_players
            ]

        online_labels = {}
        if clients:
            menu.add_separator()
            for idx, cl in enumerate(clients, 1):
                acc = cl.get('account', f'Client {idx}')
                act_name = cl.get('active_char_name', '?')
                act_lv = cl.get('active_char_level', 1)
                sub = tk.Menu(
                    menu, tearoff=0,
                    bg=BG_CARD_ALT, fg=TEXT_MAIN, activebackground=ACCENT, activeforeground='white',
                    disabledforeground=TEXT_MUTED,
                )
                for ch in cl.get('characters', []):
                    cid = int(ch['char_id'])
                    cname = ch['name']
                    clv = ch['level']
                    is_active = bool(ch.get('active'))
                    if is_active:
                        target_lbl = f"{acc}: {cname} (Lv.{clv}, #{cid})"
                        online_labels[cid] = target_lbl
                        sub.add_command(
                            label=f"● {cname} (Lv.{clv}, #{cid})  [Current]",
                            command=lambda c=cid, label=target_lbl: self._select_gm_target(c, label),
                        )
                    else:
                        sub.add_command(
                            label=f"○ {cname} (Lv.{clv}, #{cid})  [Offline]",
                            state='disabled',
                        )
                menu.add_cascade(
                    label=f"Client {idx}: {acc} — ● {act_name} (Lv.{act_lv})",
                    menu=sub,
                )

        if self._gm_target_char_id in online_labels:
            self.gm_player_var.set(online_labels[self._gm_target_char_id])
        else:
            self._gm_target_char_id = None
            self.gm_player_var.set('Auto (active character)')

        if resp.get('offline'):
            self.gm_result_lbl.config(text='Local server offline — start the server and the game to run commands.', fg=TEXT_MUTED)
        elif not resp.get('ok'):
            self.gm_result_lbl.config(text=f"GM bridge error: {resp.get('message', 'unknown')}", fg=ERR_RED)
        elif not clients:
            self.gm_result_lbl.config(text='Server online — log in a character to run commands.', fg=WARN_AMBER)
        else:
            self.gm_result_lbl.config(
                text=f'Server online — {len(clients)} client(s) connected.',
                fg=OK_GREEN,
            )

    def _selected_gm_char_id(self):
        return self._gm_target_char_id

    def _copy_gm_command(self):
        cmd = (self.gm_cmd_var.get() or '').strip()
        if not cmd:
            return
        text = cmd if cmd.startswith('%') else f'%{cmd}'
        self.clipboard_clear()
        self.clipboard_append(text)
        self.gm_result_lbl.config(text=f'Copied "{text}" to clipboard (paste in game chat).', fg=LINK_BLUE)

    def _send_gm_command(self):
        cmd = (self.gm_cmd_var.get() or '').strip()
        if not cmd:
            return
        char_id = self._selected_gm_char_id()
        self.gm_send_btn.config(state='disabled')
        self.gm_result_lbl.config(text=f'Executing %{cmd}...', fg=TEXT_DIM)

        def worker():
            resp = run_gm_command(cmd, char_id)
            self.after(0, lambda: self._on_gm_result(cmd, resp))

        threading.Thread(target=worker, daemon=True).start()

    def _on_gm_result(self, cmd, resp):
        self.gm_send_btn.config(state='normal')
        msg = resp.get('message', 'Done.')
        if resp.get('ok'):
            self.gm_result_lbl.config(text=f'✓ %{cmd.lstrip("%")}: {msg}', fg=OK_GREEN)
            self._refresh_gm_players_async()
        else:
            self.gm_result_lbl.config(text=f'✗ {msg}', fg=ERR_RED)

