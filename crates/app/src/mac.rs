//! The Mac look's main window (the theme "mac", `assets/themes/mac.toml`, the default on macOS):
//! one bar with the system's own title bar buttons on it, a sidebar in place of the Categories
//! tree's frame, tall list rows, and at the sidebar's foot who made this version and how much
//! memory it uses. Every other theme keeps the classic layout (chrome.rs).
//!
//! Everything here is laid out in English and made where it is on screen (`winui::rect`), as
//! the rest of the main window is.

use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Ui, pos2, vec2};

use crate::chrome::{IconKey, ShellIcons, ToolbarEvent, TreeDrop, TreeEvent, TreeRow};
use crate::icons::Icon;
use crate::winui;

/// The theme's id.
pub const ID: &str = "mac";
/// What this look draws every window at (`scale::device`): the dialogs are laid out for 11 px
/// text, and a Mac's is 13 pt. The sizes below are before it.
pub const ZOOM: f32 = 13.0 / 11.0;
/// The bar over the list, as tall on screen as the system's own (52 points): the title, the buttons, the search box.
pub const BAR_H: f32 = 52.0 / ZOOM;
/// The strip under the list.
pub const STRIP_H: f32 = 26.0;
/// The sidebar as it first is; it is never narrower than [`SIDEBAR_MIN`].
pub const SIDEBAR_W: u32 = 180;
pub const SIDEBAR_MIN: f32 = 148.0;
/// The inspector (the preview pane) as it first is.
pub const INSPECTOR_W: u32 = 222;
/// The sidebar's foot: the credit and the memory in use.
const FOOT_H: f32 = 48.0;
const ROW_H: f32 = 24.0;
/// Room for the system's close, minimize and zoom buttons at the window's left.
#[cfg(target_os = "macos")]
const LIGHTS_W: f32 = 84.0 / ZOOM;
const SEARCH_W: f32 = 140.0;
const BUTTON_W: f32 = 30.0;
const BUTTON_H: f32 = 24.0;
const ARROW_W: f32 = 12.0;

/// Whether the main window is drawn this way now.
pub fn on() -> bool {
    crate::theme::current().id == ID
}

/// The main window's text.
pub fn font() -> FontId {
    FontId::proportional(crate::theme::font_size(11.0))
}
/// Counts, the second line of a row.
pub fn small() -> FontId {
    FontId::proportional(crate::theme::font_size(10.0))
}

/// The baseline of a line of [`font`] in the middle of `top..top + h`.
fn middle(top: f32, h: f32) -> f32 {
    top + (h / 2.0).round() + 4.0
}

/// The first start with this look (macOS): it takes the place of the classic one, unless another
/// theme was chosen; the list shows the columns the look is made for, unless they were changed.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn first_start(loaded: &mut crate::store::Loaded) {
    let s = &mut loaded.settings;
    // Its first version's own widths, given before it was drawn at [`ZOOM`]: the same on screen.
    if s.theme == ID && (s.categories_width, s.preview_width) == (208, 250) {
        (s.categories_width, s.preview_width) = (SIDEBAR_W, INSPECTOR_W);
    }
    if std::mem::replace(&mut s.mac_look_given, true) || s.theme != "classic" {
        return;
    }
    s.theme = ID.into();
    s.categories_width = SIDEBAR_W;
    s.preview_pane = true;
    s.preview_width = INSPECTOR_W;
    let mut list = crate::list::ListState::default();
    if let Some(saved) = loaded.columns.clone() {
        let standard = list.visible;
        list.apply(saved);
        if list.visible != standard {
            return;
        }
    }
    list.mac_columns();
    loaded.columns = Some(list.layout());
}

/// Room to leave at the bar's leading and trailing end for the system's title bar buttons, which
/// are at the window's left in every language's layout; none in full screen.
fn lights(ctx: &egui::Context) -> (f32, f32) {
    #[cfg(target_os = "macos")]
    {
        let full = ctx.input(|i| i.viewport().fullscreen) == Some(true);
        if full {
            (0.0, 0.0)
        } else if winui::rtl() {
            (0.0, LIGHTS_W)
        } else {
            (LIGHTS_W, 0.0)
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = ctx;
        (0.0, 0.0)
    }
}

/// `rc` (English) moves the window when it is dragged, and a double-click does what the system's
/// title bar does.
fn moves_window(ui: &Ui, rc: Rect, key: &str) -> egui::Response {
    let resp = ui.interact(
        winui::rect(rc),
        egui::Id::unique(("mac-bar", key)),
        egui::Sense::click_and_drag(),
    );
    #[cfg(target_os = "macos")]
    {
        use egui::{PointerButton, ViewportCommand};
        let ctx = ui.ctx();
        if resp.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if resp.double_clicked() {
            use crate::chromeapply::DoubleClick;
            match crate::unix::macos_title_double_click() {
                DoubleClick::Maximize => {
                    let filled = crate::dialogs::window_filled(ctx);
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!filled));
                }
                DoubleClick::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                DoubleClick::Nothing => {}
            }
        }
    }
    resp
}

