//! Les sept objets demandables : ce qu'ils exigent, comment ils se résolvent en
//! un objet réel, ce qui les rend impossibles, et leur affichage.
//!
//! Java : `api/colony/requestsystem/requestable/` — 13 fichiers, 2 215 lignes.
//!
//! | Fichier Java | Lignes | Ce qu'il porte | Ici |
//! | --- | ---: | --- | --- |
//! | `IDeliverable.java` | 64 | les sept méthodes d'un demandable | [`Deliverable`] |
//! | `IConcreteDeliverable.java` | 17 | `getRequestedItems` (`:16`) | [`Deliverable::requested_items`] |
//! | `INonExhaustiveDeliverable.java` | 13 | `getLeftOver` (`:12`) | [`Deliverable::left_over`] |
//! | `IRequestable.java` + `IRetryable.java` | 25 | deux marqueurs vides | [`Kind`] — l'ensemble est clos |
//! | `IStackBasedTask.java` | 28 | préfixe, pile et compte d'affichage | [`display`] |
//! | `Stack.java` | 416 | une pile, deux comptes, deux comparaisons | [`stack`] |
//! | `MinimumStack.java` | 166 | la même chose, une autre classe | [`stack::Stack::minimum`] |
//! | `StackList.java` | 489 | une liste, un reliquat, un `oreDic` | [`list`] |
//! | `RequestTag.java` | 269 | un tag, pas un objet | [`tag`] |
//! | `Tool.java` | 278 | un type d'équipement et une plage de niveaux | [`tool`] |
//! | `Food.java` | 265 | un compte, un plancher, une exclusion | [`food`] |
//! | `Burnable.java` | 185 | un compte, et « ça brûle » | [`burnable`] |
//!
//! **Les deux marqueurs ne sont pas du code.** `IRequestable` (`:10-17`) et
//! `IRetryable` (`:6-8`) n'ont aucune méthode : ils n'existent que pour que
//! `ReflectionUtils.getSuperClasses` rende un ensemble de types que
//! `RequestHandler.java:132` parcourt pour choisir un résolveur. L'ensemble des
//! demandables est **clos** dans ce port — sept classes, toutes dans ce dossier —
//! donc [`Kind::family`] rend la même réponse en un `match`, et la table de
//! supertypes reste celle de `crate::colony_requests` (`Type::supertypes`,
//! `chain.rs:86-99`) : elle n'est pas réécrite ici.
//!
//! **Raccordé, pas dupliqué.**
//!
//! | Ce qui existe déjà | Ce qu'il possède | Ce que ce module y ajoute |
//! | --- | --- | --- |
//! | `crate::requests::Request` (`request.rs:130-140`) | la **requête** : id, demandeur, priorité, état, un `ItemName` et deux comptes | le **demandable** : ce qui est demandé, et comment on sait qu'une pile y répond |
//! | `crate::colony_requests::Type` (`chain.rs:65-104`) | la table des supertypes | [`Kind::family`] la lit, ne la recopie pas |
//! | `crate::rs_factory::STANDARD` (`init.rs:373-421`) | les douze couples `requestable → request class` | [`Kind::class_name`] donne le nom court, qu'un test confronte à cette table |
//! | `crate::crafting::{ItemId, Facts, Food}` | l'identité d'un objet (`name` + SNBT) et les deux nombres d'un aliment | [`Facts`] **étend** ce trait des cinq questions qui manquaient |
//! | `crate::requests_factory::Refusal` (`mod.rs:109-176`) | les refus d'un **résolveur** | [`Refusal`], un espace de noms à part : `requestable.refusal.` |
//!
//! **Ce que ces treize fichiers ne contiennent pas**, et qui n'est donc pas ici :
//! aucune fabrique (`StandardRequestFactories`, `rs_factory` les nomme déjà), aucun
//! résolveur (`requests_factory`), aucune entrée NBT — le compound d'un `Stack`
//! (`Stack.java:188-204`, sept clés) n'est écrit nulle part dans le port et
//! `MANQUANT.md` §1 dit ce que ça coûte. Aucune horloge, aucun hôte, aucune
//! écriture d'inventaire : [`Facts`] est la seule question posée à l'extérieur, et
//! c'est un trait, donc une table suffit à tester chaque règle ci-dessous.
//!
//! **Six prémisses du Java corrigées, pas copiées.** Chacune est mesurée sur une
//! ligne, et chacune est un test.
//!
//! 1. `Stack.copyWithCount` (`:337-340`) appelle le constructeur à six arguments
//!    (`:138`), qui passe `true` à `canBeResolvedByBuilding` (`:146`) : **une pile
//!    copiée pour un nouveau compte redevient résoluble par le bâtiment**, alors
//!    que le champ disait le contraire. [`stack::Stack::copy_with_count`] garde le
//!    drapeau.
//! 2. `Stack.java:177` ramène `minCount` à `count` en silence
//!    (`Math.min(minCount, count)`), mais `StackList.java:180` et
//!    `RequestTag.java:95` **ne le font pas** : un `StackList` dont le minimum
//!    dépasse le total est une requête qui attend pour toujours, et rien ne le
//!    dit. [`amount::Amount::new`] refuse, une règle pour les sept.
//! 3. `Tool.copyWithCount` (`:220-223`) **ignore son argument** : un appelant qui
//!    demande la moitié d'un outil reçoit le même outil, sans un mot.
//!    [`Deliverable::copy_with_count`] rend [`Refusal::FixedQuantity`].
//! 4. `Tool.deserialize` (`:127`) lit le registre et peut rendre `null` pour un
//!    identifiant inconnu ; `matches` attrape alors l'exception et rend `false`
//!    (`:183-187`) — une demande d'outil qui ne peut jamais être satisfaite et ne
//!    le dit jamais. [`tool::EquipmentKind::parse`] refuse à la construction.
//! 5. `StackList.tagToStacks` (`:472-475`) rend `List.of()` pour un tag que le
//!    registre ne connaît pas : la liste est vide, `matches` rend `false` toujours
//!    (`:322`), et la requête est immortelle. [`list::StackList::new`] refuse une
//!    liste vide ([`Refusal::NoCandidates`]).
//! 6. `StackList.equals` (`:369-410`) compare les piles et les trois drapeaux mais
//!    **ni `count`, ni `minCount`, ni `leftOver`, ni `description`** : une demande
//!    de 8 échelles et une demande de 64 sont le même demandable, donc la même
//!    entrée dans la carte du gestionnaire. [`list::StackList::same_request_as`]
//!    nomme la comparaison que `equals` prétendait être.
//!
//! **L'unité de comparaison d'un objet est `crafting::ItemId`**, pas
//! `inventory::ItemName` : Java compare deux `ItemStack` avec leurs valeurs de
//! dégâts et leur NBT (`ItemStackUtils.compareItemStacksIgnoreStackSize`), et
//! `ItemId` est exactement « un nom, et le SNBT collé derrière » (`ingredient.rs:56-93`).
//! `ItemName` seul perdrait un `Stack` qui demande un objet précis.
//!
//! **Câblage : aucun site d'appel réel dans l'arbre (mesuré le 10/12/2026, T-0146).**
//! Hors ce dossier, seul `src/lib.rs:168` nomme ce module ; aucun module de
//! production n'appelle [`Deliverable`] ni [`Kind`]. Les sites réels du Java
//! portent tous sur le demandeable de la requête —
//! `BuildingRequestResolver.java:72,78,104,146`
//! (`canBeResolvedByBuilding`, `matches`), `WarehouseRequestResolver.java:28,33`
//! et `WarehouseConcreteRequestResolver.java:33` (`instanceof IConcreteDeliverable`),
//! `AbstractWarehouseRequestResolver.java:181,184,258,260` (`getLeftOver`, `matches`),
//! `AbstractCraftingRequestResolver.java:146,149,279` (`instanceof Food`, `matches`).
//! Leurs pendants Rust sont dans `requests_factory::attempt`, mais
//! `Site::concrete` (`attempt.rs:384`) et `Site::is_food` (`attempt.rs:391`)
//! rendent `false` : `crate::requests::Request` (`requests/request.rs:130-140`)
//! ne porte aucun champ demandable, et `Chain::pick`
//! (`colony_requests/chain.rs:319`) n'a aucun appelant de production (seul
//! `impl Resolver for` : le `Stub` de test, `rs_management/resolver.rs:279`).
//! Prérequis, hors du périmètre de ce module : un champ demandable sur
//! `Request` (sérialisé avec elle, cf. `MANQUANT.md` §M-6), puis le branchement
//! de [`Deliverable::matches`] et de [`Kind::is_concrete`] aux sites Java
//! ci-dessus. Reconstruire ici un `Stack` depuis `item` + `count` serait un
//! appel que le Java ne fait jamais pour `Tool`, `Food`, `RequestTag`,
//! `StackList` ni `Burnable` : aucun n'est donc fabriqué.

