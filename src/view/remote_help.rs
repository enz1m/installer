//! The remote help menu and its dialogs.

use super::*;
use crate::remote::Kind;
use iced::widget::{column, mouse_area, stack};

/// The ⋮ button for the top of the page, beside the window's close button.
pub(super) fn menu_button(app: &Installer) -> Element<'_, Message> {
    enzui_widgets::toolbar_icon::enz_toolbar_icon("ellipsis-vertical", Message::RemoteMenu)
        .aria_label(app.tr("Remote help"))
        .id(iced::advanced::widget::Id::new("installer-remote-menu"))
        .into_element()
}

/// The open menu over the window, dismissed by a click anywhere else.
pub(super) fn menu_layer<'a>(
    app: &'a Installer,
    below: Element<'a, Message>,
) -> Element<'a, Message> {
    if !app.remote.menu {
        return below;
    }
    let item = |kind: Kind, icon: &'a str, label: &'a str| -> Element<'a, Message> {
        let on = app.remote.access(kind).is_some();
        enzui_widgets::focus_button::focus_button(
            row![
                enz_icon(icon).size(18.0).tint_theme_tone(IconTone::Muted),
                enz_text(label).width(Length::Fill),
                enz_text(if on { app.tr("On") } else { app.tr("Off") })
                    .size(TextSize::Callout)
                    .tone(if on {
                        TextTone::Accent
                    } else {
                        TextTone::Muted
                    })
            ]
            .spacing(12.0)
            .align_y(Alignment::Center),
            Message::RemoteOpen(kind),
        )
        .padding([9.0, 12.0])
        .width(Length::Fill)
        .style_focus(|theme: &iced::Theme, status| {
            use enzui_widgets::focus_button::FocusStatus;
            let p = enzui_widgets::theme_lookup::palette(theme);
            iced::widget::button::Style {
                background: matches!(
                    status,
                    FocusStatus::Hovered | FocusStatus::Pressed | FocusStatus::Focused
                )
                .then(|| p.overlay_hover().into()),
                text_color: p.text,
                border: iced::Border::default().rounded(8.0),
                ..Default::default()
            }
        })
        .into()
    };
    let menu = container(
        column![
            container(
                enz_text(app.tr("Remote help"))
                    .size(TextSize::Caption)
                    .tone(TextTone::Muted)
            )
            .padding([4.0, 12.0]),
            item(Kind::Ssh, "terminal", app.tr("Allow SSH")),
            item(Kind::Vnc, "monitor", app.tr("Allow VNC")),
        ]
        .spacing(2.0),
    )
    .width(240.0)
    .padding(6.0)
    .style(|theme| {
        let p = enzui_widgets::theme_lookup::palette(theme);
        container::Style::default()
            .background(p.surface_elevated)
            .border(iced::Border {
                color: p.border,
                width: 1.0,
                radius: 12.0.into(),
            })
            .shadow(iced::Shadow {
                color: p.shadow,
                offset: iced::Vector::new(0.0, 6.0),
                blur_radius: 18.0,
            })
    });
    stack![
        below,
        mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
        )
        .on_press(Message::RemoteMenuDismiss),
        container(menu)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .padding(iced::Padding {
                top: 46.0,
                right: 44.0,
                bottom: 0.0,
                left: 0.0
            }),
    ]
    .into()
}

