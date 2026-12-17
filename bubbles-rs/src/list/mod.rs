//! Paginated, filterable list component. Port of `bubbles/list/list.go`.

use std::time::Duration;

use bubbletea_rs::{tick, Cmd, KeyPressMsg, Msg};
use lipgloss_rs::{
    ansi::truncate,
    border::normal_border,
    height as lg_height, join_vertical,
    light_dark, position::LEFT,
    style_runes, Color, Style,
};

use crate::help;
use crate::internal::fuzzy;
use crate::key::{matches_binding, Binding};
use crate::paginator;
use crate::spinner;
use crate::textinput;

const ELLIPSIS: &str = "…";
const BULLET: &str = "•";

// --- Item traits --------------------------------------------------------------

/// An item that can appear in the list.
pub trait Item: Send {
    /// The value used when filtering this item.
    fn filter_value(&self) -> &str;
    /// Optional title for use with [`DefaultDelegate`].
    fn title(&self) -> Option<&str> { None }
    /// Optional description for use with [`DefaultDelegate`].
    fn description(&self) -> Option<&str> { None }
}

// --- ItemDelegate trait -------------------------------------------------------

/// Encapsulates rendering and update logic for list items.
pub trait ItemDelegate: Send {
    fn render(&self, m: &Model, index: usize, item: &dyn Item) -> String;
    fn height(&self) -> usize;
    fn spacing(&self) -> usize;
    fn update(&self, msg: &Msg, m: &mut Model) -> Option<Cmd>;
}

// --- DefaultItemStyles --------------------------------------------------------

#[derive(Clone)]
pub struct DefaultItemStyles {
    pub normal_title:   Style,
    pub normal_desc:    Style,
    pub selected_title: Style,
    pub selected_desc:  Style,
    pub dimmed_title:   Style,
    pub dimmed_desc:    Style,
    pub filter_match:   Style,
}

impl DefaultItemStyles {
    pub fn new(is_dark: bool) -> Self {
        let normal_fg     = light_dark(is_dark, Color::parse("#1a1a1a"), Color::parse("#dddddd"));
        let normal_sub    = light_dark(is_dark, Color::parse("#A49FA5"), Color::parse("#777777"));
        let sel_border_fg = light_dark(is_dark, Color::parse("#F793FF"), Color::parse("#AD58B4"));
        let sel_fg        = light_dark(is_dark, Color::parse("#EE6FF8"), Color::parse("#EE6FF8"));
        let dim_sub       = light_dark(is_dark, Color::parse("#C2B8C2"), Color::parse("#4D4D4D"));

        let b = normal_border();

        let normal_title = Style::new().foreground(normal_fg).padding(&[0, 0, 0, 2]);
        let normal_desc  = normal_title.clone().foreground(normal_sub);

        let selected_title = Style::new()
            .border_style(b.clone())
            .border_left(true)
            .border_left_foreground(sel_border_fg)
            .foreground(sel_fg)
            .padding(&[0, 0, 0, 1]);
        let selected_desc = selected_title.clone().foreground(sel_border_fg);

        let dimmed_title = Style::new().foreground(normal_sub).padding(&[0, 0, 0, 2]);
        let dimmed_desc  = dimmed_title.clone().foreground(dim_sub);

        Self {
            normal_title,
            normal_desc,
            selected_title,
            selected_desc,
            dimmed_title,
            dimmed_desc,
            filter_match: Style::new().underline(true),
        }
    }
}

// --- DefaultDelegate ----------------------------------------------------------

pub struct DefaultDelegate {
    pub show_description: bool,
    pub styles: DefaultItemStyles,
    height:  usize,
    spacing: usize,
}

impl DefaultDelegate {
    pub fn new() -> Self {
        Self {
            show_description: true,
            styles: DefaultItemStyles::new(true),
            height: 2,
            spacing: 1,
        }
    }

    pub fn set_height(&mut self, h: usize) { self.height = h; }
    pub fn set_spacing(&mut self, s: usize) { self.spacing = s; }
}

impl Default for DefaultDelegate {
    fn default() -> Self { Self::new() }
}

impl ItemDelegate for DefaultDelegate {
    fn height(&self) -> usize {
        if self.show_description { self.height } else { 1 }
    }

    fn spacing(&self) -> usize { self.spacing }

    fn update(&self, _msg: &Msg, _m: &mut Model) -> Option<Cmd> { None }