/// What the bar shows besides its buttons.
pub struct Bar<'a> {
    pub title: &'a str,
    /// The sidebar isn't there: the bar starts at the window's edge.
    pub alone: bool,
    /// What the list's names are searched for.
    pub search: &'a mut String,
}

/// The bar over the list, in `rc`: the view's name, `all` the buttons (as [`crate::chrome::toolbar`]
/// takes them, by picture only, their names on hover), those there is no room for in the menu of a
/// "»", and the search box. `keys`: the button that has the keys.
pub fn toolbar(
    ui: &mut Ui,
    rc: Rect,
    bar: Bar<'_>,
    all: &[(Icon, &str, bool, Option<bool>)],
    keys: Option<usize>,
) -> Option<ToolbarEvent> {
    let c = crate::theme::colors();
    let p = ui.painter().clone();
    let mut event = None;
    p.rect_filled(winui::rect(rc), 0.0, c.window);
    winui::fill_l(
        &p,
        rc.left(),
        rc.bottom() - 1.0,
        rc.right() - 1.0,
        rc.bottom() - 1.0,
        c.tree_frame,
    );
    let grip = moves_window(ui, rc, "toolbar");
    winui::expose(
        &grip,
        egui::Role::Toolbar,
        crate::i18n::tc("menu", "Toolbar"),
        true,
        None,
    );
    ui.ctx()
        .accesskit_node_builder(grip.id, |n| n.set_author_id("toolbar"));
    if winui::focus_target(ui.ctx(), grip.id) {
        event = Some(ToolbarEvent::Keys(keys.unwrap_or(0)));
    }
    if grip.secondary_clicked()
        && let Some(at) = grip.interact_pointer_pos()
    {
        event = Some(ToolbarEvent::Context(at));
    }
    let (lead, trail) = lights(ui.ctx());
    let left = rc.left() + if bar.alone { lead.max(14.0) } else { 14.0 };
    let right = rc.right() - trail.max(12.0);

    // The search box at the end, narrower where the window is.
    let search_w = SEARCH_W.min(((right - left) * 0.3).floor());
    let mid = rc.center().y.floor();
    let field = Rect::from_min_max(pos2(right - search_w, mid - 12.0), pos2(right, mid + 12.0));
    search_box(ui, field, bar.search);

    // The buttons before it, then the title in what is left.
    let drops = |i: &Icon| matches!(i, Icon::StartQueue | Icon::StopQueue | Icon::AddTorrent);
    let width = |i: &Icon| BUTTON_W + if drops(i) { ARROW_W } else { 0.0 };
    let end = field.left() - 12.0;
    let room = end - left - 78.0;
    let whole: f32 = all.iter().map(|b| width(&b.0)).sum();
    let mut shows = all.len();
    if whole > room {
        let mut x = BUTTON_W;
        shows = all
            .iter()
            .take_while(|b| {
                x += width(&b.0);
                x <= room
            })
            .count();
    }
    let more = shows < all.len();
    let taken: f32 =
        all[..shows].iter().map(|b| width(&b.0)).sum::<f32>() + if more { BUTTON_W } else { 0.0 };
    let mut x = end - taken;
    let title = FontId::new(
        crate::theme::font_size(13.0),
        winui::tahoma_bold().family.clone(),
    );
    let shown = winui::ellipsize(&p, &title, bar.title, (x - left - 12.0).max(20.0));
    winui::text_font(&p, title, left, mid + 4.5, &shown, c.text);

    let bar_ui = ui.new_child(egui::UiBuilder::new().accessibility_parent(grip.id));
    let stops = shows + usize::from(more);
    let keys = keys.map(|k| k.min(stops.saturating_sub(1)));
    let foot = |x: f32| pos2(winui::mx(x), mid + BUTTON_H / 2.0 + 4.0);
    let mut lefts = Vec::with_capacity(stops);
    for (i, (icon, label, enabled, on)) in all.iter().enumerate().take(shows) {
        let full = crate::i18n::tc("toolbar", label);
        let w = width(icon);
        lefts.push(x);
        let part = Rect::from_min_size(pos2(x, mid - BUTTON_H / 2.0), vec2(w, BUTTON_H));
        let resp = bar_ui
            .interact(
                winui::rect(part),
                egui::Id::unique(("tb", i)),
                winui::pointer_only(),
            )
            .on_hover_text(full);
        winui::expose(&resp, egui::Role::Button, full, *enabled, None);
        if let Some(on) = on {
            use egui::accesskit::Toggled;
            let state = if *on { Toggled::True } else { Toggled::False };
            ui.ctx()
                .accesskit_node_builder(resp.id, |n| n.set_toggled(state));
        }
        if winui::focus_target(ui.ctx(), resp.id) {
            event = Some(ToolbarEvent::Keys(i));
        }
        let past = |q: Pos2| winui::mx(q.x) >= x + BUTTON_W;
        let on_arrow = |q: Option<Pos2>| drops(icon) && q.is_some_and(past);
        let lit = if (*enabled || drops(icon)) && resp.is_pointer_button_down_on() {
            Some(c.toolbar_pressed)
        } else if *on == Some(true) || (resp.hovered() && (*enabled || drops(icon))) {
            Some(c.toolbar_hot)
        } else {
            None
        };
        if let Some(fill) = lit {
            p.rect_filled(winui::rect(part), 6.0, fill);
        }
        let at = Rect::from_center_size(pos2(x + BUTTON_W / 2.0, mid), vec2(16.0, 16.0));
        icon.image_at(*enabled, 16.0 * ui.pixels_per_point())
            .paint_at(ui, winui::rect(at));
        if drops(icon) {
            let head = Rect::from_min_size(pos2(x + BUTTON_W, mid - 2.0), vec2(7.0, 4.0));
            winui::arrow_head(&p, winui::rect(head).min, true, c.text);
        }
        if resp.clicked() {
            if on_arrow(resp.interact_pointer_pos()) {
                event = Some(ToolbarEvent::Drop(i, foot(x)));
            } else if *enabled {
                event = Some(ToolbarEvent::Click(i));
            }
        }
        if resp.secondary_clicked()
            && let Some(at) = resp.interact_pointer_pos()
        {
            event = Some(ToolbarEvent::Context(at));
        }
        if keys == Some(i) && winui::keyboard_in_use(ui.ctx()) {
            winui::focus_ring(&p, winui::rect(part));
        }
        if keys == Some(i) {
            winui::keys_with(ui.ctx(), resp.id);
        }
        x += w;
    }
    if more {
        lefts.push(x);
        let part = Rect::from_min_size(pos2(x, mid - BUTTON_H / 2.0), vec2(BUTTON_W, BUTTON_H));
        let resp = bar_ui.interact(
            winui::rect(part),
            egui::Id::unique(("tb", "more")),
            winui::pointer_only(),
        );
        let name = crate::i18n::tc("menu", "Toolbar");
        winui::expose(&resp, egui::Role::Button, name, true, None);
        if resp.hovered() {
            p.rect_filled(winui::rect(part), 6.0, c.toolbar_hot);
        }
        winui::text_font(&p, font(), x + 11.0, mid + 3.5, "»", c.text);
        if resp.clicked() {
            event = Some(ToolbarEvent::More(shows, foot(x)));
        }
        if keys == Some(shows) {
            winui::keys_with(ui.ctx(), resp.id);
            if winui::keyboard_in_use(ui.ctx()) {
                winui::focus_ring(&p, winui::rect(part));
            }
        }
    }
    if let Some(k) = keys.filter(|_| stops > 0) {
        event = bar_keys(ui, k, stops, shows, all, drops).map_or(event, |e| {
            Some(match e {
                BarKey::To(k) => ToolbarEvent::Keys(k),
                BarKey::Press if k == shows => ToolbarEvent::More(shows, foot(lefts[k])),
                BarKey::Press => ToolbarEvent::Click(k),
                BarKey::Open => ToolbarEvent::Drop(k, foot(lefts[k])),
            })
        });
    }
    event
}

