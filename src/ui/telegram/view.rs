//! The signed-in page: the chat list and the open conversation, laid out as
//! Telegram lays them out, in Sapa's colours.

use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, TextEdit,
    TextWrapMode, Ui, UiBuilder, Vec2, pos2, vec2,
};

use super::{BLUE, ask, explain};
use crate::app::App;
use crate::bidi::{self, PainterExt as _, TextEditExt as _};
use crate::i18n::{Locale, gettext};
use crate::telegram::{Chat, Command, Kind, Message, Picture};
use crate::theme::{self, Icon, Palette};
use crate::ui::{glass, widgets};
use crate::util;

const LIST_WIDTH: f32 = 320.0;
const ROW: f32 = 66.0;
const HEADER: f32 = 56.0;
const BUBBLE_MAX: f32 = 480.0;
/// Room for a sender's picture beside their bubbles in a group.
const GUTTER: f32 = 42.0;
const PAD: Vec2 = vec2(11.0, 7.0);
/// Telegram's own green for our bubbles, light and dark.
const OURS_LIGHT: Color32 = Color32::from_rgb(225, 254, 198);
const OURS_DARK: Color32 = Color32::from_rgb(43, 82, 120);

pub(super) fn show(app: &mut App, ui: &mut Ui) {
    let palette = app.palette;
    crate::ui::start_panel(app.locale, "telegram-list")
        .resizable(false)
        .exact_size(LIST_WIDTH)
        .frame(Frame::new().fill(palette.panel).inner_margin(Margin::ZERO))
        .show(ui, |ui| list(app, ui));
    let back = theme::blend(palette.chat, BLUE, 0.08);
    egui::CentralPanel::default()
        .frame(Frame::new().fill(back))
        .show(ui, |ui| conversation(app, ui));
}

fn picture_path(app: &App, picture: Picture) -> Option<std::path::PathBuf> {
    app.telegram
        .pictures
        .get(&picture)
        .map(|fetched| fetched.path.clone())
}

/// One line of text inside `rect`, cut off with an ellipsis.
fn line(ui: &mut Ui, rect: Rect, text: &str, font: egui::FontId, color: Color32) {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.add(bidi::label_widget(
        &child,
        egui::RichText::new(text.replace('\n', " "))
            .font(font)
            .color(color),
        TextWrapMode::Truncate,
    ));
}

/// What stands for a message that is not plain text.
fn kind_name(locale: Locale, kind: &Kind) -> Option<String> {
    let name = |text: &'static str| gettext(locale, text).into_owned();
    Some(match kind {
        Kind::Text => return None,
        Kind::Photo => format!("📷 {}", name("Photo")),
        Kind::Video => format!("🎬 {}", name("Video")),
        Kind::Gif => "GIF".to_owned(),
        Kind::Voice => format!("🎤 {}", name("Voice message")),
        Kind::Audio => format!("🎵 {}", name("Audio")),
        Kind::Document(file) if file.is_empty() => format!("📄 {}", name("Document")),
        Kind::Document(file) => format!("📄 {file}"),
        Kind::Sticker(emoji) => format!("{emoji} {}", name("Sticker")),
        Kind::Contact => format!("👤 {}", name("Contact")),
        Kind::Poll => format!("📊 {}", name("Poll")),
        Kind::Location => format!("📍 {}", name("Location")),
        Kind::Other => name("Unsupported message"),
        Kind::Joined => name("Joined the group"),
        Kind::Pinned => name("Pinned a message"),
        Kind::GroupUpdate => name("Group update"),
    })
}

fn preview(locale: Locale, chat: &Chat) -> String {
    let body = if chat.text.is_empty() {
        kind_name(locale, &chat.kind).unwrap_or_default()
    } else {
        chat.text.clone()
    };
    if chat.outgoing && !body.is_empty() {
        format!("{}: {body}", gettext(locale, "You"))
    } else {
        body
    }
}

/// A frameless icon in a square of its own.
fn tool(ui: &mut Ui, palette: &Palette, icon: Icon, label: &str) -> bool {
    theme::icon_button(ui, icon, 18.0, palette.secondary, palette.text, label).clicked()
}

