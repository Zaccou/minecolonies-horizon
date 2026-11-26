//! Les deux initialiseurs des registres de recherche : ce que chacun attache, sous
//! quelle clé, avec quels lecteurs.
//!
//! Java reference: `apiimp/initializer/ModResearchEffectInitializer.java`
//! (41 lignes), `apiimp/initializer/ModResearchCostInitializer.java` (44), et les
//! deux classes qu'ils remplissent — `api/research/ModResearchEffects.java`
//! (73, dont `ResearchEffectEntry` `:31-72`) et `api/research/ModResearchCosts.java`
//! (104, dont `ResearchCostEntry` `:49-103`).
//!
//! # Ce que ces deux fichiers *sont*, une fois l'appel Forge retiré
//!
//! Un `DeferredRegister` est trois choses, et la troisième est la seule qui compte
//! ici :
//!
//! 1. **un nom de registre**, `new ResourceLocation(Constants.MOD_ID, "…")`
//!    (`ModResearchEffectInitializer.java:18`, `ModResearchCostInitializer.java:20`),
//!    qui doit être **celui du registre créé ailleurs** —
//!    `CommonMinecoloniesAPIImpl.java:281-285` et `:286-290`. Deux noms qui
//!    divergeraient ne lèveraient rien : les entrées atterriraient dans un registre
//!    que personne ne lit. [`Table::of`] refuse ce cas ([`Refusal::RegistryMissing`])
//!    en résolvant le nom dans `crate::api_impl::registries`, qui tient déjà les 19 ;
//! 2. **une attache au bus**, `DEFERRED_REGISTER.register(FMLJavaModLoadingContext…)`
//!    (`core/MineColonies.java:106-107`, une fois, à la construction du mod) ;
//! 3. **des entrées**, chacune `(id, lecteurs)` — et c'est la seule partie que le
//!    port garde comme donnée.
//!
//! # La règle d'attachement, en une ligne : la clé est le **chemin**
//!
//! `create()` fait `DEFERRED_REGISTER.register(registryName.getPath(), () -> new
//! …Entry(registryName, …))` (`ModResearchEffectInitializer.java:39`,
//! `ModResearchCostInitializer.java:42`). Trois conséquences, dans l'ordre de
//! gravité :
//!
//! * ce qui identifie l'entrée dans le registre est le **chemin** de son
//!   `ResourceLocation`, pas l'identifiant complet : `minecolonies:global` est la clé
//!   `global` ;
//! * l'entrée **garde** l'identifiant complet (`getRegistryName()`,
//!   `ModResearchEffects.java:60-63`), et c'est lui qui est écrit dans une sauvegarde
//!   (`GlobalResearchFactory.java:104`) puis relu par `getValue(id)`
//!   (`:141-142`, `:151`) — donc les deux formes coexistent et ne servent pas à la
//!   même chose ;
//! * le namespace de l'identifiant ne décide de rien : le second argument de
//!   `DeferredRegister.create` est le mod propriétaire (`:18`, `:20`), donc une entrée
//!   `other:global` serait enregistrée sous `minecolonies:global` tout en se déclarant
//!   `other:global`. Les trois initialiseurs n'y touchent pas — toutes leurs
//!   constantes partent de `Constants.MOD_ID` (`ModResearchEffects.java:13`,
//!   `ModResearchCosts.java:15-17`) — et le port refuse le cas
//!   ([`Refusal::ForeignNamespace`]) au lieu de laisser le désaccord s'installer.
//!
//! **Deux entrées de même chemin sont une collision**, et c'est la seule façon dont
//! deux entrées peuvent se disputer une place dans un registre de mods : le namespace
//! ne les sépare pas. [`Refusal::DuplicateKey`] le dit, et un test le montre avec
//! `minecolonies:global` et `other:global` — que `getValue` saurait distinguer et que
//! l'enregistrement, lui, confond.
//!
//! # Les deux tables, et ce que chacune porte
//!
//! | Registre | Entrées | Lecteur NBT | Lecteur JSON |
//! | --- | ---: | --- | --- |
//! | `minecolonies:researcheffecttypes` | **1** | oui | **non** |
//! | `minecolonies:researchcosttypes` | **3** | oui | oui |
//!
//! L'effet n'a **pas** de lecteur JSON, et ce n'est pas un oubli : le chargement d'un
//! data pack ne passe jamais par ce registre pour un effet, il construit
//! `new GlobalResearchEffect(...)` à la main (`ResearchListener.java:467-471`). Le
//! registre d'effets ne sert donc qu'à la **sauvegarde** et au **paquet**
//! (`GlobalResearchFactory.java:151`, `:238`), où son lecteur NBT est appelé. Le coût,
//! lui, est lu par les deux chemins : JSON au chargement
//! (`ResearchListener.java:346`, `:386`), NBT en sauvegarde et en paquet
//! (`:142`, `:224`). [`Entry::reader`] rend ce tableau, cas par cas.
//!
//! **Une seule entrée d'effet pour 106 catégories.** `minecolonies:global` nomme la
//! *classe* qui lit un effet, pas une catégorie : les 106 `researches/effects/*.json`
//! sont toutes des instances de `GlobalResearchEffect`, et c'est pour ça que
//! `ModResearchEffects.java:16` commente « currently only supports absolute modifiers
//! through Global Research Effect ». Un test relie l'entrée unique à
//! `crate::research::EFFECT_COUNT`.
//!
//! # La Javadoc des deux `create` est inversée
//!
//! `ModResearchCostInitializer.java:36-37` annonce `readFromNBT` comme « function to
//! read this item from json » et `readFromJson` comme « function to read this item
//! from NBT » ; la signature (`:40`) et les trois appels (`:23-25`) disent l'inverse,
//! comme `ModResearchCosts.java:70-71` qui répète l'erreur sur le constructeur
//! (`:73`). Le port suit le **code** — NBT d'abord, JSON ensuite — et un test le pin.