    fn render(&self, m: &Model, index: usize, item: &dyn Item) -> String {
        let Some(title_str) = item.title() else { return String::new() };

        if m.width == 0 { return String::new(); }

        let s = &self.styles;
        let text_width = (m.width as isize
            - s.normal_title.get_padding_left() as isize
            - s.normal_title.get_padding_right() as isize)
            .max(0) as usize;

        let mut title = truncate(title_str, text_width, ELLIPSIS).to_string();
        let mut desc  = String::new();

        if self.show_description {
            if let Some(d) = item.description() {
                let mut lines: Vec<&str> = d.split('\n').collect();
                lines.truncate(self.height.saturating_sub(1));
                let truncated: Vec<String> = lines.iter()
                    .map(|l| truncate(l, text_width, ELLIPSIS).to_string())
                    .collect();
                desc = truncated.join("\n");
            }
        }

        let is_selected   = index == m.index();
        let empty_filter  = m.filter_state == FilterState::Filtering && m.filter_input.value().is_empty();
        let is_filtered   = m.filter_state == FilterState::Filtering
                         || m.filter_state == FilterState::FilterApplied;

        let match_indices: Vec<usize> = if is_filtered && index < m.filtered_items.len() {
            m.filtered_items[index].matches.clone()
        } else {
            Vec::new()
        };

        if empty_filter {
            title = s.dimmed_title.clone().render(&[&title]);
            desc  = s.dimmed_desc.clone().render(&[&desc]);
        } else if is_selected && m.filter_state != FilterState::Filtering {
            if is_filtered && !match_indices.is_empty() {
                let unmatched = s.selected_title.clone().inline(true);
                let matched   = unmatched.clone().inherit(&s.filter_match);
                title = style_runes(&title, &match_indices, &matched, &unmatched);
            }
            title = s.selected_title.clone().render(&[&title]);
            desc  = s.selected_desc.clone().render(&[&desc]);
        } else {
            if is_filtered && !match_indices.is_empty() {
                let unmatched = s.normal_title.clone().inline(true);
                let matched   = unmatched.clone().inherit(&s.filter_match);
                title = style_runes(&title, &match_indices, &matched, &unmatched);
            }
            title = s.normal_title.clone().render(&[&title]);
            desc  = s.normal_desc.clone().render(&[&desc]);
        }

        if self.show_description {
            format!("{}\n{}", title, desc)
        } else {
            title
        }
    }
}

// --- FilterState --------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterState {
    Unfiltered,
    Filtering,
    FilterApplied,
}

// --- FilteredItem -------------------------------------------------------------

#[derive(Clone)]
pub struct FilteredItem {
    pub orig_index: usize,
    pub matches:    Vec<usize>,
}

// --- StatusTimeoutMsg ---------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct StatusTimeoutMsg;

// --- Rank + FilterFunc --------------------------------------------------------

pub struct Rank {
    pub index:           usize,
    pub matched_indices: Vec<usize>,
}

pub type FilterFunc = Box<dyn Fn(&str, &[String]) -> Vec<Rank> + Send>;

fn default_filter(term: &str, targets: &[String]) -> Vec<Rank> {
    let matches = fuzzy::find(term, targets);
    matches.into_iter().map(|m| {
        let indices: Vec<usize> = m.match_ranges.iter().map(|(s, _)| *s).collect();
        Rank { index: m.index, matched_indices: indices }
    }).collect()
}

// --- KeyMap -------------------------------------------------------------------

#[derive(Clone)]
pub struct KeyMap {
    pub cursor_up:              Binding,
    pub cursor_down:            Binding,
    pub next_page:              Binding,
    pub prev_page:              Binding,
    pub go_to_start:            Binding,
    pub go_to_end:              Binding,
    pub filter:                 Binding,
    pub clear_filter:           Binding,
    pub cancel_while_filtering: Binding,
    pub accept_while_filtering: Binding,
    pub show_full_help:         Binding,
    pub close_full_help:        Binding,
    pub quit:                   Binding,
    pub force_quit:             Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            cursor_up:   Binding::new().with_keys(["up", "k"]).with_help("↑/k", "up"),
            cursor_down: Binding::new().with_keys(["down", "j"]).with_help("↓/j", "down"),
            prev_page:   Binding::new().with_keys(["left", "h", "pgup", "b", "u"]).with_help("←/h/pgup", "prev page"),
            next_page:   Binding::new().with_keys(["right", "l", "pgdown", "f", "d"]).with_help("→/l/pgdn", "next page"),
            go_to_start: Binding::new().with_keys(["home", "g"]).with_help("g/home", "go to start"),
            go_to_end:   Binding::new().with_keys(["end", "G"]).with_help("G/end", "go to end"),
            filter:      Binding::new().with_keys(["/"]).with_help("/", "filter"),
            clear_filter: Binding::new().with_keys(["esc"]).with_help("esc", "clear filter"),
            cancel_while_filtering: Binding::new().with_keys(["esc"]).with_help("esc", "cancel"),
            accept_while_filtering: Binding::new()
                .with_keys(["enter", "tab", "shift+tab", "ctrl+k", "up", "ctrl+j", "down"])
                .with_help("enter", "apply filter"),
            show_full_help:  Binding::new().with_keys(["?"]).with_help("?", "more"),
            close_full_help: Binding::new().with_keys(["?"]).with_help("?", "close help"),
            quit:       Binding::new().with_keys(["q", "esc"]).with_help("q", "quit"),
            force_quit: Binding::new().with_keys(["ctrl+c"]),
        }
    }
}