fn list(app: &mut App, ui: &mut Ui) {
    let locale = app.locale;
    let palette = app.palette;
    Frame::new()
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                theme::text(ui, "Telegram", theme::bold(20.0), palette.text);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tool(ui, &palette, Icon::Refresh, &gettext(locale, "Refresh")) {
                        ask(app, Command::LoadChats);
                        if let Some(chat) = app.telegram.open_chat {
                            ask(app, Command::OpenChat(chat));
                        }
                    }
                });
            });
            accounts(app, ui);
            ui.add_space(4.0);
            let edit = TextEdit::singleline(&mut app.telegram.fields.search)
                .id_salt("telegram-search")
                .margin(Margin::symmetric(14, 8))
                .bidi_hint_text(ui, gettext(locale, "Search"), egui::FontSelection::Default)
                .desired_width(f32::INFINITY);
            ui.add(edit);
        });
    let wanted = app.telegram.fields.search.trim().to_lowercase();
    let mut picked = None;
    egui::ScrollArea::vertical()
        .id_salt("telegram-chats")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let chats = app.telegram.chats.clone();
            for chat in chats
                .iter()
                .filter(|chat| chat.title.to_lowercase().contains(&wanted))
            {
                if row(app, ui, chat) {
                    picked = Some(chat.id);
                }
            }
        });
    if let Some(chat) = picked {
        ask(app, Command::OpenChat(chat));
    }
}

/// The accounts to switch between, and the button that adds one.
fn accounts(app: &mut App, ui: &mut Ui) {
    let palette = app.palette;
    let mut command = None;
    ui.horizontal_wrapped(|ui| {
        if app.telegram.accounts.len() > 1 {
            for account in &app.telegram.accounts {
                let current = *account == app.telegram.account;
                let label = app.telegram.label(account);
                if theme::soft_button(ui, &palette, None, label, current).clicked() && !current {
                    command = Some(Command::Open(account.clone()));
                }
            }
        }
        let add = gettext(app.locale, "Add account");
        if theme::soft_button(ui, &palette, Some(Icon::Plus), &add, false).clicked() {
            command = Some(Command::Open(app.telegram.next_account()));
        }
        let out = gettext(app.locale, "Log out");
        if theme::soft_button(ui, &palette, None, &out, app.telegram.fields.leaving).clicked() {
            app.telegram.fields.leaving = !app.telegram.fields.leaving;
        }
    });
    if app.telegram.fields.leaving {
        let question = gettext(app.locale, "Log out of {name} on this computer?")
            .replace("{name}", app.telegram.label(&app.telegram.account));
        theme::paragraph(ui, question, theme::regular(13.0), palette.text);
        ui.horizontal(|ui| {
            let yes = gettext(app.locale, "Yes, log out");
            if theme::pill_button(ui, &palette, &yes, true).clicked() {
                app.telegram.fields.leaving = false;
                command = Some(Command::Logout);
            }
            let no = gettext(app.locale, "Cancel");
            if theme::pill_button(ui, &palette, &no, false).clicked() {
                app.telegram.fields.leaving = false;
            }
        });
    }
    if let Some(command) = command {
        ask(app, command);
    }
}