pub mod amount;
pub mod burnable;
pub mod display;
pub mod food;
pub mod list;
pub mod stack;
pub mod tag;
pub mod tool;

pub use amount::Amount;
pub use burnable::Burnable;
pub use display::Short;
pub use food::Food;
pub use list::StackList;
pub use stack::Stack;
pub use tag::{ItemTag, RequestTag};
pub use tool::{EquipmentKind, Tool, TOOL_LEVEL_HAND, TOOL_LEVEL_MAXIMUM};

use crate::crafting::ItemId;

/// Les sept classes concrètes du dossier, et rien d'autre.
///
/// `MinimumStack extends Stack` (`MinimumStack.java:20`) et **n'ajoute aucune
/// règle** : ses constructeurs délèguent (`:33-119`), sa désérialisation passe par
/// celle du parent (`:128-145`), et son `equals` ajoute un `instanceof`
/// (`:147-159`). La seule différence observable est *de quelle classe il est* — ce
/// que lit `getSuperClasses` (`:161-165`) et ce que lit la fabrique qui le prend en
/// charge (`rs_factory::STANDARD`, id 60 contre 5). C'est donc un drapeau sur
/// [`Stack`], pas une septième copie de la même structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: les sept classes du dossier, fermé sur la source
pub enum Kind {
    /// `Stack` (`Stack.java:23`).
    Stack,
    /// `MinimumStack` (`MinimumStack.java:20`).
    MinimumStack,
    /// `StackList` (`StackList.java:36`).
    StackList,
    /// `RequestTag` (`RequestTag.java:23`).
    RequestTag,
    /// `Tool` (`Tool.java:22`).
    Tool,
    /// `Food` (`Food.java:25`).
    Food,
    /// `Burnable` (`Burnable.java:20`).
    Burnable,
}