impl help::KeyMap for KeyMap {
    fn short_help(&self) -> Vec<&Binding> {
        vec![
            &self.cursor_up,
            &self.cursor_down,
            &self.filter,
            &self.clear_filter,
            &self.accept_while_filtering,
            &self.cancel_while_filtering,
            &self.quit,
            &self.show_full_help,
        ]
    }

    fn full_help(&self) -> Vec<Vec<&Binding>> {
        vec![
            vec![
                &self.cursor_up,
                &self.cursor_down,
                &self.next_page,
                &self.prev_page,
                &self.go_to_start,
                &self.go_to_end,
            ],
            vec![
                &self.filter,
                &self.clear_filter,
                &self.accept_while_filtering,
                &self.cancel_while_filtering,
            ],
            vec![&self.quit, &self.close_full_help],
        ]
    }
}

// --- Styles -------------------------------------------------------------------

#[derive(Clone)]
pub struct Styles {
    pub title_bar:                    Style,
    pub title:                        Style,
    pub spinner:                      Style,
    pub default_filter_char_match:    Style,
    pub status_bar:                   Style,
    pub status_empty:                 Style,
    pub status_bar_active_filter:     Style,
    pub status_bar_filter_count:      Style,
    pub no_items:                     Style,
    pub pagination_style:             Style,
    pub help_style:                   Style,
    pub active_pagination_dot:        Style,
    pub inactive_pagination_dot:      Style,
    pub arabic_pagination:            Style,
    pub divider_dot:                  Style,
}

impl Styles {
    pub fn default_styles(is_dark: bool) -> Self {
        let very_subdued = light_dark(is_dark, Color::parse("#DDDADA"), Color::parse("#3C3C3C"));
        let subdued      = light_dark(is_dark, Color::parse("#9B9B9B"), Color::parse("#5C5C5C"));

        Self {
            title_bar: Style::new().padding(&[0, 0, 1, 2]),
            title: Style::new()
                .background(Color::parse("62"))
                .foreground(Color::parse("230"))
                .padding(&[0, 1]),
            spinner: Style::new().foreground(
                light_dark(is_dark, Color::parse("#8E8E8E"), Color::parse("#747373"))
            ),
            default_filter_char_match: Style::new().underline(true),
            status_bar: Style::new()
                .foreground(light_dark(is_dark, Color::parse("#A49FA5"), Color::parse("#777777")))
                .padding(&[0, 0, 1, 2]),
            status_empty: Style::new().foreground(subdued),
            status_bar_active_filter: Style::new().foreground(
                light_dark(is_dark, Color::parse("#1a1a1a"), Color::parse("#dddddd"))
            ),
            status_bar_filter_count: Style::new().foreground(very_subdued),
            no_items: Style::new().foreground(
                light_dark(is_dark, Color::parse("#909090"), Color::parse("#626262"))
            ),
            arabic_pagination: Style::new().foreground(subdued),
            pagination_style: Style::new().padding(&[0, 0, 0, 2]),
            help_style: Style::new().padding(&[1, 0, 0, 2]),
            active_pagination_dot:   Style::new().foreground(
                light_dark(is_dark, Color::parse("#847A85"), Color::parse("#979797"))
            ),
            inactive_pagination_dot: Style::new().foreground(very_subdued),
            divider_dot: Style::new().foreground(very_subdued),
        }
    }
}

// --- Model --------------------------------------------------------------------

pub struct Model {
    pub show_title:       bool,
    pub show_filter:      bool,
    pub show_status_bar:  bool,
    pub show_pagination:  bool,
    pub show_help:        bool,
    pub filtering_enabled: bool,
    pub infinite_scrolling: bool,

    pub title: String,
    pub styles: Styles,
    pub key_map: KeyMap,
    pub filter:  FilterFunc,
    pub filter_input: textinput::Model,
    pub paginator: paginator::Model,
    pub help: help::Model,

    pub status_message_lifetime: Duration,

    item_name_singular: String,
    item_name_plural:   String,

    width:  usize,
    height: usize,

    cursor: usize,
    items:  Vec<Box<dyn Item>>,
    filtered_items: Vec<FilteredItem>,
    filter_state: FilterState,

    status_message: String,

    spinner:      spinner::Model,
    show_spinner: bool,

    disable_quit_keybindings: bool,

    delegate: Box<dyn ItemDelegate>,
}

