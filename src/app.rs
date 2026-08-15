// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::Config;
use crate::fl;
use crate::lock_state::LockState;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{futures, window::Id, Limits, Subscription};
use cosmic::prelude::*;
use cosmic::theme;
use cosmic::widget;
use futures::SinkExt;
use std::time::Duration;

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    config: Config,
    config_handler: Option<cosmic_config::Config>,
    lock_state: LockState,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    LockStateUpdated(LockState),
    UpdateConfig(Config),
    ToggleShowNumLock(bool),
    ToggleShowCapsLock(bool),
    ToggleShowScrollLock(bool),
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.system76.CosmicAppletLockKeys";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let config_handler = cosmic_config::Config::new(Self::APP_ID, Config::VERSION).ok();
        let config = config_handler
            .as_ref()
            .and_then(|handler| Config::get_entry(handler).ok())
            .unwrap_or_default();

        let initial_state = LockState::read();

        let app = AppModel {
            core,
            popup: None,
            config,
            config_handler,
            lock_state: initial_state,
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let svg_string = generate_dynamic_svg(
            self.lock_state.num_lock,
            self.lock_state.caps_lock,
            self.lock_state.scroll_lock,
            self.config.show_num_lock,
            self.config.show_caps_lock,
            self.config.show_scroll_lock,
        );

        let icon_handle = widget::icon::from_svg_bytes(svg_string.into_bytes()).symbolic(false);

        self.core
            .applet
            .icon_button_from_handle(icon_handle)
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        // Status section
        let num_status = status_row(fl!("num-lock"), self.lock_state.num_lock);
        let caps_status = status_row(fl!("caps-lock"), self.lock_state.caps_lock);
        let scroll_status = status_row(fl!("scroll-lock"), self.lock_state.scroll_lock);

        let status_section = widget::settings::section()
            .title(fl!("lock-status"))
            .add(num_status)
            .add(caps_status)
            .add(scroll_status);

        // Settings section
        let num_toggle = widget::settings::item(
            fl!("show-num-lock"),
            widget::toggler(self.config.show_num_lock).on_toggle(Message::ToggleShowNumLock),
        );

        let caps_toggle = widget::settings::item(
            fl!("show-caps-lock"),
            widget::toggler(self.config.show_caps_lock).on_toggle(Message::ToggleShowCapsLock),
        );

        let scroll_toggle = widget::settings::item(
            fl!("show-scroll-lock"),
            widget::toggler(self.config.show_scroll_lock).on_toggle(Message::ToggleShowScrollLock),
        );

        let settings_section = widget::settings::section()
            .title(fl!("settings"))
            .add(num_toggle)
            .add(caps_toggle)
            .add(scroll_toggle);

        let content = widget::Column::new()
            .spacing(14)
            .push(status_section)
            .push(settings_section);

        self.core.applet.popup_container(content).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch(vec![
            // Background hardware monitor subscription (polls sysfs every 80ms for instant reaction)
            Subscription::run(|| {
                cosmic::iced::stream::channel(16, move |mut channel: futures::channel::mpsc::Sender<_>| async move {
                    let mut last_state = LockState::read();
                    _ = channel.send(Message::LockStateUpdated(last_state)).await;

                    let mut interval = tokio::time::interval(Duration::from_millis(80));
                    loop {
                        interval.tick().await;
                        let current_state = LockState::read();
                        if current_state != last_state {
                            last_state = current_state;
                            _ = channel.send(Message::LockStateUpdated(current_state)).await;
                        }
                    }
                })
            }),
            // Config watcher subscription
            self.core()
                .watch_config::<Config>(Self::APP_ID)
                .map(|update| Message::UpdateConfig(update.config)),
        ])
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::LockStateUpdated(new_state) => {
                self.lock_state = new_state;
            }
            Message::UpdateConfig(config) => {
                self.config = config;
            }
            Message::ToggleShowNumLock(val) => {
                self.config.show_num_lock = val;
                self.save_config();
            }
            Message::ToggleShowCapsLock(val) => {
                self.config.show_caps_lock = val;
                self.save_config();
            }
            Message::ToggleShowScrollLock(val) => {
                self.config.show_scroll_lock = val;
                self.save_config();
            }
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(360.0)
                        .min_width(280.0)
                        .min_height(180.0)
                        .max_height(600.0);
                    get_popup(popup_settings)
                }
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl AppModel {
    fn save_config(&self) {
        if let Some(ref handler) = self.config_handler {
            _ = self.config.write_entry(handler);
        }
    }
}