impl Kind {
    /// Le nom court de la classe, tel que `Class.getSimpleName()` l'écrit — la clé
    /// qui retrouve la ligne de `rs_factory::STANDARD` (`init.rs:373-421`).
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Stack => "Stack",
            Self::MinimumStack => "MinimumStack",
            Self::StackList => "StackList",
            Self::RequestTag => "RequestTag",
            Self::Tool => "Tool",
            Self::Food => "Food",
            Self::Burnable => "Burnable",
        }
    }

    /// Le jeton **le plus précis** de la table de `chain::Type` — celle des
    /// supertypes, pas une seconde. Ce n'est pas « le type qu'un résolveur doit
    /// déclarer » : les deux diffèrent, et le test de ce fichier dit comment.
    ///
    /// Java calcule l'ensemble par réflexion (`Stack.java:29`,
    /// `ReflectionUtils.getSuperClasses:36-55`) ; ici c'est un `match`, parce que
    /// l'ensemble est clos, et c'est `Type::supertypes` qui le referme. Les sept
    /// sont `IDeliverable` (`IDeliverable.java:9`) ; `Tool` et `Food` rendent leur
    /// propre jeton parce qu'il existe comme constante (`TypeConstants.java:73`,
    /// `StandardRequestFactories.java:780`) — mais **aucun résolveur ne le
    /// déclare** : les quatre qui servent un livrable déclarent `IDeliverable`
    /// (`BuildingRequestResolver.java:47-50`,
    /// `AbstractWarehouseRequestResolver.java:58-61`,
    /// `AbstractCraftingRequestResolver.java:80-83`). `Tool` n'a qu'un second
    /// usage, un filtre sur les requêtes ouvertes d'un citoyen
    /// (`AbstractEntityAIBasic.java:1056`). Les cinq autres ne sont que
    /// `IDeliverable`, y compris `MinimumStack`, qui hérite de `Stack` mais que
    /// `chain` ne distingue pas.
    pub fn family(self) -> crate::colony_requests::Type {
        use crate::colony_requests::Type;
        match self {
            Self::Tool => Type::Tool,
            Self::Food => Type::Food,
            Self::Stack
            | Self::MinimumStack
            | Self::StackList
            | Self::RequestTag
            | Self::Burnable => Type::Deliverable,
        }
    }

    /// `IConcreteDeliverable` (`:10`) : les trois types qu'un entrepôt sait
    /// chercher par objet, parce qu'ils savent nommer leurs objets
    /// (`getRequestedItems`). `Tool`, `Food` et `Burnable` ne le sont pas : Java
    /// teste `instanceof IConcreteDeliverable` et rend 0 (`WarehouseConcreteRequestResolver.java:32-36`).
    pub fn is_concrete(self) -> bool {
        matches!(self, Self::Stack | Self::MinimumStack | Self::StackList)
    }

    /// `INonExhaustiveDeliverable` (`:6`) : le seul type de ce dossier qui laisse
    /// un reliquat sur l'étagère. `SmeltableOre` en a un aussi
    /// (`SmeltableOre.java:160`), mais il n'est pas dans ce dossier.
    pub fn keeps_a_stock(self) -> bool {
        matches!(self, Self::StackList)
    }
}