impl Model {
    pub fn new(items: Vec<Box<dyn Item>>, delegate: Box<dyn ItemDelegate>, width: usize, height: usize) -> Self {
        let styles = Styles::default_styles(true);

        let mut sp = spinner::Model::new();
        sp.spinner = spinner::line();
        sp.style = styles.spinner.clone();

        let mut filter_input = textinput::Model::new();
        filter_input.prompt = "Filter: ".into();
        filter_input.char_limit = 64;
        let _ = filter_input.focus();

        let mut p = paginator::Model::new();
        p.r#type = paginator::Type::Dots;
        p.active_dot   = styles.active_pagination_dot.clone().render(&[BULLET]);
        p.inactive_dot = styles.inactive_pagination_dot.clone().render(&[BULLET]);

        let mut m = Self {
            show_title:       true,
            show_filter:      true,
            show_status_bar:  true,
            show_pagination:  true,
            show_help:        true,
            filtering_enabled: true,
            infinite_scrolling: false,

            title: "List".into(),
            styles,
            key_map: KeyMap::default(),
            filter: Box::new(default_filter),
            filter_input,
            paginator: p,
            help: help::Model::new(),

            status_message_lifetime: Duration::from_secs(1),

            item_name_singular: "item".into(),
            item_name_plural:   "items".into(),

            width,
            height,

            cursor: 0,
            items,
            filtered_items: Vec::new(),
            filter_state: FilterState::Unfiltered,

            status_message: String::new(),

            spinner: sp,
            show_spinner: false,

            disable_quit_keybindings: false,

            delegate,
        };
        m.update_pagination();
        m.update_keybindings();
        m
    }

    // --- Accessors ------------------------------------------------------------

    pub fn width(&self) -> usize  { self.width }
    pub fn height(&self) -> usize { self.height }

    pub fn items(&self) -> &[Box<dyn Item>] { &self.items }

    pub fn set_items(&mut self, items: Vec<Box<dyn Item>>) {
        self.items = items;
        if self.filter_state != FilterState::Unfiltered {
            self.apply_filter();
        }
        self.update_pagination();
        self.update_keybindings();
    }

    pub fn set_item(&mut self, index: usize, item: Box<dyn Item>) {
        if index < self.items.len() {
            self.items[index] = item;
            if self.filter_state != FilterState::Unfiltered {
                self.apply_filter();
            }
            self.update_pagination();
        }
    }

    pub fn insert_item(&mut self, index: usize, item: Box<dyn Item>) {
        let idx = index.min(self.items.len());
        self.items.insert(idx, item);
        if self.filter_state != FilterState::Unfiltered {
            self.apply_filter();
        }
        self.update_pagination();
        self.update_keybindings();
    }

    pub fn remove_item(&mut self, index: usize) {
        if index < self.items.len() {
            self.items.remove(index);
        }
        if self.filter_state != FilterState::Unfiltered {
            self.apply_filter();
            if self.filtered_items.is_empty() {
                self.reset_filtering();
            }
        }
        self.update_pagination();
    }

    pub fn set_delegate(&mut self, d: Box<dyn ItemDelegate>) {
        self.delegate = d;
        self.update_pagination();
    }

    pub fn visible_items(&self) -> Vec<&dyn Item> {
        if self.filter_state != FilterState::Unfiltered {
            self.filtered_items.iter()
                .map(|fi| self.items[fi.orig_index].as_ref())
                .collect()
        } else {
            self.items.iter().map(|i| i.as_ref()).collect()
        }
    }

    pub fn selected_item(&self) -> Option<&dyn Item> {
        let i = self.index();
        let vis = self.visible_items();
        vis.into_iter().nth(i)
    }

    /// Index within the visible items.
    pub fn index(&self) -> usize {
        self.paginator.page * self.paginator.per_page + self.cursor
    }

    /// Index within the unfiltered items.
    pub fn global_index(&self) -> usize {
        let i = self.index();
        if self.filtered_items.is_empty() || i >= self.filtered_items.len() {
            return i;
        }
        self.filtered_items[i].orig_index
    }

    pub fn cursor(&self) -> usize { self.cursor }

    pub fn filter_state(&self) -> FilterState { self.filter_state }
    pub fn filter_value(&self) -> String { self.filter_input.value() }
    pub fn is_filtering(&self) -> bool { self.filter_state == FilterState::Filtering }
    pub fn is_filtered(&self) -> bool  { self.filter_state == FilterState::FilterApplied }

    pub fn matches_for_item(&self, index: usize) -> &[usize] {
        if index < self.filtered_items.len() {
            &self.filtered_items[index].matches
        } else {
            &[]
        }
    }

    pub fn select(&mut self, index: usize) {
        let pp = self.paginator.per_page.max(1);
        self.paginator.page = index / pp;
        self.cursor = index % pp;
    }

    pub fn reset_selected(&mut self) { self.select(0); }

    pub fn reset_filter(&mut self) { self.reset_filtering(); }

    pub fn set_filter_text(&mut self, filter: &str) {
        self.filter_state = FilterState::Filtering;
        self.filter_input.set_value(filter);
        self.apply_filter();
        self.filter_state = FilterState::FilterApplied;
        self.go_to_start();
        self.filter_input.cursor_end();
        self.update_pagination();
        self.update_keybindings();
    }