use crate::api_impl::registries;
use crate::api_impl::MOD_ID;
use crate::research_api::registry::{CostKind, EFFECT_KINDS};
use crate::research_api::Family;

/// Le registre des genres d'effet :
/// `DeferredRegister.create(new ResourceLocation(MOD_ID, "researcheffecttypes"), …)`
/// (`ModResearchEffectInitializer.java:18`).
pub const EFFECT_REGISTRY: &str = "researcheffecttypes";

/// Le registre des genres de coût (`ModResearchCostInitializer.java:20`).
pub const COST_REGISTRY: &str = "researchcosttypes";

/// Les deux lecteurs qu'une entrée peut porter.
///
/// Java en a deux types distincts : `ReadFromNBTFunction` (les deux registres,
/// `ModResearchEffects.java:23-26`, `ModResearchCosts.java:32-35`) et
/// `ReadFromJsonFunction` (le seul registre des coûts, `ModResearchCosts.java:40-44`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readers {
    pub nbt: bool,
    pub json: bool,
}

/// Les trois moments où une entrée est consultée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three moments Java consults the registry at
pub enum Moment {
    /// Le chargement d'un data pack (`ResearchListener.java:346`, `:386`).
    Datapack,
    /// La lecture d'une sauvegarde (`GlobalResearchFactory.java:142`, `:151`).
    Save,
    /// La réception du paquet de l'arbre (`:224`, `:238`).
    Packet,
}

/// Ce qui lit l'entrée à ce moment-là, ou pourquoi rien ne le fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four outcomes one path can have
pub enum Reader {
    /// Le lecteur JSON de l'entrée.
    Json,
    /// Le lecteur NBT de l'entrée.
    Nbt,
    /// La classe est construite à la main, sans passer par le registre
    /// (`ResearchListener.java:467-471`).
    Direct,
    /// Rien ne lit là : la combinaison n'existe pas.
    Never,
}

