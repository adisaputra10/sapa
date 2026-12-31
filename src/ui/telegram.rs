//! The Telegram page: signing in, the accounts, their chats and one open chat.

mod view;

use egui::{Color32, Margin, TextEdit, Ui, Vec2};

use crate::app::App;
use crate::bidi::TextEditExt as _;
use crate::i18n::{Locale, gettext};
use crate::model::Action;
use crate::telegram::{Command, Stage, normalize_phone};
use crate::theme::{self, Icon};

const FIELD_WIDTH: f32 = 300.0;
/// Telegram's own blue, for its mark.
const BLUE: Color32 = Color32::from_rgb(34, 158, 217);

fn ask(app: &mut App, command: Command) {
    app.actions.push(Action::Telegram(command));
}

pub fn show(app: &mut App, ui: &mut Ui) {
    // The network starts the first time the page is looked at.
    if !app.telegram.started() && app.telegram.error.is_none() && !cfg!(test) {
        let account = app.telegram.account.clone();
        ask(app, Command::Open(account));
    }
    if app.telegram.stage != Stage::Ready {
        sign_in(app, ui);
        return;
    }
    view::show(app, ui);
}

fn entered(ui: &Ui, response: &egui::Response) -> bool {
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// The sign-in screen, in the card WhatsApp's linking uses.
fn sign_in(app: &mut App, ui: &mut Ui) {
    let locale = app.locale;
    let tagline = gettext(locale, "Your Telegram chats, inside Sapa.");
    let head = |ui: &mut Ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 32.0, BLUE);
        theme::paint_icon(ui, Icon::Telegram, rect, 32.0, Color32::WHITE);
    };
    super::login::card_with(
        app,
        ui,
        "telegram-login",
        BLUE,
        head,
        "Telegram",
        &tagline,
        |app, ui| {
            steps(app, ui);
            accounts(app, ui);
        },
    );
}

fn title(app: &App, ui: &mut Ui, title: &str, help: &str) {
    theme::text(ui, title, theme::semibold(16.0), app.palette.text);
    theme::paragraph(ui, help, theme::regular(13.5), app.palette.secondary);
    ui.add_space(8.0);
}

/// One large field. Returns it, so Enter can be told apart.
fn field(ui: &mut Ui, text: &mut String, hint: &str, secret: bool) -> egui::Response {
    let width = ui.available_width().min(FIELD_WIDTH);
    let edit = TextEdit::singleline(text)
        .password(secret)
        .font(theme::regular(17.0))
        .margin(Margin::symmetric(14, 10))
        .align(egui::Align2::CENTER_CENTER)
        .bidi_hint_text(ui, hint, egui::FontSelection::Default)
        .desired_width(width);
    ui.add(edit)
}

fn primary(app: &App, ui: &mut Ui, label: &str, enabled: bool) -> bool {
    ui.add_space(8.0);
    ui.add_enabled_ui(enabled, |ui| {
        theme::pill_button(ui, &app.palette, label, true).clicked()
    })
    .inner
}

fn quiet_link(app: &App, ui: &mut Ui, label: &str) -> bool {
    theme::link(ui, label, theme::medium(13.0), app.palette.accent).clicked()
}