enum BarKey {
    To(usize),
    Press,
    Open,
}

/// The bar's keys while it has them: Left, Right, Home and End move along it, Enter or Space
/// presses the button, Down opens a drop-down's menu.
fn bar_keys(
    ui: &Ui,
    k: usize,
    stops: usize,
    shows: usize,
    all: &[(Icon, &str, bool, Option<bool>)],
    drops: impl Fn(&Icon) -> bool,
) -> Option<BarKey> {
    use egui::{Key, Modifiers};
    let key = |key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    let (next, before) = if winui::rtl() {
        (Key::ArrowLeft, Key::ArrowRight)
    } else {
        (Key::ArrowRight, Key::ArrowLeft)
    };
    if key(next) {
        Some(BarKey::To((k + 1).min(stops - 1)))
    } else if key(before) {
        Some(BarKey::To(k.saturating_sub(1)))
    } else if key(Key::Home) {
        Some(BarKey::To(0))
    } else if key(Key::End) {
        Some(BarKey::To(stops - 1))
    } else if key(Key::Enter) || key(Key::Space) {
        (k == shows || all[k].2).then_some(BarKey::Press)
    } else if k < shows && drops(&all[k].0) && key(Key::ArrowDown) {
        Some(BarKey::Open)
    } else {
        None
    }
}

