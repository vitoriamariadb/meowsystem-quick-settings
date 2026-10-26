// SPDX-License-Identifier: GPL-3.0-only

mod ajustes;
mod app;
mod audio;
mod bar_spacing;
mod host;
mod i18n;
mod latest;
mod media;
mod notifications;
mod pages;
mod services;
mod tema;
mod tiles;
mod transition;
mod widgets;
mod workspaces;

pub const APP_ID: &str = "io.github.meowsystem.AjustesRapidos";

fn main() -> cosmic::iced::Result {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "warn,meowsystem_quick_settings=info".into()),
        )
        .init();
    cosmic::applet::run::<app::App>(())
}