/// One chat in the list. True when it was clicked.
fn row(app: &mut App, ui: &mut Ui, chat: &Chat) -> bool {
    let palette = app.palette;
    let locale = app.locale;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, chat.title.as_str()));
    if !ui.is_rect_visible(rect) {
        return response.clicked();
    }
    let selected = app.telegram.open_chat == Some(chat.id);
    let (name, faint) = if selected {
        (Color32::WHITE, Color32::from_white_alpha(220))
    } else {
        (palette.text, palette.secondary)
    };
    let plate = rect.shrink2(vec2(6.0, 1.0));
    if selected {
        ui.painter().rect_filled(plate, 10.0, BLUE);
    } else if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(plate, 10.0, palette.surface_hover);
    }
    let face = Rect::from_min_size(
        pos2(plate.left() + 8.0, rect.center().y - 25.0),
        Vec2::splat(50.0),
    );
    let path = picture_path(app, Picture::Peer(chat.id));
    widgets::paint_avatar(
        ui,
        &palette,
        face,
        &chat.title,
        &chat.id.to_string(),
        path.as_deref(),
    );
    let left = face.right() + 12.0;
    let right = plate.right() - 10.0;
    let stamp = if chat.date > 0 {
        util::chat_stamp(locale, chat.date)
    } else {
        String::new()
    };
    let stamp = ui
        .painter()
        .bidi_layout_no_wrap(stamp, theme::regular(12.0), faint);
    let top = rect.top() + 12.0;
    let stamp_width = stamp.size().x;
    ui.painter()
        .galley(pos2(right - stamp_width, top + 2.0), stamp, faint);
    line(
        ui,
        Rect::from_min_max(pos2(left, top), pos2(right - stamp_width - 8.0, top + 20.0)),
        &chat.title,
        theme::semibold(14.5),
        name,
    );
    let badge_room = if chat.unread > 0 { 34.0 } else { 0.0 };
    line(
        ui,
        Rect::from_min_max(pos2(left, top + 22.0), pos2(right - badge_room, top + 42.0)),
        &preview(locale, chat),
        theme::regular(13.5),
        faint,
    );
    if chat.unread > 0 {
        widgets::unread_indicator_right(
            ui,
            &palette,
            pos2(right, top + 32.0),
            chat.unread,
            false,
            false,
        );
    }
    glass::veil(ui, plate, response.has_focus());
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn conversation(app: &mut App, ui: &mut Ui) {
    let locale = app.locale;
    let palette = app.palette;
    let open = app
        .telegram
        .open_chat
        .and_then(|id| app.telegram.chats.iter().find(|chat| chat.id == id))
        .cloned();
    let error = app.telegram.error.clone();
    let Some(chat) = open else {
        ui.centered_and_justified(|ui| {
            let text = error.map_or_else(
                || gettext(locale, "Pick a chat").into_owned(),
                |error| explain(locale, &error),
            );
            theme::text(ui, text, theme::medium(14.0), palette.secondary);
        });
        return;
    };
    egui::Panel::top("telegram-header")
        .exact_size(HEADER)
        .frame(Frame::new().fill(palette.panel))
        .show(ui, |ui| header(app, ui, &chat));
    egui::Panel::bottom("telegram-composer")
        .frame(
            Frame::new()
                .fill(palette.panel)
                .inner_margin(Margin::symmetric(14, 10)),
        )
        .show(ui, |ui| composer(app, ui, chat.id));
    egui::CentralPanel::default()
        .frame(Frame::new())
        .show(ui, |ui| {
            if let Some(error) = error {
                theme::paragraph(
                    ui,
                    explain(locale, &error),
                    theme::regular(13.0),
                    palette.danger,
                );
            }
            transcript(app, ui, &chat);
        });
}

fn header(app: &mut App, ui: &mut Ui, chat: &Chat) {
    let palette = app.palette;
    let locale = app.locale;
    let rect = ui.max_rect();
    let face = Rect::from_min_size(
        pos2(rect.left() + 14.0, rect.center().y - 20.0),
        Vec2::splat(40.0),
    );
    let path = picture_path(app, Picture::Peer(chat.id));
    widgets::paint_avatar(
        ui,
        &palette,
        face,
        &chat.title,
        &chat.id.to_string(),
        path.as_deref(),
    );
    let left = face.right() + 12.0;
    let title = Rect::from_min_max(
        pos2(left, rect.top() + if chat.group { 8.0 } else { 18.0 }),
        pos2(
            rect.right() - 14.0,
            rect.top() + if chat.group { 28.0 } else { 38.0 },
        ),
    );
    line(ui, title, &chat.title, theme::semibold(15.0), palette.text);
    if chat.group {
        line(
            ui,
            title.translate(vec2(0.0, 20.0)),
            &gettext(locale, "Group"),
            theme::regular(12.5),
            palette.secondary,
        );
    }
    glass::veil(ui, rect, false);
}

fn composer(app: &mut App, ui: &mut Ui, chat: i64) {
    let locale = app.locale;
    let palette = app.palette;
    let idle = app.telegram.busy == 0;
    let mut send = false;
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 52.0).max(80.0);
        let edit = TextEdit::singleline(&mut app.telegram.fields.draft)
            .id_salt("telegram-draft")
            .font(theme::regular(14.5))
            .margin(Margin::symmetric(16, 11))
            .bidi_hint_text(
                ui,
                gettext(locale, "Type a message"),
                egui::FontSelection::Default,
            )
            .desired_width(width - 32.0);
        let response = ui.add(edit);
        if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            send = true;
            response.request_focus();
        }
        let (round, button) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
        let ready = idle && !app.telegram.fields.draft.trim().is_empty();
        let fill = if ready { BLUE } else { palette.surface_hover };
        ui.painter().circle_filled(round.center(), 20.0, fill);
        let tint = if ready { Color32::WHITE } else { palette.dim };
        theme::paint_icon(ui, Icon::Send, round, 18.0, tint);
        let label = gettext(locale, "Send").into_owned();
        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ready, label.as_str()));
        send |= button.clicked();
    });
    let text = app.telegram.fields.draft.trim().to_owned();
    if send && idle && !text.is_empty() {
        app.telegram.fields.draft.clear();
        ask(app, Command::Send { chat, text });
    }
}