/// The search box: the list shows the downloads whose name has what is typed. Escape empties it.
fn search_box(ui: &mut Ui, rc: Rect, value: &mut String) {
    let c = crate::theme::colors();
    let p = ui.painter().clone();
    let shown = winui::rect(rc);
    // i18n: placeholder of the search box over the download list (it searches the file names)
    let hint = crate::i18n::t("Search");
    p.rect_filled(shown, 7.0, c.toolbar_hot);
    let inner = Rect::from_min_max(
        pos2(rc.left() + 22.0, rc.top() + 5.0),
        pos2(rc.right() - 8.0, rc.bottom() - 2.0),
    );
    let resp = ui.put(
        winui::rect(inner),
        egui::TextEdit::singleline(value)
            .id(egui::Id::unique("mac-search"))
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .font(font())
            .text_color(c.text)
            .hint_text(egui::RichText::new(hint).color(c.muted).font(font())),
    );
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_label(hint);
        n.set_author_id("search");
    });
    winui::edit_menu(&resp, value, false, false);
    if resp.has_focus() {
        p.rect_stroke(
            shown,
            7.0,
            egui::Stroke::new(2.0, c.accent.gamma_multiply(0.6)),
            egui::StrokeKind::Inside,
        );
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            value.clear();
            resp.surrender_focus();
        }
    }
    let ink = egui::Stroke::new(1.5, c.muted);
    let eye = winui::rect(Rect::from_center_size(
        pos2(rc.left() + 11.0, rc.center().y - 1.0),
        vec2(0.0, 0.0),
    ))
    .min;
    p.circle_stroke(eye, 3.8, ink);
    p.line_segment([eye + vec2(2.8, 2.8), eye + vec2(5.6, 5.6)], ink);
}

