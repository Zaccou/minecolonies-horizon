//! `IBuildingModuleContainer` : la même chose côté hutte, plus deux identités que Java
//! confond.
//!
//! Java : `api/colony/modules/IBuildingModuleContainer.java` (41 lignes, 4 ajouts),
//! `BuildingEntry.java:194-289` (le `ModuleProducer`), `AbstractBuilding.java:192-219`.
//! Le producteur porte une `key` (« should never change », `:227-230`) et un `id`
//! (`++runtimeIdGenerator`, `:211`) ; le bâtiment range par **id** (`:217`) et sauvegarde
//! par **clé** (`:389`). Les deux sont en bijection sur les 157 déclarations, donc le port
//! garde la clé et **dérive** l'id de son rang dans [`CATALOGUE`] au lieu de tenir deux
//! tables qui peuvent se contredire.

use crate::building::behaviour::modules::{CATALOGUE, Role, modules_of};
use crate::building::Kind;
use crate::colony_buildings::ModuleKey;

use super::container::{Container, Family, ModuleRef, Refusal};

/// Le nombre de producteurs de `BuildingModules.java`, donc le plus grand id possible.
pub const PRODUCER_COUNT: usize = 157;

/// `++runtimeIdGenerator` (`BuildingEntry.java:205`, `:211`), compté dès 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProducerId(pub u16);

/// Un `ModuleProducer` : sa clé de sauvegarde, son id d'exécution, et s'il a un module
/// serveur (`moduleProducer != null`, `:265-268`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Producer {
    pub key: &'static str,
    pub id: ProducerId,
    pub has_server_module: bool,
}

/// Le producteur d'une clé, ou `None` pour une clé que `BuildingModules.java` ne déclare
/// pas.
pub fn producer_of(key: &str) -> Option<Producer> {
    let position = CATALOGUE.iter().position(|known| known.key == key)?;
    producer_at(position as u16 + 1)
}

/// Le producteur d'un rang de déclaration, `1..=157`.
pub fn producer_at(id: u16) -> Option<Producer> {
    let known = CATALOGUE.get(usize::from(id).checked_sub(1)?)?;
    Some(Producer {
        key: known.key,
        id: ProducerId(id),
        has_server_module: !matches!(known.role, Role::View),
    })
}

/// Un module attaché : sa clé et le producteur qui l'a produit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub key: ModuleKey,
    pub producer: ProducerId,
}

impl ModuleRef for Slot {
    fn key(&self) -> &'static str {
        self.key.key()
    }
    /// Un module de bâtiment est un `IBuildingModule` : c'est ce que `getClassType()` rend
    /// pour ce conteneur. Les familles fines sont dans `crate::colony_buildings`.
    fn family(&self) -> Family {
        Family::Any
    }
}

/// Le conteneur d'un bâtiment.
#[derive(Clone, Debug)]
pub struct BuildingContainer {
    class: Kind,
    modules: Container<Slot>,
}

impl BuildingContainer {
    pub fn new(class: Kind) -> BuildingContainer {
        BuildingContainer { class, modules: Container::new(Family::Any) }
    }

    pub fn class(&self) -> Kind {
        self.class
    }

    /// `getModules()`, dans l'ordre d'attachement.
    pub fn modules(&self) -> &[Slot] {
        self.modules.modules()
    }

    pub fn len(&self) -> usize {
        self.modules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }

    /// `registerModule` (`:40`, `AbstractBuilding.java:210-219`) : refusé si la clé est
    /// déjà prise — là où Java journalise et rend la main.
    pub fn register(&mut self, key: ModuleKey) -> Result<(), Refusal> {
        let producer = producer_of(key.key())
            .ok_or_else(|| Refusal::UnknownKey { key: key.key().to_owned() })?;
        self.modules.register(Slot { key, producer: producer.id })
    }

    /// `hasModule(producer)` (`:19`) et `getModule(producer)` (`:26`).
    pub fn by_producer(&self, producer: ProducerId) -> Option<&Slot> {
        self.modules.modules().iter().find(|slot| slot.producer == producer)
    }

    /// `getModule(int id)` (`:33`) : refusé quand l'id ne nomme aucun producteur, là où
    /// Java rend `null` (et où un appelant le déréférence).
    pub fn by_runtime_id(&self, id: u16) -> Result<&Slot, Refusal> {
        self.modules
            .modules()
            .iter()
            .find(|slot| slot.producer.0 == id)
            .ok_or(Refusal::UnknownProducer { id })
    }

    pub fn by_key(&self, key: ModuleKey) -> Option<&Slot> {
        self.modules.get(key.key())
    }