/// Les cinq questions que ces demandables posent au monde, en plus des trois de
/// `crate::crafting::Facts`.
///
/// Chacune vient d'une ligne de Java, et aucune n'est une constante :
///
/// | Question | Java | Répond |
/// | --- | --- | --- |
/// | ça brûle ? | `FurnaceBlockEntity.isFuel(stack)` (`Burnable.java:116`) | [`Facts::is_fuel`] |
/// | ça fond en quoi ? | `getFurnaceRecipes().getSmeltingResult(stack)` (`Food.java:185`) | [`Facts::smelting_result`] |
/// | est-ce cet outil, à quel niveau ? | `checkIsEquipment` + `getMiningLevel` (`ItemStackUtils.java:236`, `Tool.java:181`) | [`Facts::equipment_level`] |
/// | quel est son meilleur enchantement ? | `getMaxEnchantmentLevel` (`ItemStackUtils.java:279-300`) | [`Facts::max_enchantment_level`] |
/// | deux objets partagent-ils un tag ? | `Collections.disjoint(stack.getTags(), tempStack.getTags())` (`StackList.java:315`) | [`Facts::shares_tag`] |
///
/// Le supertrait est `crate::crafting::Facts` et non une copie : un tag
/// (`RequestTag.java:107`), un aliment (`Food.java:183`) et un plant
/// (`PlantIngredient.java:36-39`) sont **déjà** ses trois questions, et un
/// appelant qui sait répondre aux miennes sait répondre aux siennes.
pub trait Facts: crate::crafting::Facts {
    /// `FurnaceBlockEntity.isFuel` : le carburant est une recette, donc une
    /// donnée du monde, pas une propriété de l'identifiant.
    fn is_fuel(&self, item: &ItemId) -> bool;
    /// `FurnaceRecipes.getSmeltingResult` : `None` pour ce qui ne fond pas.
    fn smelting_result(&self, item: &ItemId) -> Option<ItemId>;
    /// Le niveau de cet objet **s'il est** de ce type d'équipement, `None` sinon —
    /// `checkIsEquipment(stack)` puis `getMiningLevel(stack)` dans cet ordre
    /// (`ItemStackUtils.java:236`). La valeur de `minecolonies:none` est `-1`
    /// (`ModEquipmentTypes.java:56`), et elle n'est donc pas `None`.
    fn equipment_level(&self, kind: EquipmentKind, item: &ItemId) -> Option<i32>;
    /// Le meilleur niveau d'enchantement de l'objet, `0` s'il n'en a aucun — le
    /// brut de `getMaxEnchantmentLevel` (`ItemStackUtils.java:279-300`). La règle
    /// `- 1` n'est pas ici : c'est celle de `tool::enchantment_bonus`, où elle se
    /// teste.
    fn max_enchantment_level(&self, item: &ItemId) -> i32;
    /// Si les deux objets partagent **au moins un** tag
    /// (`StackList.java:315` : `!Collections.disjoint(a.getTags(), b.getTags())`).
    fn shares_tag(&self, a: &ItemId, b: &ItemId) -> bool;
}

/// Un [`Facts`] qui ne sait rien : rien ne brûle, rien ne fond, aucun objet n'est
/// un outil, aucun n'est enchanté, aucun tag n'est partagé.
///
/// C'est le [`crate::crafting::NoFacts`] du module voisin, avec les cinq
/// réponses négatives en plus : honnête par défaut, et suffisant pour éprouver
/// qu'un demandable ne se satisfait de rien.
impl Facts for crate::crafting::NoFacts {
    fn is_fuel(&self, _item: &ItemId) -> bool {
        false
    }
    fn smelting_result(&self, _item: &ItemId) -> Option<ItemId> {
        None
    }
    fn equipment_level(&self, _kind: EquipmentKind, _item: &ItemId) -> Option<i32> {
        None
    }
    fn max_enchantment_level(&self, _item: &ItemId) -> i32 {
        0
    }
    fn shares_tag(&self, _a: &ItemId, _b: &ItemId) -> bool {
        false
    }
}

/// Pourquoi un demandable fut refusé, nommé.
///
/// Java lève, journalise, ou ne dit rien du tout ; les huit refus ci-dessous sont
/// les huit endroits où « ne dit rien » coûte une requête immortelle. Un variant
/// **n'est pas** une clé `lang` : celles-ci vivent dans `assets/minecolonies/lang/`,
/// que ce module ne possède pas.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: le jeu de refus de ce port, fermé à dessein
pub enum Refusal {
    /// Un compte nul : `new Food(0, …)` (`Food.java:47`), un `Count` NBT absent
    /// (`Stack.java:222-228` retombe sur la clé `size`, donc sur `0`). Un
    /// demandable de zéro objet n'est pas une demande.
    EmptyQuantity { kind: Kind },
    /// Un minimum de zéro : « rien qui arrive suffit », donc une requête qui se
    /// résout vide. Java le lit d'un `Count` NBT absent (`RequestTag.java:254-260`)
    /// et le teste `totalAvailable >= 0` (`AbstractWarehouseRequestResolver.java:216`),
    /// ce qui est vrai avant toute livraison.
    EmptyMinimum { kind: Kind },
    /// Le minimum dépasse le total : voir la prémisse 2 du module. Java ramène en
    /// silence (`Stack.java:177`) dans un cas et jamais dans les deux autres
    /// (`StackList.java:180`, `RequestTag.java:95`).
    MinimumAboveTotal { count: u32, min_count: u32 },
    /// Aucun objet ne peut jamais satisfaire : une liste vide
    /// (`StackList.tagToStacks:472-475`, ou un appelant qui n'a rien à demander).
    NoCandidates { kind: Kind },
    /// Une plage de niveaux vide : `verifyEquipmentLevel`
    /// (`ItemStackUtils.java:264-271`) exige `niveau ≥ min` **et** `niveau ≤ max`,
    /// donc `min > max` ne rend jamais vrai.
    LevelRange { min_level: i32, max_level: i32 },
    /// Un compte demandé à un demandable qui n'en a pas : `Tool.getCount()` vaut
    /// toujours 1 (`Tool.java:190-194`) et `copyWithCount` ignore son argument
    /// (`:220-223`).
    FixedQuantity { kind: Kind, asked: u32 },
    /// Un identifiant de tag que le moteur ne peut pas lire : Java construit
    /// `new ResourceLocation(...)` dans `deserialize` (`RequestTag.java:251`), qui
    /// lève sur un caractère hors du jeu autorisé, et la lecture échoue.
    UnparsableTag { text: String },
    /// Un type d'équipement absent du registre : `getValue` rend `null`
    /// (`Tool.java:127`) et `matches` rend `false` pour toujours (`:183-187`).
    UnknownEquipment { text: String },
}