/// The sidebar in `rc`, the window's whole height: the Categories tree's nodes `rows` as rounded
/// rows (their events are the tree's), the credit and the memory in use at its foot.
pub fn sidebar(
    ui: &mut Ui,
    rc: Rect,
    rows: &[TreeRow<'_>],
    keys: bool,
    mut drop: Option<&mut TreeDrop<'_>>,
) -> Option<TreeEvent> {
    let c = crate::theme::colors();
    let p = ui.painter().clone();
    let mut event = None;
    p.rect_filled(winui::rect(rc), 0.0, c.tree);
    winui::fill_l(
        &p,
        rc.right() - 1.0,
        rc.top(),
        rc.right() - 1.0,
        rc.bottom() - 1.0,
        c.tree_frame,
    );
    moves_window(
        ui,
        Rect::from_min_size(rc.min, vec2(rc.width(), BAR_H)),
        "sidebar",
    );
    foot(
        ui,
        Rect::from_min_max(
            pos2(rc.left(), rc.bottom() - FOOT_H),
            pos2(rc.right() - 1.0, rc.bottom()),
        ),
    );
    let area = Rect::from_min_max(
        pos2(rc.left(), rc.top() + BAR_H),
        pos2(rc.right() - 1.0, rc.bottom() - FOOT_H - 4.0),
    );
    let tp = p.with_clip_rect(winui::rect(area));

    // Scrolled by whole rows, a newly chosen one brought into view.
    let page = (area.height() / ROW_H).floor().max(1.0);
    let id = egui::Id::unique("mac-sidebar");
    let (mut first, seen) = ui
        .ctx()
        .data(|d| d.get_temp::<(f32, Option<usize>)>(id))
        .unwrap_or_default();
    if ui.rect_contains_pointer(winui::rect(area)) {
        first += winui::wheel_rows(ui, ROW_H, page);
    }
    let chosen = rows.iter().position(|r| r.selected);
    if chosen != seen
        && let Some(s) = chosen.map(|s| s as f32)
    {
        first = first.clamp((s - page + 1.0).max(0.0), s);
    }
    first = first.clamp(0.0, (rows.len() as f32 - page).max(0.0));
    ui.ctx().data_mut(|d| d.insert_temp(id, (first, chosen)));
    let overflows = rows.len() as f32 > page;

    let blank = ui.interact(
        winui::rect(area),
        egui::Id::unique("tree-blank"),
        winui::pointer_only(),
    );
    if blank.secondary_clicked()
        && let (Some(k), Some(at)) = (chosen, blank.interact_pointer_pos())
    {
        event = Some(TreeEvent::Context(k, at));
    }
    winui::expose(
        &blank,
        egui::Role::Tree,
        crate::i18n::t("Categories"),
        true,
        None,
    );
    ui.ctx()
        .accesskit_node_builder(blank.id, |n| n.set_author_id("categories"));
    if winui::focus_target(ui.ctx(), blank.id) {
        event = Some(TreeEvent::Keys(None));
    }
    let rows_ui = ui.new_child(egui::UiBuilder::new().accessibility_parent(blank.id));
    let mut keys_item = blank.id;
    let mut chosen_at = None;
    for (k, r) in rows.iter().enumerate() {
        let top = area.top() + ROW_H * (k as f32 - first.round());
        if top < area.top() || top + ROW_H > area.bottom() + 1.0 {
            continue;
        }
        let row = Rect::from_min_size(
            pos2(area.left() + 8.0, top),
            vec2(
                area.width() - 16.0 - if overflows { 6.0 } else { 0.0 },
                ROW_H,
            ),
        );
        let on_screen = winui::rect(row);
        let target = drop.as_deref_mut().is_some_and(|d| {
            let under = ui
                .input(|i| i.pointer.latest_pos())
                .is_some_and(|at| on_screen.contains(at));
            if under {
                d.over = Some(k);
            }
            under && (d.takes)(k)
        });
        let ink = if target { c.selection_text } else { c.text };
        if target || r.selected {
            let fill = if target {
                c.selection
            } else {
                c.selection_inactive
            };
            tp.rect_filled(on_screen, 6.0, fill);
        }
        let in_by = 15.0 * r.level as f32;
        // The branch's arrow: right when shut, down when open.
        if let Some(open) = r.expander {
            let at = winui::rect(Rect::from_center_size(
                pos2(row.left() + 9.0, row.center().y),
                vec2(0.0, 0.0),
            ))
            .min;
            branch_arrow(&tp, at, open, c.muted);
        }
        let icon = winui::rect(Rect::from_center_size(
            pos2(row.left() + 25.0 + in_by, row.center().y),
            vec2(14.0, 14.0),
        ));
        let blue = if target { c.selection_text } else { c.accent };
        let themed = matches!(r.icon, IconKey::Themed(need, _)
            if crate::themeicons::paint_inked(ui, &tp, need, icon, blue, true));
        if !themed {
            ShellIcons::paint_rect(ui, &tp, &r.icon, icon);
        }
        let count = r.count.map(|n| crate::i18n::integer(n as u64));
        let count_w = count
            .as_ref()
            .map_or(0.0, |n| winui::text_width_font(&tp, small(), n));
        let base = middle(top, ROW_H);
        if let Some(n) = &count {
            let ink = if target { c.selection_text } else { c.muted };
            let x = row.right() - 8.0 - count_w;
            winui::text_font(&tp, small(), x, base - 0.5, n, ink);
        }
        let name = crate::i18n::t(&r.label);
        let x = row.left() + 37.0 + in_by;
        let shown = winui::ellipsize(&tp, &font(), name, row.right() - 14.0 - count_w - x);
        winui::text_font(&tp, font(), x, base, &shown, ink);
        if keys && r.selected && winui::keyboard_in_use(ui.ctx()) {
            winui::focus_ring(&tp, on_screen);
        }

        let resp = rows_ui.interact(
            on_screen,
            egui::Id::unique(("tree-row", k)),
            winui::pointer_only(),
        );
        let said = match &count {
            Some(n) => format!("{name} ({n})"),
            None => name.to_owned(),
        };
        let under = winui::lead_bottom(resp.rect) + vec2(24.0 * winui::fwd(), 0.0);
        if let Some(e) = row_node(ui, &resp, k, r, &said, under) {
            event = Some(e);
        }
        if r.selected {
            chosen_at = Some((k, under));
            keys_item = resp.id;
        }
        if resp.clicked() {
            let on_arrow = resp
                .interact_pointer_pos()
                .is_some_and(|q| winui::mx(q.x) <= row.left() + 17.0);
            event = Some(if on_arrow && r.expander.is_some() {
                TreeEvent::Toggle(k)
            } else {
                TreeEvent::Select(k)
            });
        }
        if resp.double_clicked() && r.expander.is_some() {
            event = Some(TreeEvent::Toggle(k));
        }
        if resp.secondary_clicked()
            && let Some(at) = resp.interact_pointer_pos()
        {
            event = Some(TreeEvent::Context(k, at));
        }
        let resp = if shown == name {
            resp
        } else {
            resp.on_hover_text(name)
        };
        let _ = resp;
    }
    if overflows {
        // Where the rows are in the whole: a thin mark, as the system's own scroll bars rest.
        let all = rows.len() as f32;
        let h = (area.height() * page / all).max(24.0);
        let y = area.top() + (area.height() - h) * first / (all - page).max(1.0);
        let mark = Rect::from_min_size(pos2(area.right() - 7.0, y), vec2(4.0, h));
        tp.rect_filled(winui::rect(mark), 2.0, c.muted.gamma_multiply(0.45));
    }
    if keys {
        winui::keys_with(ui.ctx(), keys_item);
        if let Some((k, at)) = chosen_at
            && ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::SHIFT, egui::Key::F10)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Menu)
            })
        {
            event = Some(TreeEvent::Context(k, at));
        }
    }
    event
}