/// A short label on its own plate in the middle: a date, or a notice.
fn pill(ui: &mut Ui, palette: &Palette, text: &str) {
    let galley =
        ui.painter()
            .bidi_layout_no_wrap(text.to_owned(), theme::medium(12.0), Color32::WHITE);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let plate = Rect::from_center_size(rect.center(), galley.size() + vec2(20.0, 7.0));
    let fill = if palette.dark {
        Color32::from_black_alpha(110)
    } else {
        Color32::from_black_alpha(70)
    };
    ui.painter().rect_filled(plate, plate.height() / 2.0, fill);
    ui.painter()
        .galley(plate.min + vec2(10.0, 3.5), galley, Color32::WHITE);
}

fn transcript(app: &mut App, ui: &mut Ui, chat: &Chat) {
    let locale = app.locale;
    let palette = app.palette;
    let messages = app.telegram.messages.clone();
    egui::ScrollArea::vertical()
        .id_salt(("telegram-messages", chat.id))
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(8.0);
            if messages.is_empty() && app.telegram.busy == 0 {
                pill(ui, &palette, &gettext(locale, "No messages here yet"));
            }
            let mut day = None;
            for (index, message) in messages.iter().enumerate() {
                let today = util::day_key(message.date);
                let new_day = today != day;
                if new_day {
                    day = today;
                    pill(ui, &palette, &util::day_label(locale, message.date));
                }
                if message.kind.is_notice() {
                    let what = kind_name(locale, &message.kind).unwrap_or_default();
                    let text = if message.from.is_empty() {
                        what
                    } else {
                        format!("{} · {what}", message.from)
                    };
                    pill(ui, &palette, &text);
                    continue;
                }
                let same = |other: &Message| {
                    !other.kind.is_notice()
                        && other.sender == message.sender
                        && other.outgoing == message.outgoing
                        && util::day_key(other.date) == today
                };
                let first = new_day || index == 0 || !same(&messages[index - 1]);
                let last = messages.get(index + 1).is_none_or(|next| !same(next));
                bubble(app, ui, chat, message, first, last);
                if last {
                    ui.add_space(6.0);
                }
            }
            ui.add_space(8.0);
        });
}

/// The colour a sender's name is written in, the same every time.
fn name_color(sender: i64) -> Color32 {
    const COLORS: [Color32; 7] = [
        Color32::from_rgb(204, 90, 74),
        Color32::from_rgb(213, 128, 33),
        Color32::from_rgb(137, 92, 193),
        Color32::from_rgb(63, 153, 47),
        Color32::from_rgb(35, 148, 163),
        Color32::from_rgb(54, 138, 204),
        Color32::from_rgb(199, 85, 139),
    ];
    COLORS[usize::try_from(sender.unsigned_abs() % 7).unwrap_or_default()]
}

/// A picture's size on screen: within the bubble, never enlarged.
fn fit(size: (u32, u32), width: f32) -> Vec2 {
    let size = vec2(size.0.max(1) as f32, size.1.max(1) as f32);
    let scale = (width / size.x).min(360.0 / size.y).min(1.0);
    size * scale
}