    pub fn keys(&self) -> impl Iterator<Item = ModuleKey> + '_ {
        self.modules.modules().iter().map(|slot| slot.key)
    }

    /// Attache tous les modules de `ModBuildingsInitializer` pour ce genre, dans son ordre
    /// (`BuildingEntry.produceBuilding:139-145`). Refusé dès qu'une clé de la table n'est
    /// pas déclarée : c'est la seule façon de savoir que la table et Java ont divergé.
    pub fn attach_table(&mut self) -> Result<usize, Refusal> {
        let mut attached = 0;
        for key in modules_of(self.class) {
            let known = ModuleKey::from_key(*key)
                .ok_or_else(|| Refusal::UnknownKey { key: (*key).to_owned() })?;
            self.register(known)?;
            attached += 1;
        }
        Ok(attached)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::behaviour::modules::module;

    #[test]
    fn the_runtime_id_is_the_declaration_rank() {
        // `BuildingModules.java:43` déclare `min_stock` en premier, `:635` ferme la liste.
        assert_eq!(producer_of("min_stock").map(|p| p.id), Some(ProducerId(1)));
        assert_eq!(
            producer_of("colony_connections").map(|p| p.id),
            Some(ProducerId(PRODUCER_COUNT as u16))
        );
        assert_eq!(producer_at(0), None, "les identifiants commencent à 1");
        assert_eq!(producer_at(1), producer_of("min_stock"));
    }

    #[test]
    fn the_two_identities_are_in_bijection_over_all_one_hundred_and_fifty_seven() {
        // Si ce test tombe, garder la clé comme identité perd de l'information.
        let mut ids: Vec<u16> = Vec::new();
        for (position, known) in CATALOGUE.iter().enumerate() {
            let producer = producer_of(known.key).expect("toute clé de la table est déclarée");
            assert_eq!(producer.id.0, position as u16 + 1);
            assert_eq!(producer_at(producer.id.0), Some(producer));
            ids.push(producer.id.0);
        }
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), PRODUCER_COUNT);
    }

    #[test]
    fn eight_producers_have_no_server_module_and_they_are_the_eight_views() {
        let without: Vec<&str> = CATALOGUE
            .iter()
            .filter_map(|known| producer_of(known.key))
            .filter(|producer| !producer.has_server_module)
            .map(|producer| producer.key)
            .collect();
        assert_eq!(without.len(), 8, "`moduleProducer` nul, BuildingEntry.java:265-268");
        for key in &without {
            assert_eq!(module(*key).map(|known| known.role), Some(Role::View), "{key}");
        }
    }

    #[test]
    fn a_second_attachment_of_the_same_key_is_refused_and_the_table_keeps_its_order() {
        let mut container = BuildingContainer::new(Kind::BarracksTower);
        assert_eq!(container.attach_table(), Ok(11));
        // Le premier attaché est le module de garde du chevalier : c'est lui que
        // `getFirstModuleOccurance(GuardBuildingModule.class)` rendrait.
        assert_eq!(container.keys().next(), Some(ModuleKey::KnightBarracksWork));
        assert_eq!(container.keys().last(), Some(ModuleKey::StatsModule));
        assert_eq!(
            container.register(ModuleKey::KnightBarracksWork),
            Err(Refusal::Duplicate { key: "knight_barracks_work".to_owned(), held: 11 })
        );
    }

    #[test]
    fn an_unknown_runtime_id_is_refused_instead_of_answered_with_null() {
        let mut container = BuildingContainer::new(Kind::TownHall);
        assert_eq!(container.attach_table(), Ok(1));
        // La mairie ne porte qu'un module : son identifiant d'exécution est le sien, pas
        // celui de `min_stock` (`getModule(int)` interroge `modulesMap`, `:204-207`).
        let hall = producer_of("townhall_settings").expect("déclaré");
        assert_eq!(
            container.by_runtime_id(hall.id.0).map(|slot| slot.key),
            Ok(ModuleKey::TownhallSettings)
        );
        // `AbstractBuilding.java:203-207` rend `null` pour un module qui n'est pas là ;
        // le port nomme l'id.
        assert_eq!(container.by_runtime_id(42), Err(Refusal::UnknownProducer { id: 42 }));
        assert_eq!(container.by_key(ModuleKey::MinStock), None);
        assert_eq!(ModuleKey::StatsModule.key(), "stats_module");
    }

    #[test]
    fn a_kind_with_no_module_attaches_nothing_and_says_so() {
        let mut container = BuildingContainer::new(Kind::MysticalSite);
        assert_eq!(container.attach_table(), Ok(0));
        assert!(container.is_empty());
        assert_eq!(container.class(), Kind::MysticalSite);
        assert_eq!(BuildingContainer::new(Kind::Barracks).len(), 0);
    }

    #[test]
    fn the_five_module_keys_that_open_a_tab_are_declared_producers() {
        // Le raccordement à `crate::ui` : sa table dit quelles clés de module ouvrent un
        // onglet (`ui::MODULE_SCREENS`, 5 clés → 3 écrans). Ce sont des producteurs, donc
        // `AbstractBuildingWindow.java:67-83` peut les trouver — et le conteneur sait les
        // attacher. Un désaccord entre les deux tables casserait ce test.
        assert_eq!(crate::ui::MODULE_SCREENS.len(), 5);
        for &(key, screen) in crate::ui::MODULE_SCREENS {
            assert!(producer_of(key).is_some(), "{key} n'est pas un producteur déclaré");
            assert!(crate::ui::module_screen(key).is_some(), "{key} n'ouvre aucun écran");
            assert!(crate::ui::screen_by_id(screen).is_ok(), "{screen} n'existe pas");
        }
    }
}