/// A sidebar row for screen readers: a tree item with its name, level, chosen, open or shut, and
/// what a reader does to it (the Categories tree's own, chrome.rs).
fn row_node(
    ui: &Ui,
    resp: &egui::Response,
    k: usize,
    r: &TreeRow<'_>,
    said: &str,
    under: Pos2,
) -> Option<TreeEvent> {
    use egui::accesskit::Action;
    winui::expose(resp, egui::Role::TreeItem, said, true, None);
    let asked = |a| ui.input(|i| i.has_accesskit_action_request(resp.id, a));
    let (expand, collapse) = (asked(Action::Expand), asked(Action::Collapse));
    let menu = asked(Action::ShowContextMenu);
    let (level, selected, open) = (r.level, r.selected, r.expander);
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_selected(selected);
        n.set_level(level + 1);
        n.add_action(Action::ShowContextMenu);
        if let Some(open) = open {
            n.set_expanded(open);
            n.add_action(if open {
                Action::Collapse
            } else {
                Action::Expand
            });
        }
    });
    if expand || collapse || menu {
        ui.ctx().request_repaint();
    }
    if menu {
        Some(TreeEvent::Context(k, under))
    } else if (expand && open == Some(false)) || (collapse && open == Some(true)) {
        Some(TreeEvent::Toggle(k))
    } else if winui::focus_target(ui.ctx(), resp.id) {
        Some(TreeEvent::Keys(Some(k)))
    } else {
        None
    }
}

fn branch_arrow(p: &egui::Painter, at: Pos2, open: bool, ink: Color32) {
    let pen = egui::Stroke::new(1.5, ink);
    let pts = if open {
        [vec2(-3.5, -1.75), vec2(0.0, 1.75), vec2(3.5, -1.75)]
    } else {
        let d = winui::fwd();
        [
            vec2(-1.75 * d, -3.5),
            vec2(1.75 * d, 0.0),
            vec2(-1.75 * d, 3.5),
        ]
    };
    p.line(pts.iter().map(|d| at + *d).collect(), pen);
}

/// The sidebar's foot: the picture and name of who made this version, and the memory in use.
fn foot(ui: &Ui, rc: Rect) {
    let c = crate::theme::colors();
    let p = ui.painter();
    winui::fill_l(
        p,
        rc.left(),
        rc.top(),
        rc.right() - 1.0,
        rc.top(),
        c.tree_frame,
    );
    let face = Rect::from_center_size(pos2(rc.left() + 24.0, rc.center().y), vec2(28.0, 28.0));
    crate::help::credit_picture(ui, winui::rect(face), CornerRadius::same(14));
    let x = rc.left() + 45.0;
    let room = rc.right() - 8.0 - x;
    let mid = rc.center().y;
    let memory = memory_in_use(ui.ctx()).map(|b| {
        crate::i18n::fmt(
            // i18n: at the foot of the main window's sidebar: how much of the computer's memory the app uses now; {size} e.g. "112 MB"
            crate::i18n::t("Memory: {size}"),
            &[("size", &crate::i18n::ltr(&megabytes(b)))],
        )
    });
    let credit = crate::brand::CREDIT;
    let first = if memory.is_some() {
        mid - 2.5
    } else {
        mid + 4.0
    };
    let shown = winui::ellipsize(p, &font(), credit, room);
    winui::text_font(p, font(), x, first, &shown, c.text);
    if let Some(m) = &memory {
        let shown = winui::ellipsize(p, &small(), m, room);
        winui::text_font(p, small(), x, mid + 10.5, &shown, c.muted);
    }
    let said = memory.map_or(credit.to_owned(), |m| format!("{credit}. {m}"));
    winui::readable(ui, winui::rect(rc), "sidebar-foot", &said);
}

