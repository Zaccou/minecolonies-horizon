//! Les treize cultures de `modules/specific/`, une par fichier, dans l'ordre de
//! `ModBuildingExtensionsInitializer.java:25-71`.
//!
//! | # | Module | Fichier Java | Lignes | Famille | Item | Bloc posé | Positions | Recherche |
//! | ---: | --- | --- | ---: | --- | --- | --- | ---: | --- |
//! | 1 | [`SugarCane`] | `SugarCanePlantModule.java` | 46 | montante | `sugar_cane` | `sugar_cane` | 20 | — |
//! | 2 | [`Cactus`] | `CactusPlantModule.java` | 46 | montante | `cactus` | `cactus` | 20 | — |
//! | 3 | [`Bamboo`] | `BambooPlantModule.java` | 79 | montante (6→16) | `bamboo` | `bamboo` | 20 | jungle |
//! | 4 | [`Cocoa`] | `CocoaPlantModule.java` | 87 | arborescente | `cocoa_beans` | `cocoa` | 20 | jungle |
//! | 5 | [`Vine`] | `VinePlantModule.java` | 79 | pourcentage (20 %) | `vine` | `vine` | 20 | jungle |
//! | 6 | [`Kelp`] | `KelpPlantModule.java` | 107 | montante (2→25, eau) | `kelp` | `kelp` | 20 | mer |
//! | 7 | [`Seagrass`] | `SeagrassPlantModule.java` | 87 | bonemealée (50 %) | `seagrass` | `seagrass` | **121** | mer |
//! | 8 | [`SeaPickle`] | `SeapicklePlantModule.java` | 117 | bonemealée + décision | `sea_pickle` | `sea_pickle` | **10** | — |
//! | 9 | [`GlowBerries`] | `GlowBerriesPlantModule.java` | 55 | descendante | `glow_berries` | `cave_vines` | 20 | exotique |
//! | 10 | [`WeepingVines`] | `WeepingVinesPlantModule.java` | 79 | descendante (2→25) | `weeping_vines` | `weeping_vines` | 20 | Nether |
//! | 11 | [`TwistingVines`] | `TwistingVinesPlantModule.java` | 79 | montante (2→25) | `twisting_vines` | `twisting_vines` | 20 | Nether |
//! | 12 | [`CrimsonPlants`] | `CrimsonPlantsPlantModule.java` | 58 | bonemealée (35 %) | `crimson_fungus` | `crimson_fungus` | **121** | Nether |
//! | 13 | [`WarpedPlants`] | `WarpedPlantsPlantModule.java` | 58 | bonemealée (35 %) | `warped_fungus` | `warped_fungus` | **121** | Nether |
//!
//! **Les positions de travail ne sont pas 20 partout.** `getMaxWorkingPositions` n'a que
//! deux surcharges dans `modules/` : la famille bonemealée rend **121**
//! (`BoneMealedPlantModule.java:37`, `:181-184`), la pickle de mer **10**
//! (`SeapicklePlantModule.java:37`, `:97-101`), et les onze autres gardent le défaut de 20
//! (`AbstractPlantationModule.java:115-118`). Un champ tronqué à 20 en silence perdrait 101
//! positions sur un blueprint qui en marque 121.
//!
//! **977 lignes de Java, treize fichiers** — c'est la mesure du brief, à un fichier près :
//! il en annonce douze, `WeepingVinesPlantModule.java` manque à sa liste, et le total des
//! treize fait exactement les 977 lignes annoncées.
//!
//! **Trois cultures ne demandent aucune recherche** — la canne à sucre, le cactus et la
//! pickle de mer ne surchargent pas `getRequiredResearchEffect` et rendent donc le `null`
//! d'`AbstractPlantationModule.java:87-91`. Les dix autres se partagent quatre effets :
//! `plantationjungle` (bambou, cacao, vigne), `plantationsea` (varech, herbe marine),
//! `plantationnether` (les quatre du Nether), `plantationexotic` (baie lumineuse).
//!
//! **Deux cultures posent un bloc différent de leur item** : le cacao (fève → cabosse) et
//! la baie lumineuse (baie → liane). C'est pour ça que
//! [`super::SpecificModule::planted_block`] existe à côté de
//! [`super::SpecificModule::item`].

pub mod bamboo;
pub mod cactus;
pub mod cocoa;
pub mod crimson_plants;
pub mod glow_berries;
pub mod kelp;
pub mod sea_pickle;
pub mod seagrass;
pub mod sugar_cane;
pub mod twisting_vines;
pub mod vine;
pub mod warped_plants;
pub mod weeping_vines;

pub use bamboo::Bamboo;
pub use cactus::Cactus;
pub use cocoa::Cocoa;
pub use crimson_plants::CrimsonPlants;
pub use glow_berries::GlowBerries;
pub use kelp::Kelp;
pub use sea_pickle::SeaPickle;
pub use seagrass::Seagrass;
pub use sugar_cane::SugarCane;
pub use twisting_vines::TwistingVines;
pub use vine::Vine;
pub use warped_plants::WarpedPlants;
pub use weeping_vines::WeepingVines;
