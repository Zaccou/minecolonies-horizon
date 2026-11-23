//! `ISettingKey`: a setting is named by an id **and a class**.
//!
//! Java reference: `ISettingKey.java` (21 lines), its one implementation
//! `SettingKey.java` (67), and the `LinkedHashMap<ISettingKey<?>, ISetting<?>>` both
//! settings modules key their map with (`SettingsModule.java:32`,
//! `SettingsModuleView.java:37`).
//!
//! **The class is half the key.** `SettingKey.equals` compares `type` and `id`
//! (`SettingKey.java:48-60`) and `hashCode` hashes both (`:62-66`), so a
//! `GuardTaskSetting` under `minecolonies:guardtask` and a `BeekeeperCollectionSetting`
//! under the same id are two different keys. That is the whole reason a compound saved
//! by another class is dropped instead of overwritten: `deserializeNBT` rebuilds the key
//! from the class the factory produced plus the saved id and asks
//! `settings.containsKey(settingsKey)` (`SettingsModule.java:66-72`).
//!
//! The port keeps the id **without its namespace**, the way a page declaration does
//! (`page::Decl::id` is `"fertilize"`, the `ResourceLocation` is built from it), and
//! [`SettingKey::resource`] puts the namespace back for a save.

use crate::building_settings_api::{Decl, NAMESPACE, SettingKind};

use super::Refusal;

/// One setting's identity: its class, and its id without the `minecolonies:` prefix.
///
/// Equality is `(kind, id)`, exactly `SettingKey.equals` (`:48-60`); the derive is the
/// Java `equals`/`hashCode` pair and nothing else.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SettingKey {
    pub(super) kind: SettingKind,
    pub(super) id: String,
}

impl SettingKey {
    /// A key from a declared id. The id is a `ResourceLocation` path
    /// (`new ResourceLocation(Constants.MOD_ID, "fertilize")`), so it holds no colon
    /// and is not empty; Java's constructor would throw on either
    /// (`ResourceLocation` requires a non-empty path).
    pub fn new(kind: SettingKind, id: &str) -> Result<SettingKey, Refusal> {
        if id.is_empty() || id.contains(':') {
            return Err(Refusal::MalformedKey { key: id.to_owned() });
        }
        Ok(SettingKey {
            kind,
            id: id.to_owned(),
        })
    }

    /// The key of a page declaration: `Decl` carries the class and the path side by
    /// side, which is `new SettingKey<>(SomeSetting.class, new ResourceLocation(…))`.
    pub fn of(decl: &Decl) -> SettingKey {
        SettingKey {
            kind: decl.kind,
            id: decl.id.to_owned(),
        }
    }

    /// A key read from a save or from the network, where the two halves travel apart:
    /// the id as a `ResourceLocation` string (`SettingsModule.java:63`, `:88`) and the
    /// class as the factory id the compound carries (`:67`).
    ///
    /// Two failures, kept apart because Java treats them in two places: a string that
    /// is not a `ResourceLocation` throws at `:63` (inside the `try`, so the entry
    /// becomes a removed setting), while a well-formed location in another namespace
    /// matches no key at `:68` and is dropped without an exception.
    pub fn parse(saved: &str, kind: SettingKind) -> Result<SettingKey, Refusal> {
        let Some((namespace, path)) = saved.split_once(':') else {
            return Err(Refusal::ForeignKey {
                key: saved.to_owned(),
            });
        };
        if namespace != NAMESPACE {
            return Err(Refusal::ForeignKey {
                key: saved.to_owned(),
            });
        }
        SettingKey::new(kind, path).map_err(|_| Refusal::MalformedKey {
            key: saved.to_owned(),
        })
    }

    pub fn kind(&self) -> SettingKind {
        self.kind
    }

    /// The path side: `fertilize`, not `minecolonies:fertilize`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The `ResourceLocation` a save writes: `"minecolonies:" + id`
    /// (`SettingsModule.java:88`).
    pub fn resource(&self) -> String {
        format!("{NAMESPACE}:{}", self.id)
    }