/// "112 MB": whole megabytes, as Activity Monitor counts them.
fn megabytes(bytes: u64) -> String {
    format!(
        "{} MB",
        crate::i18n::integer((bytes + (1 << 19)) / (1 << 20))
    )
}

/// How often the memory is read again while the window has the keys, and while it hasn't.
const EVERY: std::time::Duration = std::time::Duration::from_secs(2);
const EVERY_IDLE: std::time::Duration = std::time::Duration::from_secs(5);

/// The memory in use, read again every few seconds while the window draws; nothing asks for a
/// frame while it is hidden. None where the system isn't asked (Windows, Android).
fn memory_in_use(ctx: &egui::Context) -> Option<u64> {
    use std::time::Instant;
    let id = egui::Id::unique("memory-in-use");
    let every = if ctx.input(|i| i.focused) {
        EVERY
    } else {
        EVERY_IDLE
    };
    let kept = ctx.data(|d| d.get_temp::<(Instant, u64)>(id));
    let (at, bytes) = match kept {
        Some((at, bytes)) if at.elapsed() < every => (at, bytes),
        _ => {
            let now = (Instant::now(), read_memory()?);
            ctx.data_mut(|d| d.insert_temp(id, now));
            now
        }
    };
    ctx.request_repaint_after(
        every.saturating_sub(at.elapsed()) + std::time::Duration::from_millis(20),
    );
    Some(bytes)
}

#[cfg(target_os = "macos")]
fn read_memory() -> Option<u64> {
    crate::unix::macos_memory_footprint()
}

/// Linux: the resident pages (`/proc/self/statm`).
#[cfg(target_os = "linux")]
fn read_memory() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/statm").ok()?;
    Some(text.split(' ').nth(1)?.parse::<u64>().ok()? * 4096)
}

/// Not read elsewhere: the look is macOS's, and the line is left out where it is picked by hand.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn read_memory() -> Option<u64> {
    None
}

/// The Options window's sidebar.
pub const SECTIONS_W: f32 = 154.0;

/// The Options window's sections (page, icon, English name) as a sidebar down the window's
/// leading side, `h` tall: one Tab stop, Up and Down choose. Returns the page chosen.
pub fn sections(
    ui: &mut Ui,
    o: Pos2,
    h: f32,
    all: &[(usize, Icon, &str)],
    page: usize,
) -> Option<usize> {
    let c = crate::theme::colors();
    let p = ui.painter().clone();
    let side = Rect::from_min_size(o, vec2(SECTIONS_W, h));
    p.rect_filled(winui::rect(side), 0.0, c.tree);
    let end = side.right() - 1.0;
    winui::fill_l(&p, end, o.y, end, side.bottom() - 1.0, c.tree_frame);
    let list_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(winui::rect(side))
            .accessibility_role(egui::accesskit::Role::TabList),
    );
    ui.ctx()
        .accesskit_node_builder(list_ui.unique_id(), |n| n.set_size_of_set(all.len()));
    let id = |page: usize| egui::Id::unique(("opt-tab", page));
    let mut chosen = None;
    for (k, (n, icon, label)) in all.iter().enumerate() {
        let top = o.y + 10.0 + 27.0 * k as f32;
        let row = Rect::from_min_size(pos2(o.x + 8.0, top), vec2(SECTIONS_W - 17.0, 25.0));
        let on_screen = winui::rect(row);
        let on = *n == page;
        let sense = if on {
            egui::Sense::click()
        } else {
            winui::pointer_only()
        };
        let name = crate::i18n::t(label);
        let resp = list_ui.interact(on_screen, id(*n), sense);
        winui::expose(&resp, egui::Role::Tab, name, true, Some(on));
        winui::position_in_set(&resp, k, all.len());
        let resp = winui::enter_is_not_a_click(ui, resp);
        if resp.clicked() && !on {
            chosen = Some(*n);
        }
        if on {
            p.rect_filled(on_screen, 6.0, c.selection_inactive);
            winui::keep_keys(ui, &resp, false, true, false);
            if resp.has_focus() {
                let last = all.len() - 1;
                let to = if winui::take_key(ui, egui::Key::ArrowDown) {
                    Some((k + 1).min(last))
                } else if winui::take_key(ui, egui::Key::ArrowUp) {
                    Some(k.saturating_sub(1))
                } else if winui::take_key(ui, egui::Key::Home) {
                    Some(0)
                } else if winui::take_key(ui, egui::Key::End) {
                    Some(last)
                } else {
                    None
                };
                if let Some(to) = to {
                    chosen = Some(all[to].0);
                    // The keys stay on the list: the new section takes the focus.
                    ui.memory_mut(|m| m.request_focus(id(all[to].0)));
                }
            }
        } else if resp.hovered() {
            p.rect_filled(on_screen, 6.0, c.selection_inactive.gamma_multiply(0.45));
        }
        let at = Rect::from_center_size(pos2(row.left() + 16.0, row.center().y), vec2(15.0, 15.0));
        icon.image_at(true, 15.0 * ui.pixels_per_point())
            .paint_at(ui, winui::rect(at));
        let shown = winui::ellipsize(&p, &font(), name, row.width() - 36.0);
        let base = middle(row.top(), row.height());
        let drawn = winui::text_font(&p, font(), row.left() + 30.0, base, &shown, c.text);
        if shown != name {
            winui::full_on_hover(ui, drawn, ("opt-section", *n), name);
        }
        winui::show_focus(ui, &resp, on_screen);
    }
    chosen
}