fn bubble(app: &mut App, ui: &mut Ui, chat: &Chat, message: &Message, first: bool, last: bool) {
    let palette = app.palette;
    let locale = app.locale;
    let full = ui.available_width();
    let gutter = if chat.group && !message.outgoing {
        GUTTER
    } else {
        0.0
    };
    let room = (full - 28.0 - gutter).clamp(120.0, BUBBLE_MAX) * 0.92;
    let inner = room - 2.0 * PAD.x;

    let fetched = message
        .photo
        .and_then(|id| app.telegram.pictures.get(&Picture::Photo(id)))
        .cloned();
    let picture = fetched.as_ref().map(|fetched| fit(fetched.size, inner));
    // What is written under the picture, or instead of it.
    let label = match &message.kind {
        Kind::Photo if picture.is_some() => None,
        kind => kind_name(locale, kind),
    };
    let body = [
        label,
        (!message.text.is_empty()).then(|| message.text.clone()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n");

    let font = theme::regular(14.5);
    let measure = |text: &str, font: egui::FontId| {
        ui.painter()
            .bidi_layout(text.to_owned(), font, palette.text, inner)
            .size()
    };
    let name = (chat.group && !message.outgoing && first && !message.from.is_empty())
        .then_some(message.from.as_str());
    let name_size = name.map_or(Vec2::ZERO, |name| measure(name, theme::semibold(13.0)));
    let body_size = if body.is_empty() {
        Vec2::ZERO
    } else {
        measure(&body, font.clone())
    };
    let time = util::clock(message.date);
    let time_size = measure(&time, theme::regular(11.0));

    let width = [
        name_size.x,
        body_size.x,
        time_size.x,
        picture.map_or(0.0, |size| size.x),
        46.0,
    ]
    .into_iter()
    .fold(0.0, f32::max)
    .ceil()
    .min(inner);
    let height = name_size.y
        + picture.map_or(0.0, |size| size.y + 4.0)
        + body_size.y
        + time_size.y
        + 2.0 * PAD.y;
    let (row, _) = ui.allocate_exact_size(vec2(full, height), Sense::hover());
    if !ui.is_rect_visible(row) {
        return;
    }
    let size = vec2(width + 2.0 * PAD.x, height);
    let x = if message.outgoing {
        row.right() - 14.0 - size.x
    } else {
        row.left() + 14.0 + gutter
    };
    let plate = Rect::from_min_size(pos2(x, row.top()), size);

    let ours = if palette.dark { OURS_DARK } else { OURS_LIGHT };
    let fill = if message.outgoing {
        ours
    } else {
        palette.panel
    };
    // The corner beside the sender stays square at the end of their run.
    let corner = |tail: bool| if tail { 4 } else { 14 };
    let radius = CornerRadius {
        nw: 14,
        ne: 14,
        sw: corner(last && !message.outgoing),
        se: corner(last && message.outgoing),
    };
    ui.painter()
        .rect(plate, radius, fill, Stroke::NONE, egui::StrokeKind::Inside);

    if gutter > 0.0 && last {
        let face = Rect::from_min_size(
            pos2(row.left() + 10.0, plate.bottom() - 34.0),
            Vec2::splat(34.0),
        );
        let path = picture_path(app, Picture::Peer(message.sender));
        widgets::paint_avatar(
            ui,
            &palette,
            face,
            &message.from,
            &message.sender.to_string(),
            path.as_deref(),
        );
    }

    let mut y = plate.top() + PAD.y;
    let left = plate.left() + PAD.x;
    let mut write = |ui: &mut Ui, text: &str, font: egui::FontId, color: Color32, size: Vec2| {
        let rect = Rect::from_min_size(pos2(left, y), vec2(width, size.y));
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        child.add(bidi::label_widget(
            &child,
            egui::RichText::new(text).font(font).color(color),
            TextWrapMode::Wrap,
        ));
        y += size.y;
    };
    if let Some(name) = name {
        write(
            ui,
            name,
            theme::semibold(13.0),
            name_color(message.sender),
            name_size,
        );
    }
    if let (Some(size), Some(fetched)) = (picture, &fetched) {
        let rect = Rect::from_min_size(pos2(left, plate.top() + PAD.y + name_size.y), size);
        let uri = util::image_uri(&fetched.path);
        crate::image_cache::touch(ui.ctx(), &uri);
        egui::Image::new(uri).corner_radius(10.0).paint_at(ui, rect);
    }
    let pictured = picture.map_or(0.0, |size| size.y + 4.0);
    if !body.is_empty() {
        let rect = Rect::from_min_size(
            pos2(left, plate.top() + PAD.y + name_size.y + pictured),
            vec2(width, body_size.y),
        );
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        child.add(bidi::label_widget(
            &child,
            egui::RichText::new(&body).font(font).color(palette.text),
            TextWrapMode::Wrap,
        ));
    }
    ui.painter().text_at(
        pos2(plate.right() - PAD.x, plate.bottom() - PAD.y),
        Align2::RIGHT_BOTTOM,
        &time,
        theme::regular(11.0),
        palette.secondary,
    );

    let response = ui.interact(
        plate,
        egui::Id::unique(("telegram-message", chat.id, message.id)),
        Sense::click(),
    );
    if !message.text.is_empty() {
        response.context_menu(|ui| {
            if ui.button(gettext(locale, "Copy")).clicked() {
                ui.ctx().copy_text(message.text.clone());
                ui.close();
            }
        });
    }
    glass::veil(ui, plate, false);
}

/// A right-anchored line painted in visual order.
trait TextAt {
    fn text_at(
        &self,
        at: egui::Pos2,
        anchor: Align2,
        text: &str,
        font: egui::FontId,
        color: Color32,
    );
}

impl TextAt for egui::Painter {
    fn text_at(
        &self,
        at: egui::Pos2,
        anchor: Align2,
        text: &str,
        font: egui::FontId,
        color: Color32,
    ) {
        let galley = self.bidi_layout_no_wrap(text.to_owned(), font, color);
        let rect = anchor.anchor_size(at, galley.size());
        self.galley(rect.min, galley, color);
    }
}
