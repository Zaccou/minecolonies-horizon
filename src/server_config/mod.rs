//! Le fichier de configuration du serveur, lu au lieu d'etre contourne.
//!
//! Java declare quatre reglages dans `ServerConfiguration.java:182-188` :
//! `enablecolonyprotection` (defaut `true`, `:186`), `pvp_mode` (defaut
//! `false`, `:182`), `turnoffexplosionsincolonies` (defaut
//! `DAMAGE_ENTITIES`, `:187`) et `permissioneventbypassminpermlevel`
//! (defaut `2`, `:188`). Le port les portait deja dans
//! [`crate::permissions_api::policy::Config`], mais aucun fichier ne les
//! alimentait : les sites de production passaient `Config::default()`.
//!
//! Ce module declare le fichier (`minecolonies-server.toml`, cote
//! `Server`) via le hook SDK `register_configs`, decode le texte recu par
//! `config_loading` et range le resultat dans un etat statique que
//! [`current`] rend. Une cle absente ou illisible retombe sur le defaut du
//! Java, ligne par ligne : un fichier casse ne fait jamais paniquer le mod.
//! Le crate n'a que `horizon-mod-api` pour dependance, donc le decodage des
//! quatre cles (booleen, enum, entier) est ecrit a la main, sans serde.
//!
//! **Rien de `permissions_api` n'est branche ici** : ce ticket rend la
//! valeur disponible, le branchement des six sites `Config::default()` est
//! le ticket dependant.

use std::sync::Mutex;

use crate::permissions_api::explosions::Explosions;
use crate::permissions_api::policy::Config;

/// Le fichier declare au jeu : `register_configs`, cote `Server`.
pub const FILE: &str = "minecolonies-server.toml";

/// Le texte ecrit quand le fichier manque : les quatre cles de
/// `ServerConfiguration.java:182-188` a leurs valeurs par defaut.
pub const DEFAULT_TEXT: &str = "enablecolonyprotection = true\n\
    pvp_mode = false\n\
    turnoffexplosionsincolonies = \"DAMAGE_ENTITIES\"\n\
    permissioneventbypassminpermlevel = 2\n";

const KEY_PROTECTION: &str = "enablecolonyprotection";
const KEY_PVP: &str = "pvp_mode";
const KEY_EXPLOSIONS: &str = "turnoffexplosionsincolonies";
const KEY_BYPASS_LEVEL: &str = "permissioneventbypassminpermlevel";

/// Les valeurs lues au dernier `config_loading`, ou les defauts du Java
/// tant qu'aucun fichier n'a ete lu. Le litteral repete les defauts de
/// `Config::default()` (`policy.rs:71-80`) parce qu'un `static` ne peut pas
/// appeler `Default::default()`.
static CURRENT: Mutex<Config> = Mutex::new(Config {
    protection: true,
    pvp: false,
    explosions: Explosions::DEFAULT,
    bypass_level: 2,
});