    pub fn set_filter_state(&mut self, state: FilterState) {
        self.go_to_start();
        self.filter_state = state;
        self.filter_input.cursor_end();
        let _ = self.filter_input.focus();
        self.update_keybindings();
    }

    pub fn set_filtering_enabled(&mut self, v: bool) {
        self.filtering_enabled = v;
        if !v { self.reset_filtering(); }
        self.update_keybindings();
    }

    pub fn set_show_title(&mut self, v: bool)       { self.show_title = v;       self.update_pagination(); }
    pub fn set_show_filter(&mut self, v: bool)      { self.show_filter = v;      self.update_pagination(); }
    pub fn set_show_status_bar(&mut self, v: bool)  { self.show_status_bar = v;  self.update_pagination(); }
    pub fn set_show_pagination(&mut self, v: bool)  { self.show_pagination = v;  self.update_pagination(); }
    pub fn set_show_help(&mut self, v: bool)        { self.show_help = v;        self.update_pagination(); }

    pub fn set_status_bar_item_name(&mut self, singular: &str, plural: &str) {
        self.item_name_singular = singular.into();
        self.item_name_plural   = plural.into();
    }

    pub fn set_size(&mut self, width: usize, height: usize) {
        self.width  = width;
        self.height = height;
        self.help.set_width(width as i32);
        self.update_pagination();
        self.update_keybindings();
    }

    pub fn set_width(&mut self, v: usize)  { self.set_size(v, self.height); }
    pub fn set_height(&mut self, v: usize) { self.set_size(self.width, v); }

    pub fn disable_quit_keybindings(&mut self) {
        self.disable_quit_keybindings = true;
        self.key_map.quit.set_enabled(false);
        self.key_map.force_quit.set_enabled(false);
    }

    pub fn new_status_message(&mut self, s: &str) -> Option<Cmd> {
        self.status_message = s.to_string();
        let lifetime = self.status_message_lifetime;
        Some(tick(lifetime, || StatusTimeoutMsg))
    }

    pub fn start_spinner(&mut self) -> Option<Cmd> {
        self.show_spinner = true;
        Some(self.spinner.tick())
    }

    pub fn stop_spinner(&mut self) {
        self.show_spinner = false;
    }

    pub fn set_spinner(&mut self, s: spinner::Spinner) {
        self.spinner.spinner = s;
    }

    // --- Cursor navigation ----------------------------------------------------

    pub fn cursor_up(&mut self) {
        if self.cursor == 0 {
            if self.paginator.on_first_page() {
                if self.infinite_scrolling { self.go_to_end(); }
                return;
            }
            self.paginator.prev_page();
            self.cursor = self.max_cursor_index();
            return;
        }
        self.cursor -= 1;
    }

    pub fn cursor_down(&mut self) {
        let max = self.max_cursor_index();
        if self.cursor < max {
            self.cursor += 1;
            return;
        }
        if !self.paginator.on_last_page() {
            self.paginator.next_page();
            self.cursor = 0;
            return;
        }
        if self.infinite_scrolling { self.go_to_start(); }
    }

    pub fn go_to_start(&mut self) {
        self.paginator.page = 0;
        self.cursor = 0;
    }

    pub fn go_to_end(&mut self) {
        let last = self.paginator.total_pages.saturating_sub(1);
        self.paginator.page = last;
        self.cursor = self.max_cursor_index();
    }

    pub fn prev_page(&mut self) {
        self.paginator.prev_page();
        let max = self.max_cursor_index();
        self.cursor = self.cursor.min(max);
    }

    pub fn next_page(&mut self) {
        self.paginator.next_page();
        let max = self.max_cursor_index();
        self.cursor = self.cursor.min(max);
    }

    fn max_cursor_index(&self) -> usize {
        let vis = self.visible_items().len();
        self.paginator.items_on_page(vis).saturating_sub(1)
    }

    // --- Update ---------------------------------------------------------------

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        let mut cmds: Vec<Option<Cmd>> = Vec::new();