impl Refusal {
    /// Un nom stable pour les journaux et les tests, préfixé comme une entrée de
    /// registre pour qu'il ne puisse jamais passer pour une phrase de joueur.
    pub fn name(&self) -> &'static str {
        match self {
            Self::EmptyQuantity { .. } => "requestable.refusal.empty_quantity",
            Self::EmptyMinimum { .. } => "requestable.refusal.empty_minimum",
            Self::MinimumAboveTotal { .. } => "requestable.refusal.minimum_above_total",
            Self::NoCandidates { .. } => "requestable.refusal.no_candidates",
            Self::LevelRange { .. } => "requestable.refusal.level_range",
            Self::FixedQuantity { .. } => "requestable.refusal.fixed_quantity",
            Self::UnparsableTag { .. } => "requestable.refusal.unparsable_tag",
            Self::UnknownEquipment { .. } => "requestable.refusal.unknown_equipment",
        }
    }

    /// Une ligne de journal : le nom, puis ce qui distingue cette instance de la
    /// suivante du même genre.
    pub fn explain(&self) -> String {
        match self {
            Self::EmptyQuantity { kind } => format!("{} asks for no item", kind.class_name()),
            Self::EmptyMinimum { kind } => {
                format!("{} would accept an empty delivery", kind.class_name())
            }
            Self::MinimumAboveTotal { count, min_count } => {
                format!("minimum {min_count} above the total {count}")
            }
            Self::NoCandidates { kind } => format!("{} lists nothing", kind.class_name()),
            Self::LevelRange { min_level, max_level } => {
                format!("level {min_level} above the maximum {max_level}")
            }
            Self::FixedQuantity { kind, asked } => {
                format!("{} is always one, {asked} was asked", kind.class_name())
            }
            Self::UnparsableTag { text } => format!("{text:?} is not a tag id"),
            Self::UnknownEquipment { text } => format!("{text:?} is not an equipment type"),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// Un demandable : un des sept, et ses sept méthodes d'`IDeliverable`.
///
/// `matches` est la question centrale — « cette pile répond-elle ? » — et chaque
/// variante y répond par sa propre ligne de Java, citée dans son fichier. La
/// méthode n'est pas virtuelle par un `dyn IDeliverable` : l'ensemble est clos, et
/// un `match` rend visible qu'on a bien couvert les sept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deliverable {
    Stack(Stack),
    List(StackList),
    Tag(RequestTag),
    Tool(Tool),
    Food(Food),
    Burnable(Burnable),
}

impl Deliverable {
    pub fn kind(&self) -> Kind {
        match self {
            Self::Stack(stack) => stack.kind(),
            Self::List(_) => Kind::StackList,
            Self::Tag(_) => Kind::RequestTag,
            Self::Tool(_) => Kind::Tool,
            Self::Food(_) => Kind::Food,
            Self::Burnable(_) => Kind::Burnable,
        }
    }

    /// `IDeliverable.getCount` (`:24`) : le total demandé.
    pub fn count(&self) -> u32 {
        match self {
            Self::Stack(inner) => inner.count(),
            Self::List(inner) => inner.count(),
            Self::Tag(inner) => inner.count(),
            Self::Tool(_) => 1,
            Self::Food(inner) => inner.count(),
            Self::Burnable(inner) => inner.count(),
        }
    }

    /// `IDeliverable.getMinimumCount` (`:31`) : ce qui suffit déjà.
    pub fn min_count(&self) -> u32 {
        match self {
            Self::Stack(inner) => inner.min_count(),
            Self::List(inner) => inner.min_count(),
            Self::Tag(inner) => inner.min_count(),
            Self::Tool(_) => 1,
            Self::Food(_) => 1,
            Self::Burnable(_) => 1,
        }
    }

    /// `IDeliverable.matches` (`:17`) : cette pile répond-elle à cette demande ?
    ///
    /// Le compte de la pile n'entre pas en jeu — Java compare « en ignorant la
    /// taille de pile » à chaque endroit (`Stack.java:291`, `StackList.java:322`,
    /// `Tool.java:270`), parce que c'est le résolveur qui découpe la livraison.
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, facts: &F) -> bool {
        match self {
            Self::Stack(inner) => inner.matches(item, facts),
            Self::List(inner) => inner.matches(item, facts),
            Self::Tag(inner) => inner.matches(item, facts),
            Self::Tool(inner) => inner.matches(item, facts),
            Self::Food(inner) => inner.matches(item, facts),
            Self::Burnable(inner) => inner.matches(item, facts),
        }
    }

    /// `IDeliverable.copyWithCount` (`:54`) : la même demande, pour un autre
    /// compte.
    ///
    /// Le résultat garde **tout le reste** — c'est le refus de la prémisse 1 : un
    /// `Stack` copié garde son drapeau, un `StackList` son reliquat et son
    /// minimum (`StackList.java:358` les repasse), et un `Food` ses exclusions
    /// (`Food.java:198`) mais pas sa pile de résultat (`:198` ne la repasse pas,
    /// et c'est voulu : le résultat est ce qu'un résolveur a choisi pour l'ancien
    /// compte).
    pub fn copy_with_count(&self, count: u32) -> Result<Deliverable, Refusal> {
        if count == 0 {
            return Err(Refusal::EmptyQuantity { kind: self.kind() });
        }
        Ok(match self {
            Self::Stack(inner) => Self::Stack(inner.copy_with_count(count)?),
            Self::List(inner) => Self::List(inner.copy_with_count(count)?),
            Self::Tag(inner) => Self::Tag(inner.copy_with_count(count)?),
            Self::Tool(inner) => Self::Tool(inner.copy_with_count(count)?),
            Self::Food(inner) => Self::Food(inner.copy_with_count(count)?),
            Self::Burnable(inner) => Self::Burnable(inner.copy_with_count(count)?),
        })
    }

    /// `IDeliverable.canBeResolvedByBuilding` (`:56-63`) : le bâtiment qui demande
    /// peut-il se servir lui-même ?
    ///
    /// Le défaut de l'interface est `true` (`:60-63`), et **seul `Food` le
    /// renverse** (`Food.java:260-264`).
    pub fn can_be_resolved_by_building(&self) -> bool {
        match self {
            Self::Stack(inner) => inner.can_be_resolved_by_building(),
            Self::List(_) | Self::Tag(_) | Self::Tool(_) | Self::Burnable(_) => true,
            Self::Food(_) => false,
        }
    }

    /// `IConcreteDeliverable.getRequestedItems` (`:16`) : les objets que
    /// l'entrepôt peut chercher. Vide pour les trois types qui ne sont pas
    /// concrets (`Kind::is_concrete`).
    pub fn requested_items(&self) -> Vec<&ItemId> {
        match self {
            Self::Stack(inner) => vec![inner.item()],
            Self::List(inner) => inner.stacks(),
            Self::Tag(_) | Self::Tool(_) | Self::Food(_) | Self::Burnable(_) => Vec::new(),
        }
    }

    /// `INonExhaustiveDeliverable.getLeftOver` (`:12`) : combien l'entrepôt en
    /// garde. Zéro pour les six types qui n'implémentent pas l'interface.
    pub fn left_over(&self) -> u32 {
        match self {
            Self::List(inner) => inner.left_over(),
            _ => 0,
        }
    }

    /// L'égalité de la **classe Java**, nommée — `Stack.java:349-381`,
    /// `StackList.java:369-410`, `RequestTag.java:174-189`, `Tool.java:246-271`,
    /// `Food.java:226-244`, `Burnable.java:150-170`.
    ///
    /// Ce n'est **pas** `==` sur cette énumération, et c'est voulu : le `PartialEq`
    /// dérivé compare tous les champs, donc une demande de 8 et une de 64 restent
    /// deux valeurs distinctes. `same_request_as` compare ce que Java compare, et le
    /// résultat dépend de la classe : `Stack`, `StackList` et `Food` **oublient** le
    /// compte, `RequestTag`, `Tool` et `Burnable` le gardent. Chaque fichier dit
    /// lequel des quatre champs il oublie.
    ///
    /// Une correction assumée : Java est **asymétrique** sur les deux classes de
    /// pile (`Stack.java:356` accepte un `MinimumStack`, `MinimumStack.java:154`
    /// non). Ici la relation est symétrique, parce qu'une clé de carte qu'on ne
    /// retrouve pas coûte plus cher que deux demandes fusionnées.
    pub fn same_request_as(&self, other: &Deliverable) -> bool {
        match (self, other) {
            (Self::Stack(a), Self::Stack(b)) => a.same_request_as(b),
            (Self::List(a), Self::List(b)) => a.same_request_as(b),
            (Self::Tag(a), Self::Tag(b)) => a.same_request_as(b),
            (Self::Tool(a), Self::Tool(b)) => a.same_request_as(b),
            (Self::Food(a), Self::Food(b)) => a.same_request_as(b),
            (Self::Burnable(a), Self::Burnable(b)) => a.same_request_as(b),
            _ => false,
        }
    }

    /// La pile que la livraison a effectivement choisie, quand elle est connue —
    /// `getResult` (`:39`). L'objet seul : Java y met un `ItemStack` dont le
    /// compte n'est **jamais** lu (`equals` compare « en ignorant la taille »,
    /// `Stack.java:380`), et un `ItemId` le dit mieux qu'un compte qu'on ignore.
    pub fn result(&self) -> Option<&ItemId> {
        match self {
            Self::Stack(inner) => inner.result(),
            Self::List(inner) => inner.result(),
            Self::Tag(inner) => inner.result(),
            Self::Tool(inner) => inner.result(),
            Self::Food(inner) => inner.result(),
            Self::Burnable(inner) => inner.result(),
        }
    }

    /// `setResult` (`:46`).
    pub fn set_result(&mut self, item: ItemId) {
        match self {
            Self::Stack(inner) => inner.set_result(item),
            Self::List(inner) => inner.set_result(item),
            Self::Tag(inner) => inner.set_result(item),
            Self::Tool(inner) => inner.set_result(item),
            Self::Food(inner) => inner.set_result(item),
            Self::Burnable(inner) => inner.set_result(item),
        }
    }

    /// `IStackBasedTask` (`:9-28`) : ce que la fenêtre de requêtes dessine.
    pub fn short_display(&self) -> Short {
        Short::of(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_kind() -> [Kind; 7] {
        [
            Kind::Stack,
            Kind::MinimumStack,
            Kind::StackList,
            Kind::RequestTag,
            Kind::Tool,
            Kind::Food,
            Kind::Burnable,
        ]
    }

    #[test]
    fn every_refusal_has_its_own_name_in_its_own_namespace() {
        let all = [
            Refusal::EmptyQuantity { kind: Kind::Food },
            Refusal::EmptyMinimum { kind: Kind::RequestTag },
            Refusal::MinimumAboveTotal { count: 8, min_count: 9 },
            Refusal::NoCandidates { kind: Kind::StackList },
            Refusal::LevelRange { min_level: 4, max_level: 2 },
            Refusal::FixedQuantity { kind: Kind::Tool, asked: 4 },
            Refusal::UnparsableTag { text: "#logs".to_owned() },
            Refusal::UnknownEquipment { text: "diamond_pickaxe".to_owned() },
        ];
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("requestable.refusal."));
            assert_eq!(refusal.to_string(), refusal.name(), "one name, two spellings");
            assert!(!refusal.explain().is_empty(), "{}", refusal.name());
        }
        // Les trois autres jeux de refus du crate sont ailleurs, et le disent.
        assert!(crate::requests::Refusal::WrongItem.name().starts_with("requests.refusal."));
        assert!(
            crate::requests_factory::Refusal::OwnRequest.name().starts_with("resolver.refusal.")
        );
    }

    #[test]
    fn every_kind_names_a_class_the_factory_table_already_knows() {
        // `rs_factory::STANDARD` porte les douze couples `requestable → request
        // class` ; les sept classes de ce dossier y sont, et c'est ce qui permet
        // de dire qu'un demandable a une requête à lui sans réécrire la table.
        for kind in every_kind() {
            assert!(
                crate::rs_factory::requestable_named(kind.class_name()).is_some(),
                "{} has no row in rs_factory::STANDARD",
                kind.class_name()
            );
        }
    }

    #[test]
    fn the_family_of_a_kind_is_the_supertype_table_of_chain() {
        // Pas de seconde table : `chain::Type::supertypes` décide, et
        // `RequestHandler.java:151` est la même question — mais posée dans un
        // sens précis, que ce test avait inversé.
        //
        // Java prend l'ensemble des supertypes du **demandé**
        // (`:132` → `AbstractRequest.java:541` → `requested.getSuperClasses()`),
        // puis garde un résolveur si cet ensemble contient le type qu'il déclare
        // (`:151`). « Cette sorte est demandée comme un livrable » est donc
        // `Deliverable.accepts(famille)`, et non `famille.accepts(Deliverable)` :
        // la seconde écrit « un résolveur qui déclare `Tool` accepterait une
        // requête nue `IDeliverable` », ce que Java refuse aussi (l'ensemble de
        // `IDeliverable` est `{IDeliverable, IRetryable, IRequestable}`, il ne
        // contient pas `Tool.class`) et que personne ne déclare de toute façon.
        use crate::colony_requests::Type;
        for kind in every_kind() {
            let family = kind.family();
            assert!(
                Type::Deliverable.accepts(family),
                "{} is not asked as a deliverable",
                kind.class_name()
            );
        }
        // Le sens inverse reste faux, et c'est la différence que le test fixait
        // sans le dire : `Tool` et `Food` nomment une classe, pas une interface
        // (`Tool.java:22`, `Food.java:25`).
        assert!(!Type::Tool.accepts(Type::Deliverable));
        assert!(!Type::Food.accepts(Type::Deliverable));
        assert_eq!(Kind::Tool.family(), Type::Tool);
        assert_eq!(Kind::Food.family(), Type::Food);
        // `MinimumStack` hérite de `Stack` et `chain` ne les distingue pas.
        assert_eq!(Kind::MinimumStack.family(), Kind::Stack.family());
    }

    #[test]
    fn only_the_three_concrete_kinds_name_their_items() {
        for kind in every_kind() {
            assert_eq!(
                kind.is_concrete(),
                matches!(kind, Kind::Stack | Kind::MinimumStack | Kind::StackList),
                "{}",
                kind.class_name()
            );
        }
        assert!(Kind::StackList.keeps_a_stock());
        assert!(!Kind::Stack.keeps_a_stock());
    }

    #[test]
    fn a_copy_asking_for_nothing_is_refused_for_all_seven() {
        let item = ItemId::parse("item", "minecraft:ladder").expect("a name");
        let deliverable = |kind: Kind| -> Deliverable {
            match kind {
                Kind::Stack => Deliverable::Stack(Stack::new(item.clone(), 8).expect("a stack")),
                Kind::MinimumStack => {
                    Deliverable::Stack(Stack::minimum(item.clone(), 8).expect("a stack"))
                }
                Kind::StackList => Deliverable::List(
                    StackList::new(vec![item.clone()], "k", 8).expect("a list"),
                ),
                Kind::RequestTag => Deliverable::Tag(
                    RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
                        .expect("a request"),
                ),
                Kind::Tool => Deliverable::Tool(
                    Tool::any_level(EquipmentKind::Pickaxe).expect("a tool"),
                ),
                Kind::Food => Deliverable::Food(Food::new(8, 0).expect("a request")),
                Kind::Burnable => Deliverable::Burnable(Burnable::new(8).expect("a request")),
            }
        };
        for kind in every_kind() {
            assert_eq!(
                deliverable(kind).copy_with_count(0),
                Err(Refusal::EmptyQuantity { kind }),
                "{}",
                kind.class_name()
            );
        }
    }

    #[test]
    fn a_deliverable_answers_the_same_questions_whoever_asks() {
        // Une seule assertion par méthode, à travers les sept : c'est ce qui
        // prouve que le `match` de [`Deliverable`] couvre bien les sept variantes.
        let item = ItemId::parse("item", "minecraft:ladder").expect("a name");
        let all = [
            (Deliverable::Stack(Stack::new(item.clone(), 8).expect("a stack")), 8),
            (Deliverable::List(StackList::new(vec![item], "k", 8).expect("a list")), 8),
            (
                Deliverable::Tag(
                    RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
                        .expect("a request"),
                ),
                8,
            ),
            // `Tool.getCount()` vaut toujours 1 (`Tool.java:190-194`).
            (
                Deliverable::Tool(Tool::any_level(EquipmentKind::Pickaxe).expect("a tool")),
                1,
            ),
            (Deliverable::Food(Food::new(8, 0).expect("a request")), 8),
            (Deliverable::Burnable(Burnable::new(8).expect("a request")), 8),
        ];
        for (deliverable, expected) in &all {
            assert_eq!(deliverable.count(), *expected, "{}", deliverable.kind().class_name());
            assert!(!deliverable.short_display().text().is_empty());
            assert!(deliverable.result().is_none());
            // Seule `Food` dit non (`Food.java:260-264`).
            assert_eq!(
                deliverable.can_be_resolved_by_building(),
                deliverable.kind() != Kind::Food,
                "{}",
                deliverable.kind().class_name()
            );
            // Trois types nomment leurs objets, trois autres non.
            assert_eq!(
                !deliverable.requested_items().is_empty(),
                deliverable.kind().is_concrete(),
                "{}",
                deliverable.kind().class_name()
            );
        }
        // Une pile à plancher a un compte qui n'est pas son minimum.
        let partial = Deliverable::Stack(
            Stack::with_count(Kind::Stack, ItemId::parse("item", "minecraft:ladder").expect("id"), 8, 3)
                .expect("a stack"),
        );
        assert_eq!((partial.count(), partial.min_count()), (8, 3));
    }
}