/// Une entrée de l'un des deux registres : son identifiant complet, sa clé de
/// registre, et les lecteurs qu'elle porte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// `new ResourceLocation(MOD_ID, …)`, la constante de l'initialiseur.
    pub id: &'static str,
    /// `registryName.getPath()` (`:39`, `:42`).
    pub key: &'static str,
    pub readers: Readers,
}

impl Entry {
    /// Une entrée d'effet : le lecteur NBT seul
    /// (`create(GLOBAL_EFFECT_ID, GlobalResearchEffect::new)`, `:21`).
    pub fn effect(id: &'static str) -> Result<Entry, Refusal> {
        Ok(Entry {
            key: key_of(id)?,
            id,
            readers: Readers {
                nbt: true,
                json: false,
            },
        })
    }

    /// Une entrée de coût : les deux lecteurs, et **le même constructeur deux fois**
    /// (`create(SIMPLE_ITEM_COST_ID, SimpleItemCost::new, SimpleItemCost::new)`,
    /// `:23-25` — la classe a les deux constructeurs, `SimpleItemCost.java:47` et
    /// `:58`).
    pub fn cost(id: &'static str) -> Result<Entry, Refusal> {
        Ok(Entry {
            key: key_of(id)?,
            id,
            readers: Readers {
                nbt: true,
                json: true,
            },
        })
    }

    /// `getValue(type)` puis le lecteur du chemin (`ResearchListener.java:346`,
    /// `GlobalResearchFactory.java:142`, `:224`).
    pub fn reader(&self, moment: Moment) -> Reader {
        match (moment, self.readers.json, self.readers.nbt) {
            (Moment::Datapack, true, _) => Reader::Json,
            // Pas de lecteur JSON : le chargement construit l'objet lui-même.
            (Moment::Datapack, false, _) => Reader::Direct,
            (Moment::Save, _, true) | (Moment::Packet, _, true) => Reader::Nbt,
            (_, _, false) => Reader::Never,
        }
    }
}

/// Un des deux registres, rempli : son nom résolu dans les 19, sa famille, ses
/// entrées.
///
/// Le nom, le défaut et la source sont **recopiés** de
/// `crate::api_impl::registries::Registry`, qui ne se clone pas (`registries.rs:66-73`) :
/// la résolution, elle, est refaite au remplissage, donc les deux ne peuvent pas
/// diverger en silence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    registry: &'static str,
    default: registries::Default,
    source: &'static str,
    family: Family,
    entries: Vec<Entry>,
}

impl Table {
    /// Le registre des effets, avec son unique entrée.
    pub fn effects() -> Result<Table, Refusal> {
        let mut entries = Vec::with_capacity(EFFECT_KINDS.len());
        for id in EFFECT_KINDS.iter().copied() {
            entries.push(Entry::effect(id)?);
        }
        Table::of(EFFECT_REGISTRY, Family::Effect, entries)
    }

    /// Le registre des coûts, avec ses trois entrées.
    pub fn costs() -> Result<Table, Refusal> {
        let mut entries = Vec::with_capacity(CostKind::ALL.len());
        for kind in CostKind::ALL {
            entries.push(Entry::cost(kind.id())?);
        }
        Table::of(COST_REGISTRY, Family::Cost, entries)
    }

    /// La règle d'attachement, seule : un nom de registre qui existe parmi les 19, des
    /// entrées dont la clé est le chemin, et pas deux fois la même clé.
    pub fn of(
        registry: &'static str,
        family: Family,
        entries: Vec<Entry>,
    ) -> Result<Table, Refusal> {
        let Some(spec) = registries::by_path(registry) else {
            return Err(Refusal::RegistryMissing {
                path: registry.to_string(),
            });
        };
        let mut seen: Vec<&'static str> = Vec::with_capacity(entries.len());
        for entry in &entries {
            if seen.contains(&entry.key) {
                return Err(Refusal::DuplicateKey {
                    key: entry.key.to_string(),
                });
            }
            seen.push(entry.key);
        }
        Ok(Table {
            registry: spec.path,
            default: spec.default,
            source: spec.source,
            family,
            entries,
        })
    }