/// Les quatre reglages courants : les valeurs du fichier lu, et les defauts
/// du Java (`ServerConfiguration.java:182-188`) quand le fichier manque,
/// qu'une cle est absente ou que sa valeur est illisible.
pub fn current() -> Config {
    *CURRENT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Declare le fichier du serveur : pousse dans `configs` quand le hook
/// `register_configs` le demande, avec [`DEFAULT_TEXT`] comme texte ecrit
/// quand le fichier manque.
pub fn register_configs(configs: &mut Vec<mod_api::Config>) {
    configs.push(
        mod_api::Config::new(crate::MOD_ID, mod_api::ConfigKind::Server, DEFAULT_TEXT)
            .file(FILE),
    );
}

/// Le texte d'un `config_loading` : le jeu passe les fichiers de tous les
/// mods, donc seuls notre `mod_id` et notre fichier sont lus.
pub fn config_loading(config: &mod_api::ConfigFile) {
    if config.mod_id == crate::MOD_ID && config.file == FILE {
        load_text(&config.text);
    }
}

/// Range le decode d'un texte dans [`CURRENT`]. C'est l'entree que
/// [`config_loading`] appelle une fois le fichier identifie ; les tests la
/// rejouent pour simuler un `config_loading` (`ConfigFile` du SDK est
/// `#[non_exhaustive]`, donc non constructible hors de son crate).
pub(crate) fn load_text(text: &str) {
    *CURRENT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = decode(text);
}

/// Decode le texte d'un fichier : quatre cles, trois formes (booleen,
/// valeur d'enum, entier). Chaque cle illisible garde sa valeur par defaut.
fn decode(text: &str) -> Config {
    let mut config = Config::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_matches(|c| c == '"' || c == '\'');
        let value = value_of(value);
        if key.eq_ignore_ascii_case(KEY_PROTECTION) {
            if let Some(protection) = parse_bool(value) {
                config.protection = protection;
            }
        } else if key.eq_ignore_ascii_case(KEY_PVP) {
            if let Some(pvp) = parse_bool(value) {
                config.pvp = pvp;
            }
        } else if key.eq_ignore_ascii_case(KEY_EXPLOSIONS) {
            // Un nom inconnu est `None` chez `Explosions::from_name` :
            // le defaut `DAMAGE_ENTITIES` (`:187`) reste, sans panne.
            if let Some(explosions) = Explosions::from_name(value) {
                config.explosions = explosions;
            }
        } else if key.eq_ignore_ascii_case(KEY_BYPASS_LEVEL) {
            if let Ok(bypass_level) = value.parse::<i32>() {
                config.bypass_level = bypass_level;
            }
        }
    }
    config
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// La valeur d'une ligne `cle = valeur` : entre guillemets si elle y est
/// (`"DAMAGE_NOTHING"`), sinon le premier mot, commentaire `#` coupe.
fn value_of(raw: &str) -> &str {
    let raw = raw.trim();
    for quote in ['"', '\''] {
        if let Some(rest) = raw.strip_prefix(quote) {
            return match rest.find(quote) {
                Some(end) => &rest[..end],
                None => rest,
            };
        }
    }
    raw.split(|c: char| c.is_whitespace() || c == '#')
        .next()
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_TEXT: &str = "\
        enablecolonyprotection = false\n\
        pvp_mode = true\n\
        turnoffexplosionsincolonies = \"DAMAGE_NOTHING\"\n\
        permissioneventbypassminpermlevel = 4\n";

    const FULL_CONFIG: Config = Config {
        protection: false,
        pvp: true,
        explosions: Explosions::DamageNothing,
        bypass_level: 4,
    };

    #[test]
    fn a_complete_text_reads_the_four_values() {
        // `ServerConfiguration.java:182-188` : booleens, enum et entier lus.
        assert_eq!(decode(FULL_TEXT), FULL_CONFIG);
    }

    #[test]
    fn an_empty_or_partial_text_reads_the_java_defaults() {
        assert_eq!(decode(""), Config::default());
        assert_eq!(
            decode("pvp_mode = true\n"),
            Config {
                pvp: true,
                ..Config::default()
            }
        );
    }

    #[test]
    fn an_unknown_enum_value_reads_the_default_without_panicking() {
        // Ni l'enum inconnu, ni le booleen et l'entier illisibles ne font
        // tomber les autres cles : chacune retombe sur son defaut (`:186-188`).
        let text = "\
            enablecolonyprotection = yes\n\
            pvp_mode = true\n\
            turnoffexplosionsincolonies = \"DAMAGE_SOME\"\n\
            permissioneventbypassminpermlevel = two\n";
        assert_eq!(
            decode(text),
            Config {
                pvp: true,
                ..Config::default()
            }
        );
    }

    #[test]
    fn current_reads_the_values_loaded_by_a_simulated_config_loading() {
        load_text(FULL_TEXT);
        assert_eq!(current(), FULL_CONFIG);
        // Remise en defaut : l'etat statique ne fuit pas vers les autres tests.
        load_text("");
        assert_eq!(current(), Config::default());
    }

    #[test]
    fn the_declared_server_file_carries_the_four_java_defaults() {
        let mut configs = Vec::new();
        register_configs(&mut configs);
        assert_eq!(configs.len(), 1);
        let declared = &configs[0];
        assert_eq!(declared.mod_id, crate::MOD_ID);
        assert_eq!(declared.kind, mod_api::ConfigKind::Server);
        assert_eq!(declared.file, FILE);
        assert_eq!(decode(&declared.default), Config::default());
    }
}
