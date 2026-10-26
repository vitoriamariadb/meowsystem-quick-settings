// SPDX-License-Identifier: GPL-3.0-only

//! As chaves do applet no cosmic-config (`io.github.meowsystem.AjustesRapidos/v1`).
//! Uma chave ausente aqui é lida do id do upstream, para quem troca o flatpak
//! pelo fork não perder os blocos; a escrita vai só para o id novo.

use cosmic::cosmic_config::{Config, ConfigGet, ConfigSet};
use serde::{Serialize, de::DeserializeOwned};

/// O id do applet de que este é fork: só lido, nunca escrito.
pub const LEGACY_APP_ID: &str = "io.github.DrakRosmann.CosmicExtAppletQuickSettings";

pub fn get<T: DeserializeOwned>(key: &str) -> Option<T> {
    match Config::new(crate::APP_ID, 1).and_then(|c| c.get::<T>(key)) {
        Ok(value) => Some(value),
        Err(_) => legacy(key),
    }
}

pub fn set<T: Serialize>(key: &str, value: T) {
    if let Err(err) = Config::new(crate::APP_ID, 1).and_then(|c| c.set(key, value)) {
        tracing::warn!("cannot save {key}: {err}");
    }
}

/// Lido do arquivo, e não com `Config::new`, que criaria o diretório do
/// upstream em quem nunca o teve.
fn legacy<T: DeserializeOwned>(key: &str) -> Option<T> {
    let path = config_home()?
        .join("cosmic")
        .join(LEGACY_APP_ID)
        .join("v1")
        .join(key);
    parse(&std::fs::read_to_string(path).ok()?)
}

fn parse<T: DeserializeOwned>(text: &str) -> Option<T> {
    ron::from_str(text).ok()
}

pub fn config_home() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|dir| !dir.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config")))
}

/// Uma escolha de ligar e desligar, com o valor de quando nunca foi escolhida.
#[derive(Clone, Copy, Debug)]
pub struct Flag {
    pub key: &'static str,
    pub default: bool,
}

impl Flag {
    pub fn get(self) -> bool {
        get(self.key).unwrap_or(self.default)
    }

    pub fn set(self, value: bool) {
        set(self.key, value);
    }
}

/// Cada escolha de mostrar ou esconder: na barra do painel e no popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opcao {
    ActiveTiles,
    Privacy,
    Notifications,
    Network,
    Volume,
    Peripherals,
    Battery,
    Percentage,
    Sliders,
    Media,
    NotificationList,
}

impl Opcao {
    pub const ALL: [Opcao; 11] = [
        Opcao::ActiveTiles,
        Opcao::Privacy,
        Opcao::Notifications,
        Opcao::Network,
        Opcao::Volume,
        Opcao::Peripherals,
        Opcao::Battery,
        Opcao::Percentage,
        Opcao::Sliders,
        Opcao::Media,
        Opcao::NotificationList,
    ];
    pub const BAR: [Opcao; 8] = [
        Opcao::ActiveTiles,
        Opcao::Privacy,
        Opcao::Notifications,
        Opcao::Network,
        Opcao::Volume,
        Opcao::Peripherals,
        Opcao::Battery,
        Opcao::Percentage,
    ];
    pub const POPUP: [Opcao; 3] = [Opcao::Sliders, Opcao::Media, Opcao::NotificationList];

    /// A chave e se ela é gravada ao contrário (`hide_active_tiles`, do
    /// upstream, é verdadeira para esconder).
    fn chave(self) -> (Flag, bool) {
        let flag = |key, default| Flag { key, default };
        match self {
            Opcao::ActiveTiles => (flag("hide_active_tiles", false), true),
            Opcao::Privacy => (flag("show_privacy", true), false),
            Opcao::Notifications => (flag("show_notifications", true), false),
            Opcao::Network => (flag("show_network", true), false),
            Opcao::Volume => (flag("show_volume", true), false),
            Opcao::Peripherals => (flag("show_peripherals", true), false),
            Opcao::Battery => (flag("show_battery", true), false),
            Opcao::Percentage => (flag("show_battery_percentage", false), false),
            Opcao::Sliders => (flag("show_sliders", true), false),
            Opcao::Media => (flag("show_media", true), false),
            Opcao::NotificationList => (flag("show_notification_list", true), false),
        }
    }

    #[cfg(test)]
    pub fn key(self) -> &'static str {
        self.chave().0.key
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|o| *o == self).unwrap_or(0)
    }

    pub fn load(self) -> bool {
        let (flag, inverted) = self.chave();
        flag.get() != inverted
    }

    pub fn save(self, shown: bool) {
        let (flag, inverted) = self.chave();
        flag.set(shown != inverted);
    }

    pub fn name(self) -> &'static str {
        let t = crate::i18n::strings();
        match self {
            Opcao::ActiveTiles => t.show_active,
            Opcao::Privacy => t.opt_privacy,
            Opcao::Notifications => t.opt_notifications,
            Opcao::Network => t.opt_network,
            Opcao::Volume => t.opt_volume,
            Opcao::Peripherals => t.opt_peripherals,
            Opcao::Battery => t.opt_battery,
            Opcao::Percentage => t.show_percentage,
            Opcao::Sliders => t.opt_sliders,
            Opcao::Media => t.opt_media,
            Opcao::NotificationList => t.opt_notification_list,
        }
    }
}

/// Todas as escolhas, como estão gravadas.
pub fn opcoes() -> [bool; Opcao::ALL.len()] {
    Opcao::ALL.map(Opcao::load)
}

/// Os blocos cujo ícone não vai para a barra quando ligados, por id.
pub const BAR_HIDDEN_TILES: &str = "bar_hidden_tiles";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_os_formatos_que_o_upstream_grava() {
        assert_eq!(parse::<bool>("true"), Some(true));
        assert_eq!(
            parse::<Vec<String>>("[\n    \"wifi\",\n    \"bluetooth\",\n]"),
            Some(vec!["wifi".to_owned(), "bluetooth".to_owned()])
        );
        assert_eq!(parse::<String>("\"large\""), Some("large".to_owned()));
        assert_eq!(parse::<bool>("talvez"), None);
    }

    #[test]
    fn opcoes_tem_chaves_distintas_e_indice_proprio() {
        let mut keys: Vec<_> = Opcao::ALL.iter().map(|o| o.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), Opcao::ALL.len());
        for (i, o) in Opcao::ALL.iter().enumerate() {
            assert_eq!(o.index(), i);
        }
        assert_eq!(Opcao::BAR.len() + Opcao::POPUP.len(), Opcao::ALL.len());
    }
}