        // Force quit always works.
        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let km = self.key_map.clone();
            if matches_binding(kp, &km.force_quit) {
                return Some(bubbletea_rs::quit());
            }
        }

        if msg.downcast_ref::<StatusTimeoutMsg>().is_some() {
            self.hide_status_message();
        }

        if self.show_spinner {
            let cmd = self.spinner.update(msg);
            cmds.push(cmd);
        }

        if self.filter_state == FilterState::Filtering {
            cmds.push(self.handle_filtering(msg));
        } else {
            cmds.push(self.handle_browsing(msg));
        }

        bubbletea_rs::batch(cmds)
    }

    fn handle_browsing(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let km = self.key_map.clone();

            if matches_binding(kp, &km.clear_filter) {
                self.reset_filtering();
                return None;
            }
            if matches_binding(kp, &km.quit) {
                return Some(bubbletea_rs::quit());
            }
            if matches_binding(kp, &km.cursor_up) {
                self.cursor_up();
            } else if matches_binding(kp, &km.cursor_down) {
                self.cursor_down();
            } else if matches_binding(kp, &km.prev_page) {
                self.prev_page();
            } else if matches_binding(kp, &km.next_page) {
                self.next_page();
            } else if matches_binding(kp, &km.go_to_start) {
                self.go_to_start();
            } else if matches_binding(kp, &km.go_to_end) {
                self.go_to_end();
            } else if matches_binding(kp, &km.filter) {
                self.hide_status_message();
                if self.filter_input.value().is_empty() {
                    self.filtered_items = self.items_as_filtered();
                }
                self.go_to_start();
                self.filter_state = FilterState::Filtering;
                self.filter_input.cursor_end();
                let cmd = self.filter_input.focus();
                self.update_keybindings();
                return cmd;
            } else if matches_binding(kp, &km.show_full_help)
                   || matches_binding(kp, &km.close_full_help) {
                self.help.show_all = !self.help.show_all;
                self.update_pagination();
            }
        }
        let max = self.max_cursor_index();
        self.cursor = self.cursor.min(max);
        None
    }

    fn handle_filtering(&mut self, msg: &Msg) -> Option<Cmd> {
        let mut cmds: Vec<Option<Cmd>> = Vec::new();

        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let km = self.key_map.clone();

            if matches_binding(kp, &km.cancel_while_filtering) {
                self.reset_filtering();
                self.key_map.filter.set_enabled(true);
                self.key_map.clear_filter.set_enabled(false);
                return None;
            }

            if matches_binding(kp, &km.accept_while_filtering) {
                self.hide_status_message();
                if !self.items.is_empty() {
                    let visible = self.visible_items().len();
                    if visible == 0 {
                        self.reset_filtering();
                    } else {
                        self.filter_input.blur();
                        self.filter_state = FilterState::FilterApplied;
                        self.update_keybindings();
                        if self.filter_input.value().is_empty() {
                            self.reset_filtering();
                        }
                    }
                }
                return bubbletea_rs::batch(cmds);
            }
        }

        let old_value = self.filter_input.value();
        cmds.push(self.filter_input.update(msg));
        let new_value = self.filter_input.value();

        if old_value != new_value {
            self.apply_filter();
            self.key_map.accept_while_filtering.set_enabled(!new_value.is_empty());
        }

        self.update_pagination();

        bubbletea_rs::batch(cmds)
    }

    // --- View -----------------------------------------------------------------

    pub fn view(&self) -> String {
        let mut sections: Vec<String> = Vec::new();
        let mut avail_height = self.height as isize;

        if self.show_title || (self.show_filter && self.filtering_enabled) {
            let v = self.title_view();
            avail_height -= lg_height(&v) as isize;
            sections.push(v);
        }

        if self.show_status_bar {
            let v = self.status_view();
            avail_height -= lg_height(&v) as isize;
            sections.push(v);
        }

        let pagination = if self.show_pagination {
            let p = self.pagination_view();
            avail_height -= lg_height(&p) as isize;
            p
        } else {
            String::new()
        };

        let help_str = if self.show_help {
            let h = self.help_view();
            avail_height -= lg_height(&h) as isize;
            h
        } else {
            String::new()
        };

        let h = avail_height.max(0) as usize;
        let content = Style::new().height(h as i32).render(&[&self.populated_view()]);
        sections.push(content);

        if self.show_pagination && !pagination.is_empty() {
            sections.push(pagination);
        }
        if self.show_help && !help_str.is_empty() {
            sections.push(help_str);
        }

        let refs: Vec<&str> = sections.iter().map(String::as_str).collect();
        join_vertical(LEFT, &refs)
    }

    // --- Internal helpers -----------------------------------------------------

    fn items_as_filtered(&self) -> Vec<FilteredItem> {
        (0..self.items.len()).map(|i| FilteredItem { orig_index: i, matches: Vec::new() }).collect()
    }

    fn apply_filter(&mut self) {
        let term = self.filter_input.value();
        if term.is_empty() || self.filter_state == FilterState::Unfiltered {
            self.filtered_items = self.items_as_filtered();
            return;
        }
        let targets: Vec<String> = self.items.iter()
            .map(|i| i.filter_value().to_string())
            .collect();
        let ranks = (self.filter)(&term, &targets);
        self.filtered_items = ranks.into_iter().map(|r| FilteredItem {
            orig_index: r.index,
            matches: r.matched_indices,
        }).collect();
    }

    fn reset_filtering(&mut self) {
        if self.filter_state == FilterState::Unfiltered { return; }
        self.filter_state = FilterState::Unfiltered;
        self.filter_input.reset();
        self.filtered_items.clear();
        self.update_pagination();
        self.update_keybindings();
    }

    fn hide_status_message(&mut self) {
        self.status_message.clear();
    }

    fn update_keybindings(&mut self) {
        match self.filter_state {
            FilterState::Filtering => {
                self.key_map.cursor_up.set_enabled(false);
                self.key_map.cursor_down.set_enabled(false);
                self.key_map.next_page.set_enabled(false);
                self.key_map.prev_page.set_enabled(false);
                self.key_map.go_to_start.set_enabled(false);
                self.key_map.go_to_end.set_enabled(false);
                self.key_map.filter.set_enabled(false);
                self.key_map.clear_filter.set_enabled(false);
                self.key_map.cancel_while_filtering.set_enabled(true);
                self.key_map.accept_while_filtering.set_enabled(!self.filter_input.value().is_empty());
                self.key_map.quit.set_enabled(false);
                self.key_map.show_full_help.set_enabled(false);
                self.key_map.close_full_help.set_enabled(false);
            }
            _ => {
                let has_items = !self.items.is_empty();
                self.key_map.cursor_up.set_enabled(has_items);
                self.key_map.cursor_down.set_enabled(has_items);
                let has_pages = self.paginator.total_pages > 1;
                self.key_map.next_page.set_enabled(has_pages);
                self.key_map.prev_page.set_enabled(has_pages);
                self.key_map.go_to_start.set_enabled(has_items);
                self.key_map.go_to_end.set_enabled(has_items);
                self.key_map.filter.set_enabled(self.filtering_enabled && has_items);
                self.key_map.clear_filter.set_enabled(self.filter_state == FilterState::FilterApplied);
                self.key_map.cancel_while_filtering.set_enabled(false);
                self.key_map.accept_while_filtering.set_enabled(false);
                self.key_map.quit.set_enabled(!self.disable_quit_keybindings);
                self.key_map.show_full_help.set_enabled(true);
                self.key_map.close_full_help.set_enabled(true);
            }
        }
    }

    fn update_pagination(&mut self) {
        let index = self.index();
        let mut avail = self.height as isize;

        if self.show_title || (self.show_filter && self.filtering_enabled) {
            avail -= lg_height(&self.title_view()) as isize;
        }
        if self.show_status_bar {
            avail -= lg_height(&self.status_view()) as isize;
        }
        if self.show_pagination {
            avail -= lg_height(&self.pagination_view()) as isize;
        }
        if self.show_help {
            avail -= lg_height(&self.help_view()) as isize;
        }

        let item_h = self.delegate.height() + self.delegate.spacing();
        let per_page = if item_h > 0 { (avail.max(0) as usize) / item_h } else { 1 };
        self.paginator.per_page = per_page.max(1);

        let total = self.visible_items().len();
        self.paginator.set_total_pages(total.max(1));

        let pp = self.paginator.per_page.max(1);
        self.paginator.page = index / pp;
        self.cursor = index % pp;

        if self.paginator.total_pages > 0
            && self.paginator.page >= self.paginator.total_pages
        {
            self.paginator.page = self.paginator.total_pages - 1;
        }
    }

    fn spinner_view(&self) -> String {
        if self.show_spinner {
            self.spinner.view()
        } else {
            String::new()
        }
    }

    fn title_view(&self) -> String {
        let mut view = String::new();

        if self.show_filter && self.filter_state == FilterState::Filtering {
            view.push_str(&self.filter_input.view());
        } else if self.show_title {
            let spinner_v = self.spinner_view();
            if !spinner_v.is_empty() {
                view.push_str(&spinner_v);
                view.push(' ');
            }
            view.push_str(&self.styles.title.clone().render(&[&self.title]));
            if self.filter_state != FilterState::Filtering && !self.status_message.is_empty() {
                view.push_str("  ");
                view.push_str(&self.status_message);
                let max_w = self.width.saturating_sub(lipgloss_rs::width(&spinner_v));
                view = truncate(&view, max_w, ELLIPSIS).to_string();
            }
        }

        if view.is_empty() {
            return view;
        }
        self.styles.title_bar.clone().render(&[&view])
    }

    fn status_view(&self) -> String {
        let total_items   = self.items.len();
        let visible_items = self.visible_items().len();
        let item_name = if visible_items == 1 { &self.item_name_singular } else { &self.item_name_plural };
        let items_display = format!("{} {}", visible_items, item_name);

        let status = if self.filter_state == FilterState::Filtering {
            if visible_items == 0 {
                self.styles.status_empty.clone().render(&["Nothing matched"])
            } else {
                items_display
            }
        } else if self.items.is_empty() {
            self.styles.status_empty.clone().render(&[&format!("No {}", self.item_name_plural)])
        } else {
            let mut s = String::new();
            if self.filter_state == FilterState::FilterApplied {
                let f = truncate(self.filter_input.value().trim(), 10, "…");
                s.push_str(&format!("\"{f}\" "));
            }
            s.push_str(&items_display);
            let num_filtered = total_items - visible_items;
            if num_filtered > 0 {
                let dot = self.styles.divider_dot.clone().render(&[&format!(" {} ", BULLET)]);
                let count = self.styles.status_bar_filter_count.clone()
                    .render(&[&format!("{} filtered", num_filtered)]);
                s.push_str(&dot);
                s.push_str(&count);
            }
            s
        };

        self.styles.status_bar.clone().render(&[&status])
    }

    fn pagination_view(&self) -> String {
        if self.paginator.total_pages < 2 { return String::new(); }

        let s = self.paginator.view();
        let s = if lipgloss_rs::width(&s) > self.width {
            let mut p = self.paginator.clone();
            p.r#type = paginator::Type::Arabic;
            self.styles.arabic_pagination.clone().render(&[&p.view()])
        } else {
            s
        };

        let mut style = self.styles.pagination_style.clone();
        if self.delegate.spacing() == 0 && style.get_margin_top() == 0 {
            style = style.margin_top(1);
        }
        style.render(&[&s])
    }

    fn populated_view(&self) -> String {
        let items = self.visible_items();
        if items.is_empty() {
            if self.filter_state == FilterState::Filtering {
                return String::new();
            }
            return self.styles.no_items.clone()
                .render(&[&format!("No {}.", self.item_name_plural)]);
        }

        let (start, end) = self.paginator.get_slice_bounds(items.len());
        let page_items = &items[start..end];

        let mut parts: Vec<String> = Vec::new();
        for (i, item) in page_items.iter().enumerate() {
            let rendered = self.delegate.render(self, i + start, *item);
            parts.push(rendered);
            if i < page_items.len() - 1 {
                for _ in 0..=self.delegate.spacing() {
                    parts.push(String::new());
                }
            }
        }

        let items_on_page = self.paginator.items_on_page(items.len());
        if items_on_page < self.paginator.per_page {
            let n = (self.paginator.per_page - items_on_page)
                * (self.delegate.height() + self.delegate.spacing());
            for _ in 0..n {
                parts.push(String::new());
            }
        }

        parts.join("\n")
    }

    fn help_view(&self) -> String {
        let h_str = self.help.view(&self.key_map);
        self.styles.help_style.clone().render(&[&h_str])
    }
}