/// The inspector's bar of a running download's connections, in `rc` (English): what each has
/// brought, in its place in the file.
pub fn segments(p: &egui::Painter, rc: Rect, total: u64, parts: &[(u64, u64)]) {
    let c = crate::theme::colors();
    p.rect_filled(winui::rect(rc), 3.0, c.progress_track);
    if total == 0 {
        return;
    }
    let x = |b: u64| rc.left() + rc.width() * (b.min(total) as f32 / total as f32);
    for &(start, done) in parts {
        let (a, b) = (x(start), x(start.saturating_add(done)));
        let part = Rect::from_min_max(pos2(a, rc.top()), pos2(b.max(a + 1.5), rc.bottom()));
        p.rect_filled(winui::rect(part), 2.0, c.progress_bar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> crate::store::Loaded {
        crate::store::Loaded {
            next_id: 1,
            items: Vec::new(),
            columns: None,
            settings: Default::default(),
            queues: Vec::new(),
        }
    }

    #[test]
    fn the_first_start_takes_the_look_once_and_keeps_a_chosen_theme() {
        let mut l = empty();
        first_start(&mut l);
        assert_eq!(l.settings.theme, ID);
        assert!(l.settings.preview_pane && l.settings.mac_look_given);
        // Classic picked afterwards stays.
        l.settings.theme = "classic".into();
        first_start(&mut l);
        assert_eq!(l.settings.theme, "classic");
        // Another theme was chosen before: untouched.
        let mut l = empty();
        l.settings.theme = "aqua".into();
        first_start(&mut l);
        assert_eq!(l.settings.theme, "aqua");
        assert!(l.columns.is_none());
    }

    #[test]
    fn the_first_versions_widths_are_brought_to_this_zoom_and_others_kept() {
        let mut l = empty();
        l.settings.theme = ID.into();
        l.settings.mac_look_given = true;
        (l.settings.categories_width, l.settings.preview_width) = (208, 250);
        first_start(&mut l);
        let now =
            |l: &crate::store::Loaded| (l.settings.categories_width, l.settings.preview_width);
        assert_eq!(now(&l), (SIDEBAR_W, INSPECTOR_W));
        l.settings.categories_width = 300;
        first_start(&mut l);
        assert_eq!(now(&l), (300, INSPECTOR_W));
    }

    #[test]
    fn columns_changed_before_are_kept() {
        let mut list = crate::list::ListState::default();
        list.visible[crate::list::PEERS] = false;
        let mut l = crate::store::Loaded {
            columns: Some(list.layout()),
            ..empty()
        };
        first_start(&mut l);
        assert!(l.columns == Some(list.layout()));
    }

    #[test]
    fn memory_is_said_in_whole_megabytes() {
        assert_eq!(megabytes(112 * 1024 * 1024 + 1000), "112 MB");
        assert_eq!(megabytes(0), "0 MB");
    }
}