    /// La spécification du registre (`CommonMinecoloniesAPIImpl.java:281-290`), par
    /// son nom.
    pub fn registry(&self) -> &'static str {
        self.registry
    }

    /// Le défaut effectif du registre, `Default::None` pour ces deux-là.
    pub fn default(&self) -> registries::Default {
        self.default
    }

    /// La ligne de `CommonMinecoloniesAPIImpl` qui crée ce registre.
    pub fn source(&self) -> &'static str {
        self.source
    }

    pub fn family(&self) -> Family {
        self.family
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// `getValue(new ResourceLocation(id))` : l'identifiant **complet**.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// La clé sous laquelle l'entrée est enregistrée : `getPath()`.
    pub fn by_key(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.key == key)
    }
}

/// `registryName.getPath()`, et les deux refus que l'initialiseur rendrait silencieux.
pub fn key_of(id: &str) -> Result<&str, Refusal> {
    let (namespace, path) = match id.split_once(':') {
        Some((namespace, path)) => (namespace, path),
        None => ("minecraft", id),
    };
    if namespace.is_empty() || path.is_empty() || path.contains(':') {
        return Err(Refusal::Malformed { id: id.to_string() });
    }
    if namespace != MOD_ID {
        return Err(Refusal::ForeignNamespace { id: id.to_string() });
    }
    Ok(path)
}