// --- help::KeyMap for Model ---------------------------------------------------

impl help::KeyMap for Model {
    fn short_help(&self) -> Vec<&Binding> {
        self.key_map.short_help()
    }
    fn full_help(&self) -> Vec<Vec<&Binding>> {
        self.key_map.full_help()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SimpleItem {
        title: String,
        desc:  String,
    }

    impl SimpleItem {
        fn new(t: &str, d: &str) -> Box<dyn Item> {
            Box::new(Self { title: t.into(), desc: d.into() })
        }
    }

    impl Item for SimpleItem {
        fn filter_value(&self) -> &str { &self.title }
        fn title(&self) -> Option<&str> { Some(&self.title) }
        fn description(&self) -> Option<&str> { Some(&self.desc) }
    }

    fn make_list() -> Model {
        let items: Vec<Box<dyn Item>> = vec![
            SimpleItem::new("Apple",  "A red fruit"),
            SimpleItem::new("Banana", "A yellow fruit"),
            SimpleItem::new("Cherry", "A small red fruit"),
        ];
        let mut m = Model::new(items, Box::new(DefaultDelegate::new()), 40, 20);
        m.show_help = false;
        m
    }

    #[test]
    fn navigation() {
        let mut m = make_list();
        assert_eq!(m.cursor(), 0);
        m.cursor_down();
        assert_eq!(m.cursor(), 1);
        m.cursor_up();
        assert_eq!(m.cursor(), 0);
        m.go_to_end();
        assert_eq!(m.index(), 2);
        m.go_to_start();
        assert_eq!(m.index(), 0);
    }

    #[test]
    fn selected_item() {
        let mut m = make_list();
        m.cursor_down();
        let item = m.selected_item().unwrap();
        assert_eq!(item.filter_value(), "Banana");
    }

    #[test]
    fn filtering() {
        let mut m = make_list();
        m.filter_state = FilterState::Filtering;
        m.filter_input.set_value("an");
        m.apply_filter();
        let vis = m.visible_items();
        // "Banana" contains "an"
        assert!(vis.iter().any(|i| i.filter_value() == "Banana"));
    }

    #[test]
    fn view_renders() {
        let m = make_list();
        let v = m.view();
        assert!(v.contains("Apple") || v.contains("List"));
    }

    #[test]
    fn set_items() {
        let mut m = make_list();
        let new_items: Vec<Box<dyn Item>> = vec![
            SimpleItem::new("Durian", "A spiky fruit"),
        ];
        m.set_items(new_items);
        assert_eq!(m.items().len(), 1);
        assert_eq!(m.items()[0].filter_value(), "Durian");
    }
}