fn status_row<'a>(label: String, is_active: bool) -> widget::Row<'a, Message, cosmic::Theme> {
    let status_badge = widget::container(
        widget::text(if is_active {
            fl!("status-on")
        } else {
            fl!("status-off")
        })
        .size(12),
    )
    .padding([2, 8])
    .class(if is_active {
        theme::Container::Primary
    } else {
        theme::Container::Card
    });

    widget::settings::item(label, status_badge)
}

fn generate_dynamic_svg(
    num_lock: bool,
    caps_lock: bool,
    scroll_lock: bool,
    show_num: bool,
    show_caps: bool,
    show_scroll: bool,
) -> String {
    let (num_fill, num_stroke, num_text) = if num_lock {
        ("#48b0f7", "#3894db", "#0f172a")
    } else {
        ("rgba(255, 255, 255, 0.06)", "rgba(255, 255, 255, 0.18)", "rgba(255, 255, 255, 0.4)")
    };

    let (caps_fill, caps_stroke, caps_text) = if caps_lock {
        ("#a6e3a1", "#85cf7e", "#0f172a")
    } else {
        ("rgba(255, 255, 255, 0.06)", "rgba(255, 255, 255, 0.18)", "rgba(255, 255, 255, 0.4)")
    };

    let (scroll_fill, scroll_stroke, scroll_text) = if scroll_lock {
        ("#f9e2af", "#fab387", "#0f172a")
    } else {
        ("rgba(255, 255, 255, 0.06)", "rgba(255, 255, 255, 0.18)", "rgba(255, 255, 255, 0.4)")
    };

    if show_num && !show_caps && !show_scroll {
        format!(
            r#"<svg viewBox="0 0 32 32" width="32" height="32" xmlns="http://www.w3.org/2000/svg">
                <rect x="4" y="4" width="24" height="24" rx="6" ry="6" fill="{num_fill}" stroke="{num_stroke}" stroke-width="1.5" />
                <text x="16" y="21" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="16" fill="{num_text}" text-anchor="middle">1</text>
            </svg>"#
        )
    } else if !show_num && show_caps && !show_scroll {
        format!(
            r#"<svg viewBox="0 0 32 32" width="32" height="32" xmlns="http://www.w3.org/2000/svg">
                <rect x="4" y="4" width="24" height="24" rx="6" ry="6" fill="{caps_fill}" stroke="{caps_stroke}" stroke-width="1.5" />
                <text x="16" y="21" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="15" fill="{caps_text}" text-anchor="middle">A</text>
            </svg>"#
        )
    } else if show_scroll && show_num && show_caps {
        format!(
            r#"<svg viewBox="0 0 52 32" width="52" height="32" xmlns="http://www.w3.org/2000/svg">
                <rect x="2" y="5" width="14" height="22" rx="4" ry="4" fill="{num_fill}" stroke="{num_stroke}" stroke-width="1.2" />
                <text x="9" y="20.5" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="12" fill="{num_text}" text-anchor="middle">1</text>
                <rect x="19" y="5" width="14" height="22" rx="4" ry="4" fill="{caps_fill}" stroke="{caps_stroke}" stroke-width="1.2" />
                <text x="26" y="20.5" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="12" fill="{caps_text}" text-anchor="middle">A</text>
                <rect x="36" y="5" width="14" height="22" rx="4" ry="4" fill="{scroll_fill}" stroke="{scroll_stroke}" stroke-width="1.2" />
                <text x="43" y="20.5" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="12" fill="{scroll_text}" text-anchor="middle">S</text>
            </svg>"#
        )
    } else {
        // Both NumLock & CapsLock (default)
        format!(
            r#"<svg viewBox="0 0 36 32" width="36" height="32" xmlns="http://www.w3.org/2000/svg">
                <rect x="2" y="5" width="15" height="22" rx="4.5" ry="4.5" fill="{num_fill}" stroke="{num_stroke}" stroke-width="1.2" />
                <text x="9.5" y="20.5" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="13" fill="{num_text}" text-anchor="middle">1</text>
                
                <rect x="19" y="5" width="15" height="22" rx="4.5" ry="4.5" fill="{caps_fill}" stroke="{caps_stroke}" stroke-width="1.2" />
                <text x="26.5" y="20.5" font-family="system-ui, -apple-system, sans-serif" font-weight="900" font-size="12" fill="{caps_text}" text-anchor="middle">A</text>
            </svg>"#
        )
    }
}