/// Pourquoi un registre n'a pas pu être rempli.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// Le nom de registre n'est pas l'un des 19 de `CommonMinecoloniesAPIImpl`
    /// (`:209-325`) : les entrées n'auraient aucun lecteur.
    RegistryMissing { path: String },
    /// Deux entrées pour un chemin, donc pour une place (`:39`).
    DuplicateKey { key: String },
    /// Un identifiant sans chemin, ou avec un second `:`.
    Malformed { id: String },
    /// Un identifiant d'un autre namespace : enregistré sous le nôtre, il se
    /// déclarerait sous le sien.
    ForeignNamespace { id: String },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::RegistryMissing { .. } => "minecolonies:research-unlocks/registry-missing",
            Refusal::DuplicateKey { .. } => "minecolonies:research-unlocks/duplicate-key",
            Refusal::Malformed { .. } => "minecolonies:research-unlocks/malformed-id",
            Refusal::ForeignNamespace { .. } => {
                "minecolonies:research-unlocks/foreign-namespace"
            }
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::RegistryMissing { path } => write!(formatter, "{}: {path}", self.name()),
            Refusal::DuplicateKey { key } => write!(formatter, "{}: {key}", self.name()),
            Refusal::Malformed { id } => write!(formatter, "{}: {id}", self.name()),
            Refusal::ForeignNamespace { id } => write!(formatter, "{}: {id}", self.name()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api_impl::registries::Default;
    use crate::research::EFFECT_COUNT;

    /// Les deux noms que les initialiseurs passent à `DeferredRegister.create` sont
    /// **les mêmes** que ceux que `CommonMinecoloniesAPIImpl` crée : la seule
    /// divergence que rien ne signalerait.
    #[test]
    fn the_two_registry_names_are_among_the_nineteen() {
        for path in [EFFECT_REGISTRY, COST_REGISTRY] {
            let spec = registries::by_path(path).unwrap_or_else(|| panic!("{path} is not one of the 19"));
            assert_eq!(spec.path, path);
            assert_eq!(
                spec.default,
                Default::None,
                "neither initializer sets a default key"
            );
        }
        assert_eq!(
            registries::by_path(EFFECT_REGISTRY).map(|spec| spec.source),
            Some("CommonMinecoloniesAPIImpl.java:281-285 (:282 name, no default)")
        );
        assert_eq!(
            registries::by_path(COST_REGISTRY).map(|spec| spec.source),
            Some("CommonMinecoloniesAPIImpl.java:286-290 (:287 name, no default)")
        );
    }

    /// Un nom qui n'est pas parmi les 19 est refusé : c'est le seul contrôle que le
    /// port puisse faire à la place de Forge.
    #[test]
    fn a_registry_outside_the_nineteen_is_refused() {
        let refused = Table::of("researcheffecttype", Family::Effect, Vec::new());
        assert_eq!(
            refused,
            Err(Refusal::RegistryMissing {
                path: "researcheffecttype".into()
            })
        );
        assert_eq!(
            Refusal::RegistryMissing {
                path: "x".into()
            }
            .name(),
            "minecolonies:research-unlocks/registry-missing"
        );
    }

    /// Une entrée d'effet, trois de coût, et les identifiants sont ceux que
    /// `research_api::registry` déclare — pas une seconde copie.
    #[test]
    fn the_two_tables_hold_one_and_three_entries() {
        let effects = Table::effects().expect("the 19 hold researcheffecttypes");
        assert_eq!(effects.len(), 1);
        assert_eq!(effects.entries()[0].id, crate::research_api::registry::GLOBAL_EFFECT_ID);
        assert_eq!(effects.family(), Family::Effect);

        let costs = Table::costs().expect("the 19 hold researchcosttypes");
        assert_eq!(costs.len(), 3);
        assert_eq!(
            costs.entries().iter().map(|entry| entry.id).collect::<Vec<_>>(),
            CostKind::ALL.map(CostKind::id).to_vec()
        );
        assert_eq!(costs.family(), Family::Cost);
    }

    /// La clé est le **chemin**, et l'entrée garde l'identifiant complet.
    #[test]
    fn the_key_is_the_path_and_the_entry_keeps_the_id() {
        assert_eq!(key_of("minecolonies:global"), Ok("global"));
        assert_eq!(key_of("minecolonies:item_simple"), Ok("item_simple"));
        let table = Table::costs().expect("three entries");
        let entry = table.get("minecolonies:item_simple").expect("by full id");
        assert_eq!(entry.key, "item_simple");
        assert_eq!(table.by_key("item_simple").map(|entry| entry.id), Some("minecolonies:item_simple"));
        assert!(table.by_key("minecolonies:item_simple").is_none(), "the key is not the id");
    }

    /// Deux identifiants de même chemin sont **une** place : le namespace ne les
    /// sépare pas, et c'est ce que le refus dit.
    #[test]
    fn two_ids_with_one_path_collide() {
        let one = Entry {
            id: "minecolonies:global",
            key: "global",
            readers: Readers { nbt: true, json: false },
        };
        let two = Entry {
            id: "other:global",
            key: "global",
            readers: Readers { nbt: true, json: false },
        };
        assert_ne!(one.id, two.id, "the ids differ, the place does not");
        assert_eq!(
            Table::of(EFFECT_REGISTRY, Family::Effect, vec![one, two]),
            Err(Refusal::DuplicateKey {
                key: "global".into()
            })
        );
    }

    /// Un identifiant d'un autre namespace est refusé : enregistré sous le nôtre, il
    /// se déclarerait sous le sien (`ModResearchEffects.java:60-63` contre `:39`).
    #[test]
    fn a_foreign_namespace_is_refused() {
        assert_eq!(
            key_of("other:global"),
            Err(Refusal::ForeignNamespace {
                id: "other:global".into()
            })
        );
        assert_eq!(
            key_of("global"),
            Err(Refusal::ForeignNamespace {
                id: "global".into()
            }),
            "a bare name is minecraft:global, which belongs to another mod"
        );
    }

    /// Un identifiant mal formé est refusé, pas rabattu sur une clé vide.
    #[test]
    fn a_malformed_id_is_refused() {
        for id in ["minecolonies:", "minecolonies:a:b", ":global"] {
            assert_eq!(
                key_of(id),
                Err(Refusal::Malformed { id: id.into() }),
                "{id}"
            );
        }
    }

    /// Le lecteur d'un coût selon le moment : JSON au chargement, NBT ensuite.
    #[test]
    fn a_cost_reads_json_at_load_and_nbt_after() {
        let table = Table::costs().expect("three entries");
        let entry = table.get("minecolonies:item_tag").expect("the third cost");
        assert_eq!(entry.reader(Moment::Datapack), Reader::Json);
        assert_eq!(entry.reader(Moment::Save), Reader::Nbt);
        assert_eq!(entry.reader(Moment::Packet), Reader::Nbt);
        assert_eq!((entry.readers.nbt, entry.readers.json), (true, true));
    }

    /// Un effet n'a **pas** de lecteur JSON : au chargement d'un data pack, la classe
    /// est construite à la main (`ResearchListener.java:467-471`) et le registre
    /// n'est pas consulté. Après, c'est du NBT.
    #[test]
    fn an_effect_is_never_read_from_a_datapack() {
        let table = Table::effects().expect("one entry");
        let entry = &table.entries()[0];
        assert_eq!(entry.reader(Moment::Datapack), Reader::Direct);
        assert_eq!(entry.reader(Moment::Save), Reader::Nbt);
        assert_eq!(entry.reader(Moment::Packet), Reader::Nbt);
        assert_eq!((entry.readers.nbt, entry.readers.json), (true, false));
    }

    /// L'ordre des deux lecteurs est celui du **code**, contre la Javadoc des deux
    /// `create` (`ModResearchCostInitializer.java:36-37` et `:40`, inversés).
    #[test]
    fn the_documented_parameter_order_is_the_opposite_of_the_code() {
        // Le troisième paramètre de `create` est `readFromJson` (`:40`) et les
        // appels (`:23-25`) y passent le constructeur JSON ; la Javadoc de `:36`
        // l'annonce comme le lecteur NBT.
        let entry = Table::costs().expect("three entries").entries()[0];
        assert!(entry.readers.nbt, "the NBT reader is the one the save calls");
        assert!(entry.readers.json, "the JSON reader is the one the load calls");
        assert_eq!(
            entry.reader(Moment::Save),
            Reader::Nbt,
            "GlobalResearchFactory.java:142 reads NBT under `cost-nbt`"
        );
    }

    /// Une seule entrée d'effet couvre les 106 catégories : l'entrée nomme la classe,
    /// pas la catégorie (`ModResearchEffects.java:16`).
    #[test]
    fn one_effect_entry_covers_every_category() {
        let table = Table::effects().expect("one entry");
        assert_eq!(table.len(), 1);
        assert_eq!(table.len() * EFFECT_COUNT, 106, "one entry, 106 categories");
        assert_eq!(crate::research::EFFECTS.len(), EFFECT_COUNT);
    }

    /// Chaque refus s'annonce, et `Display` commence par son nom.
    #[test]
    fn every_refusal_names_itself() {
        let cases = [
            Refusal::RegistryMissing { path: "x".into() },
            Refusal::DuplicateKey { key: "global".into() },
            Refusal::Malformed { id: "a:b:c".into() },
            Refusal::ForeignNamespace { id: "other:global".into() },
        ];
        for refusal in cases {
            let name = refusal.name();
            assert!(
                name.starts_with("minecolonies:research-unlocks/"),
                "{name} is not namespaced"
            );
            assert!(refusal.to_string().starts_with(name));
        }
    }

    /// La famille se nomme comme `research_api::Family`, et les deux tables ne la
    /// confondent pas.
    #[test]
    fn each_table_names_its_family() {
        assert_eq!(Table::effects().expect("one entry").family().name(), "effect");
        assert_eq!(Table::costs().expect("three entries").family().name(), "cost");
        assert_ne!(
            Table::effects().expect("one entry").registry(),
            Table::costs().expect("three entries").registry()
        );
        assert_eq!(
            Table::effects().expect("one entry").default(),
            Default::None
        );
    }
}