fn steps(app: &mut App, ui: &mut Ui) {
    let locale = app.locale;
    let stage = app.telegram.stage;
    let idle = app.telegram.busy == 0;
    let mut command = None;
    if let Some(error) = &app.telegram.error {
        theme::paragraph(
            ui,
            explain(locale, error),
            theme::regular(13.5),
            app.palette.danger,
        );
        ui.add_space(8.0);
    }
    // The first field of a step takes the keyboard.
    let unfocused = ui.memory(|memory| memory.focused().is_none());
    match stage {
        Stage::Connecting | Stage::Ready => {
            if !idle {
                super::login::busy(ui, BLUE, &gettext(locale, "Connecting to Telegram…"));
            } else {
                if primary(app, ui, &gettext(locale, "Try again"), true) {
                    command = Some(Command::Open(app.telegram.account.clone()));
                }
                if quiet_link(app, ui, &gettext(locale, "Change api_id")) {
                    command = Some(Command::ChangeCredentials);
                }
            }
        }
        Stage::Credentials => {
            title(
                app,
                ui,
                &gettext(locale, "One-time setup"),
                &gettext(
                    locale,
                    "Telegram asks every app for its own api_id and api_hash. After this, signing in only needs your number.",
                ),
            );
            if quiet_link(app, ui, &gettext(locale, "Get them at my.telegram.org")) {
                app.actions
                    .push(Action::OpenUrl("https://my.telegram.org".to_owned()));
            }
            let fields = &mut app.telegram.fields;
            let id = field(ui, &mut fields.api_id, "api_id", false);
            if unfocused {
                id.request_focus();
            }
            let hash = field(ui, &mut fields.api_hash, "api_hash", true);
            let api_id = fields
                .api_id
                .trim()
                .parse::<i32>()
                .ok()
                .filter(|id| *id > 0);
            let api_hash = fields.api_hash.trim().to_owned();
            let ready = idle && api_id.is_some() && !api_hash.is_empty();
            let pressed = primary(app, ui, &gettext(locale, "Continue"), ready);
            if (pressed || entered(ui, &hash))
                && ready
                && let Some(api_id) = api_id
            {
                command = Some(Command::Credentials { api_id, api_hash });
            }
        }
        Stage::Phone => {
            title(
                app,
                ui,
                &gettext(locale, "Sign in with your phone number"),
                &gettext(locale, "Telegram will send you a sign-in code."),
            );
            let response = field(
                ui,
                &mut app.telegram.fields.phone,
                "+62 812 3456 7890",
                false,
            );
            if unfocused {
                response.request_focus();
            }
            let phone = normalize_phone(&app.telegram.fields.phone, locale == Locale::Indonesian);
            let ready = idle && phone.is_some();
            let pressed = primary(app, ui, &gettext(locale, "Send code"), ready);
            if (pressed || entered(ui, &response))
                && ready
                && let Some(phone) = phone
            {
                command = Some(Command::Phone(phone));
            }
        }
        Stage::Code => {
            title(
                app,
                ui,
                &gettext(locale, "Enter the code"),
                &gettext(
                    locale,
                    "Look in the Telegram app on your phone, or in your SMS messages.",
                ),
            );
            let response = field(ui, &mut app.telegram.fields.code, "12345", false);
            if unfocused {
                response.request_focus();
            }
            let code = app.telegram.fields.code.trim().to_owned();
            let ready = idle && !code.is_empty();
            let pressed = primary(app, ui, &gettext(locale, "Sign in"), ready);
            if (pressed || entered(ui, &response)) && ready {
                command = Some(Command::Code(code));
            }
            if quiet_link(app, ui, &gettext(locale, "Change number")) {
                command = Some(Command::ChangeNumber);
            }
        }
        Stage::Password => {
            title(
                app,
                ui,
                &gettext(locale, "Two-step verification"),
                &gettext(locale, "Enter your Telegram password."),
            );
            let response = field(ui, &mut app.telegram.fields.password, "", true);
            if unfocused {
                response.request_focus();
            }
            let password = app.telegram.fields.password.clone();
            let ready = idle && !password.trim().is_empty();
            let pressed = primary(app, ui, &gettext(locale, "Sign in"), ready);
            if (pressed || entered(ui, &response)) && ready {
                command = Some(Command::Password(password));
            }
        }
    }
    if !idle && !matches!(stage, Stage::Connecting | Stage::Ready) {
        ui.add_space(8.0);
        super::login::busy(ui, BLUE, &gettext(locale, "Waiting for Telegram…"));
    }
    if let Some(command) = command {
        ask(app, command);
    }
}

/// The way back, or to another account, while one is signing in.
fn accounts(app: &mut App, ui: &mut Ui) {
    let mut command = None;
    if let Some(back) = app.telegram.adding_from.clone() {
        ui.add_space(16.0);
        if quiet_link(app, ui, &gettext(app.locale, "Cancel")) {
            command = Some(Command::Cancel { back });
        }
    } else if app.telegram.accounts.len() > 1 {
        ui.add_space(16.0);
        for account in &app.telegram.accounts {
            if *account != app.telegram.account {
                let label = gettext(app.locale, "Switch to {name}")
                    .replace("{name}", app.telegram.label(account));
                if quiet_link(app, ui, &label) {
                    command = Some(Command::Open(account.clone()));
                }
            }
        }
    }
    if let Some(command) = command {
        ask(app, command);
    }
}

/// Telegram's error names, said plainly.
fn explain(locale: Locale, error: &str) -> String {
    let message = if error.contains("PHONE_NUMBER_INVALID") {
        "Telegram does not accept that phone number."
    } else if error.contains("PHONE_CODE_INVALID") || error.contains("invalid code") {
        "That code is not right."
    } else if error.contains("PHONE_CODE_EXPIRED") {
        "That code has expired. Ask for a new one."
    } else if error.contains("FLOOD_WAIT") {
        "Too many tries. Wait a while before trying again."
    } else if error.contains("API_ID") {
        "Telegram does not accept that api_id and api_hash."
    } else if error.contains("wrong password") {
        "That password is not right."
    } else {
        return error.to_owned();
    };
    gettext(locale, message).into_owned()
}