    /// `SettingKey.equals` in the form a refusal can report: an id this page declares
    /// under another class is **not** this key.
    pub fn admits(&self, declared: SettingKind) -> Result<(), Refusal> {
        if declared == self.kind {
            Ok(())
        } else {
            Err(Refusal::KeyClass {
                id: self.id.clone(),
                declared,
                given: self.kind,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::building_settings_api::{Initial, page_of};
    use crate::colony_buildings::ModuleKey;

    fn guardtask() -> Decl {
        page_of(ModuleKey::GuardSettings)
            .and_then(|page| page.decl("guardtask").copied())
            .expect("the guard page declares guardtask")
    }

    #[test]
    fn the_class_is_half_the_key_so_the_same_id_under_another_class_is_another_key() {
        let task = SettingKey::new(SettingKind::GuardTask, "guardtask").expect("a path");
        let beekeeper = SettingKey::new(SettingKind::BeekeeperCollection, "guardtask");
        assert_ne!(
            Ok(task.clone()),
            beekeeper,
            "same id, two classes: SettingKey.equals answers false (:48-60)"
        );
        assert_eq!(
            task.admits(SettingKind::BeekeeperCollection),
            Err(Refusal::KeyClass {
                id: "guardtask".to_owned(),
                declared: SettingKind::BeekeeperCollection,
                given: SettingKind::GuardTask
            })
        );
        assert_eq!(task.admits(SettingKind::GuardTask), Ok(()));
    }

    #[test]
    fn equal_keys_hash_alike_and_a_different_class_does_not_collide() {
        let mut seen = HashSet::new();
        assert!(seen.insert(SettingKey::new(SettingKind::Bool, "retreat").expect("a path")));
        assert!(
            !seen.insert(SettingKey::new(SettingKind::Bool, "retreat").expect("a path")),
            "the second insert of an equal key changes nothing"
        );
        assert!(
            seen.insert(SettingKey::new(SettingKind::Int, "retreat").expect("a path")),
            "a different class is a different key (hashCode hashes both, :62-66)"
        );
        assert_eq!(seen.len(), 2);
    }

    #[test]
    fn a_declaration_gives_its_class_and_its_path_and_the_namespace_comes_back_for_a_save() {
        let key = SettingKey::of(&guardtask());
        assert_eq!(key.kind(), SettingKind::GuardTask);
        assert_eq!(key.id(), "guardtask");
        assert_eq!(key.resource(), "minecolonies:guardtask");
        assert_eq!(
            SettingKey::parse(&key.resource(), key.kind()),
            Ok(key),
            "the round trip a save makes (SettingsModule.java:63, :88)"
        );
        assert_eq!(
            guardtask().initial,
            Initial::Choice(&[
                "com.minecolonies.core.guard.setting.patrol",
                "com.minecolonies.core.guard.setting.guard",
                "com.minecolonies.core.guard.setting.follow",
                "com.minecolonies.core.guard.setting.patrol_mine",
            ], 0),
            "the declaration this key names is the four-way task list, not a mode"
        );
    }

    #[test]
    fn another_namespace_is_a_valid_location_that_matches_nothing() {
        assert_eq!(
            SettingKey::parse("minecraft:fertilize", SettingKind::Bool),
            Err(Refusal::ForeignKey {
                key: "minecraft:fertilize".to_owned()
            }),
            "`new ResourceLocation(\"minecraft:fertilize\")` builds, then containsKey fails"
        );
        assert_eq!(
            SettingKey::parse("fertilize", SettingKind::Bool),
            Err(Refusal::ForeignKey {
                key: "fertilize".to_owned()
            }),
            "no colon means the default namespace, which is minecraft, not minecolonies"
        );
    }

    #[test]
    fn a_key_that_is_not_a_resource_location_at_all_is_malformed() {
        assert_eq!(
            SettingKey::parse("minecolonies:", SettingKind::Bool),
            Err(Refusal::MalformedKey {
                key: "minecolonies:".to_owned()
            }),
            "an empty path is what ResourceLocation throws on, and Java catches it"
        );
        assert_eq!(
            SettingKey::new(SettingKind::Bool, ""),
            Err(Refusal::MalformedKey {
                key: String::new()
            })
        );
        assert_eq!(
            SettingKey::new(SettingKind::Bool, "minecolonies:retreat"),
            Err(Refusal::MalformedKey {
                key: "minecolonies:retreat".to_owned()
            }),
            "the path side holds no colon; a namespaced string is parsed, not built"
        );
    }
}