pub(super) fn dialog(app: &Installer, kind: Kind) -> Element<'_, Message> {
    let remote = &app.remote;
    let (icon, title, about) = match kind {
        Kind::Ssh => (
            "terminal",
            app.tr("Remote help over SSH"),
            app.tr("Someone on your local network can sign in to this computer to help with the installation."),
        ),
        Kind::Vnc => (
            "monitor",
            app.tr("Remote help over VNC"),
            app.tr("Someone on your local network can see and control this screen to help with the installation."),
        ),
    };
    let mut body = column![header(icon, title, about)].spacing(18.0);
    let access = remote.access(kind);
    if remote.addresses.is_empty() && access.is_none() {
        body = body.push(install_warning(
            app.tr("Connect to a network first").to_owned(),
            app.tr("Remote help works over your local network. Connect to Wi-Fi or plug in a cable, then turn it on here.").to_owned(),
            false,
        ));
        body = body.push(
            row![
                Space::new().width(Length::Fill),
                enz_button(app.tr("Cancel"), Message::RemoteClose)
                    .kind(ButtonKind::Secondary)
                    .into_element(),
                enz_button(app.tr("Open Network"), Message::RemoteNetwork)
                    .icon("wifi")
                    .kind(ButtonKind::Accent)
                    .enabled(app.step < Step::Installing)
                    .into_element(),
            ]
            .spacing(10.0),
        );
        return surface(body);
    }
    let busy = remote.busy == Some(kind);
    let label = match kind {
        Kind::Ssh => app.tr("Allow SSH"),
        Kind::Vnc => app.tr("Allow VNC"),
    };
    let mut toggle = enz_preferences_row(label)
        .icon(if access.is_some() {
            "radio"
        } else {
            "circle-off"
        })
        .subtitle(if busy {
            if access.is_some() {
                app.tr("Turning off…")
            } else {
                app.tr("Turning on…")
            }
        } else if access.is_some() {
            app.tr("On · local network only")
        } else {
            app.tr("Off")
        })
        .control(
            enzui_widgets::switch::switch(access.is_some(), move |on| {
                Message::RemoteSwitch(kind, on)
            })
            .id(iced::advanced::widget::Id::new("installer-remote-switch"))
            .label(label),
        );
    if busy {
        toggle = toggle.enabled(false);
    }
    body = body.push(enz_preferences_group(toggle.into_element()).into_element());
    if let Some(access) = access {
        let address = remote.addresses.first().map_or("", String::as_str);
        let target = match kind {
            Kind::Ssh if access.port == 22 => format!("ssh {}@{address}", access.user),
            Kind::Ssh => format!("ssh -p {} {}@{address}", access.port, access.user),
            Kind::Vnc => format!("{address}:{}", access.port),
        };
        let value = |label: &'static str, value: String| -> Element<'_, Message> {
            row![
                enz_text(app.tr(label)).tone(TextTone::Muted).width(110.0),
                text(value).font(iced::Font::MONOSPACE).size(17.0)
            ]
            .spacing(12.0)
            .align_y(Alignment::Center)
            .into()
        };
        body = body.push(
            container(
                column![
                    value(
                        if kind == Kind::Ssh {
                            "Connect with"
                        } else {
                            "Address"
                        },
                        target
                    ),
                    value("Password", access.password.clone()),
                ]
                .spacing(12.0),
            )
            .padding([16.0, 18.0])
            .width(Length::Fill)
            .style(card_style),
        );
        body = body.push(note(
            "shield-alert",
            if kind == Kind::Ssh {
                app.tr("The helper can act as an administrator. Turn this off when you're done; the password then stops working.")
            } else {
                app.tr("The helper sees and controls this screen. Turn this off when you're done; the password then stops working.")
            },
        ));
    }
    if !remote.error.is_empty() {
        body = body.push(install_warning(
            app.tr("Remote help could not change").to_owned(),
            crate::i18n::translate(&app.localizer, &remote.error),
            true,
        ));
    }
    body = body.push(
        row![
            note(
                "package",
                app.tr("Nothing is kept on the installed system.")
            ),
            Space::new().width(Length::Fill),
            enz_button(app.tr("Done"), Message::RemoteClose)
                .kind(ButtonKind::Accent)
                .into_element(),
        ]
        .spacing(10.0)
        .align_y(Alignment::Center),
    );
    surface(body)
}

fn surface(body: iced::widget::Column<'_, Message>) -> Element<'_, Message> {
    enz_modal_surface(body.into())
        .width(560.0)
        .padding(24.0)
        .into_element()
}
