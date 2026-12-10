//! Les modeles d'entites ordinaires : villageois, gardiens d'animaux, objets.
//!
//! Java reference : `core/client/model/` — **95 fichiers, 9 168 lignes** — dont
//! 94 modeles et un `package-info.java`. Ce dossier la est decoupe en trois
//! tranches : le registre (`src/model_registry`), les neuf raiders
//! (`src/raider_models`), et **ce module**, qui prend les 85 fichiers restants :
//! 82 modeles de citoyens, le mercenaire, l'epouvantail et la lance.
//!
//! **Une phrase.** Un citoyen est un humanoide vanilla dont chaque fichier
//! redeclare les sept parties (avec une seconde peau grossie de 0.25 texel),
//! auquel il ajoute trois a vingt-huit parties d'habit ou d'outil, et dont
//! **quelques enfants seulement** apparaissent selon trois portes — au travail,
//! avec un chapeau autorise, ou une marque de rendu.
//!
//! | Fichier | Ce qu'il porte | Modeles |
//! | --- | --- | --- |
//! | [`core`] | `settler`, `citizen`, `citizen noble`, `aristocrat`, `child` | 10 |
//! | [`guards`] | `archer`, `knight` | 4 |
//! | [`herders`] | `cowfarmer`, `sheepfarmer` | 4 |
//! | [`objects`] | le mercenaire, l'epouvantail, la lance | 3 |
//! | [`marks`] | les regles de visibilite, et leur application a l'arbre cuit | — |
//! | [`rest`] | l'inventaire des 64 modeles qui restent, avec leurs comptes | — |
//!
//! **Mesure, pas memoire.** 85 fichiers, **1 513 parties et 2 786 boites** ; ce
//! module en porte **21 modeles, 298 parties, 500 boites** en entier (geometrie
//! exacte, poses, tailles de texture, regles), et inventorie les **64 autres**
//! (1 215 parties, 2 286 boites) dans [`rest`]. Les deux comptes se recoupent :
//! 298 + 1 215 = 1 513, 500 + 2 286 = 2 786.
//!
//! # Trois premices du brief, verifiees contre la source
//!
//! 1. **« villageois, animaux, objets » — il n'y a aucun modele d'animal.** Les
//!    85 fichiers sont 82 villageois, un mercenaire, un epouvantail et une lance.
//!    Ce que le brief appelle « animaux », ce sont les **gardiens** (`CowHerder`,
//!    `SwineHerder`, `ChickenHerder`, `RabbitHerder`, `Shepherd`) : [`herders`]
//!    porte les deux premieres familles en geometrie, [`rest`] inventorie les
//!    trois autres.
//! 2. **« 900 a 1 300 lignes » ne tient pas avec « les valeurs exactes pour
//!    chacun ».** Une partie par ligne, 1 513 parties font a elles seules plus de
//!    1 500 lignes ; les 9 raiders ont pris 2 608 lignes pour 380 boites. Le choix
//!    fait ici est dit et compte : 21 modeles en entier, 64 inventories, et
//!    `RAPPORT.md` §5 nomme les 64 et leurs boites. Rien n'est « a moitie porte »
//!    en silence : un modele de [`rest`] n'a **aucune** geometrie, et
//!    [`geometry`] le refuse en le nommant.
//! 3. **« le registre est deja porte » — oui, et il attend une fonction.** Les 42
//!    lignes de `crate::render::models::MODEL_TYPES` portent deja le nom de
//!    couche, le nombre de textures et la regle de chemin PNG ; ce module ne les
//!    recopie pas, il leur donne la couche que le jeu cuit
//!    ([`register_layers`]) et un test joint les deux tables.
//!
//! Trois choses que le brief ne dit pas et qui changent le portage :
//!
//! - **six des 82 constructeurs ne cachent pas le chapeau** (courier et druide et
//!   enchanter, deux sexes) : `hat.visible = false` est absent de leur corps
//!   (`FemaleCourierModel.java:20-23`). Les 18 modeles portes qui cachent le leur
//!   citent leur ligne dans [`Model::hides_hat_at`], et `bake` ne cache que ceux-la ;
//! - **la lance ne cuit jamais sa couche** : `SpearModel.createLayer()`
//!   (`SpearModel.java:31-50`) n'a aucun appelant, `RendererSpear` cuit la couche
//!   vanilla `ModelLayers.TRIDENT` (`RendererSpear.java:37`) ;
//! - **`displayHat` avale deja l'endormissement** (`CitizenModel.java:118`), donc
//!   `entity.getPose() != SLEEPING && displayHat(entity)` — la regle du chapeau de
//!   l'aristocrate (`FemaleAristocratModel.java:132`) — vaut `displayHat`. Les deux
//!   sont ecrites ainsi dans [`marks`], avec la ligne qui le prouve.
//!
//! # Ce que ce module ne fait pas, et ou c'est dit
//!
//! Aucun fichier ouvert, aucune texture lue, aucun appel a l'hote : les 18 tests de
//! [`mod tests`], les 16 de [`marks`] et les 7 de [`rest`] tournent sans jeu, sans
//! wasm et sans ressource preparee. Ce qui manque a l'API — et non au port — est
//! dans `MANQUANT.md`. Ce qui manque au **port** est dans `RAPPORT.md` §5 et dans
//! [`rest`].
//!
//! # Le site d'appel qui manque (mesure T-0149, 10/12/2026)
//!
//! `nomme_dehors = 0`, re-mesure : `grep -rn "crate::client_models" src` hors ce
//! dossier ne rend que `pub mod client_models;` (`src/lib.rs:171`). Il n'y a donc
//! aucun appelant reel dans l'arbre, et celui que Java fait ne peut pas etre pose
//! depuis ce module : `ClientRegistryHandler.registerLayerDefinitions`
//! (`ClientRegistryHandler.java:159` ; mercenaire `:161`, epouvantail `:175`,
//! enfants `:179-184`, citoyens et gardes `:198-254`) est le pendant de
//! `Hooks::register_layer_definitions`, qui ne vit que dans l'unique
//! `impl Hooks for Mod` de `src/lib.rs:302`. Ce fichier — et `src/lib.rs` — sont
//! hors des `owns` de T-0149 ; la ligne a poser la-bas est celle-ci :
//!
//! ```text
//! fn register_layer_definitions(&self, _context: &RegistrationContext,
//!                               event: &mut RegisterLayerDefinitionsEvent<'_>) {
//!     client_models::register_layers(event.layers).expect("les 21 maillages se montent");
//! }
//! ```
//!
//! Second maillon, meme hors perimetre : le renderer du citoyen garde
//! `model: Model::Player` (`src/render/entities.rs:151`) la ou Java cuit le modele
//! du type (`RenderBipedCitizen.java:82-83`, `MANQUANT.md` §3). Sans ces deux
//! lignes, les 21 couches restent enregistrables et jamais enregistrees — la
//! lance comprise, couche portee que Java ne demande jamais (`MANQUANT.md` §5).

pub mod core;
pub mod guards;
pub mod herders;
pub mod marks;
pub mod objects;
pub mod rest;

use crate::raider_models::{HIDDEN_PART, mesh};
use mod_api::{LayerDefinition, MeshDefinition, ModelPart, PartId};

pub use marks::{Frame, MarkRow, Rule, apply};
pub use rest::{REMAINING, Rest};

/// L'espace de noms de tout ce que le mod declare.
pub const NAMESPACE: &str = "minecolonies";

/// La grille de depart d'un `createMesh`.
///
/// 84 des 85 fichiers partent de `HumanoidModel.createMesh(CubeDeformation.NONE,
/// 0.0F)` ; la lance part de `new MeshDefinition()` (`SpearModel.java:33`), une
/// grille **vide**, et c'est la seule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    /// `HumanoidModel.createMesh(...)`: sept parties deja la, `hat` comprise.
    Humanoid,
    /// `new MeshDefinition()` : racine nue, aucune partie.
    Empty,
}

/// La classe Java dont un modele herite.
///
/// Elle decide de ce que le modele **peut** faire : `CitizenModel` apporte
/// `displayHat` (`CitizenModel.java:114-123`) et les deux portes de
/// [`marks::Rule::State`] ; `HumanoidModel` n'apporte rien ; `Model` est un
/// modele sans animation du tout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Super {
    /// `CitizenModel` — 82 fichiers (`MaleFarmerModel.java:17`).
    Citizen,
    /// `HumanoidModel` — le mercenaire (`MercenaryModel.java:12`).
    Humanoid,
    /// `net.minecraft.client.model.Model` — l'epouvantail et la lance
    /// (`ScarecrowModel.java:22`, `SpearModel.java:22`).
    Model,
}

impl Super {
    /// Le nom de la classe Java.
    pub const fn java_class(self) -> &'static str {
        match self {
            Super::Citizen => "CitizenModel",
            Super::Humanoid => "HumanoidModel",
            Super::Model => "Model",
        }
    }
}

/// Un des 21 modeles portes : son maillage, sa texture et ses regles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    /// Le nom de couche : `male_settler`, `mercenary`. C'est la **location** du
    /// `ModelLayerLocation`, qui est aussi son nom de couche dans tous les cas
    /// (`ClientRegistryHandler.java:56-137`).
    pub layer: &'static str,
    /// La classe Java qui construit le maillage.
    pub class: &'static str,
    /// Sa classe de base.
    pub superclass: Super,
    /// Sa grille de depart.
    pub grid: Grid,
    /// La taille passee a `LayerDefinition.create(mesh, W, H)`.
    pub size: [u32; 2],
    /// Ses parties, dans l'ordre du fichier Java, socle compris.
    pub parts: &'static [mesh::Part],
    /// Ses regles de visibilite (`setupAnim`).
    pub marks: &'static [MarkRow],
    /// `fichier.java:ligne` du `hat.visible = false` de son constructeur, ou
    /// `None` quand le modele n'en a pas (`ScarecrowModel`, `SpearModel`) ou quand
    /// le constructeur ne le cache pas (`FemaleCourierModel`).
    pub hides_hat_at: Option<&'static str>,
    /// `fichier.java:premiere-derniere` de la classe.
    pub source: &'static str,
}

impl Model {
    /// Une ligne de [`MODELS`], dans l'ordre de `ClientRegistryHandler`.
    const fn new(
        layer: &'static str,
        class: &'static str,
        superclass: Super,
        grid: Grid,
        size: [u32; 2],
        parts: &'static [mesh::Part],
        marks: &'static [MarkRow],
        hides_hat_at: Option<&'static str>,
        source: &'static str,
    ) -> Model {
        Model {
            layer,
            class,
            superclass,
            grid,
            size,
            parts,
            marks,
            hides_hat_at,
            source,
        }
    }

    /// L'identifiant de couche que le jeu enregistre : `minecolonies:male_settler#male_settler`.
    pub fn id(&self) -> String {
        format!("{NAMESPACE}:{}#{}", self.layer, self.layer)
    }

    /// L'identifiant sous lequel `crate::render::models` nomme la couche :
    /// `minecolonies:male_settler`, sans le `#`.
    pub fn layer_id(&self) -> String {
        format!("{NAMESPACE}:{}", self.layer)
    }

    /// Ses parties, dans l'ordre de `createMesh`.
    pub fn parts(&self) -> &'static [mesh::Part] {
        self.parts
    }

    /// Le nombre de boites de la table.
    pub fn cube_count(&self) -> usize {
        self.parts.iter().map(|part| part.cubes.len()).sum()
    }

    /// La partie `name`, si ce modele la declare.
    pub fn part(&self, name: &str) -> Option<&'static mesh::Part> {
        self.parts.iter().find(|part| part.name == name)
    }

    /// Le maillage monte sur sa grille de depart.
    ///
    /// C'est `createMesh` : `HumanoidModel.createMesh` (ou une racine nue), puis
    /// un `addOrReplaceChild` par partie, dans l'ordre du fichier. Une partie
    /// deja presente est remplacee — c'est ainsi que les sept parties de vanilla
    /// disparaissent une a une.
    pub fn mesh(&self) -> Result<MeshDefinition, mesh::Refusal> {
        let grid = match self.grid {
            Grid::Humanoid => mesh::humanoid(),
            Grid::Empty => MeshDefinition::new(),
        };
        mount(grid, self.parts)
    }

    /// Ce que `registerLayerDefinitions` enregistre : `LayerDefinition.create`.
    pub fn layer_definition(&self) -> Result<LayerDefinition, mesh::Refusal> {
        Ok(LayerDefinition::create(
            self.mesh()?,
            self.size[0],
            self.size[1],
        ))
    }

    /// Ce que le constructeur Java construit : le maillage cuit, chapeau cache.
    ///
    /// Deux gestes, dans l'ordre de Java : `bakeLayer` puis `hat.visible = false`
    /// (`MaleSettlerModel.java:16-19`). Un modele sans chapeau cache ne fait que
    /// le premier.
    pub fn bake(&self) -> Result<ModelPart, mesh::Refusal> {
        let mut root = self.layer_definition()?.bake_root();
        if let Some(at) = self.hides_hat_at {
            mesh::part_mut(&mut root, HIDDEN_PART, at)?.visible = false;
        }
        Ok(root)
    }

    /// Applique les regles de `setupAnim` a l'arbre cuit.
    ///
    /// C'est `Model::bake` puis `super.setupAnim(...)` : une image, une remise a
    /// zero des autres poses n'est pas faite ici, `ModelPart::reset_all_poses`
    /// existant deja dans le SDK.
    pub fn pose(&self, root: &mut ModelPart, frame: &Frame<'_>) -> Result<(), Refusal> {
        marks::apply(self.layer, root, self.marks, frame)
    }
}

/// Monte une table sur une grille deja commencee.
///
/// C'est le corps de `raider_models::mesh::build` sans son point de depart
/// (`humanoid()`), parce qu'une des 85 classes — la lance — part d'une racine
/// nue. La boucle est la meme : un parent doit etre declare avant son enfant, ce
/// que Java ne verifie pas et paierait d'un `NullPointerException` au premier
/// `getChild` ; ici c'est [`mesh::Refusal::ParentMissing`].
fn mount(mut grid: MeshDefinition, table: &'static [mesh::Part]) -> Result<MeshDefinition, mesh::Refusal> {
    let root = grid.root();
    let mut ids: Vec<(&'static str, PartId)> = Vec::new();
    for vanilla in mesh::HUMANOID {
        if let Some(id) = grid.child(root, vanilla.name) {
            ids.push((vanilla.name, id));
        }
    }
    for part in table {
        let parent = if part.parent == mesh::ROOT {
            root
        } else {
            ids.iter()
                .find(|entry| entry.0 == part.parent)
                .map(|entry| entry.1)
                .ok_or(mesh::Refusal::ParentMissing {
                    part: part.name,
                    parent: part.parent,
                })?
        };
        let id = grid.add_or_replace_child(
            parent,
            part.name,
            mesh::cubes(part.cubes),
            part.pose.to_part_pose(),
        );
        ids.push((part.name, id));
    }
    Ok(grid)
}

/// Ce que ce module refuse : jamais un `unwrap` sur une table venue du Java.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// La table elle-meme est fausse (parent absent, partie absente).
    Mesh(mesh::Refusal),
    /// Une regle d'animation nomme un chemin que le modele n'a pas.
    MarkPathMissing {
        /// La couche du modele.
        layer: &'static str,
        /// Le chemin demande, `body/dress`.
        path: &'static str,
        /// `fichier.java:ligne` de la regle.
        source: &'static str,
    },
    /// La couche existe dans le dossier Java mais sa geometrie n'est pas portee.
    NotPorted {
        /// La couche demandee.
        layer: &'static str,
    },
    /// Le nom ne designe aucune couche du dossier, portee ou non.
    Unknown {
        /// Le nom recu.
        name: String,
    },
}

impl Refusal {
    /// La phrase a mettre dans un journal ou un rapport.
    pub fn message(&self) -> String {
        match self {
            Refusal::Mesh(inner) => inner.message(),
            Refusal::MarkPathMissing {
                layer,
                path,
                source,
            } => format!("`{layer}` n'a pas de partie `{path}` (`{source}`)"),
            Refusal::NotPorted { layer } => format!(
                "la couche `{layer}` est inventoriee dans `rest` mais sa geometrie n'est pas portee"
            ),
            Refusal::Unknown { name } => format!("`{name}` ne designe aucune couche de `core/client/model`"),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl From<mesh::Refusal> for Refusal {
    fn from(inner: mesh::Refusal) -> Refusal {
        Refusal::Mesh(inner)
    }
}

/// Les 21 modeles portes, groupes par famille puis dans l'ordre des sexes.
///
/// 18 citoyens (les cinq types sans metier, les deux gardes, deux familles de
/// gardiens), et les trois objets. L'ordre n'est pas celui de
/// `ClientRegistryHandler` (qui declare ses couches dans un ordre arbitraire,
/// `:56-137`) : c'est celui des cinq fichiers qui portent les tables. Chaque ligne
/// porte sa taille de texture mesuree et sa ligne de chapeau.
pub const MODELS: &[Model] = &[
    Model::new("male_settler", "MaleSettlerModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::MALE_SETTLER, marks::NONE, Some("MaleSettlerModel.java:18"), "MaleSettlerModel.java:1-49"),
    Model::new("female_settler", "FemaleSettlerModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::FEMALE_SETTLER, marks::NONE, Some("FemaleSettlerModel.java:18"), "FemaleSettlerModel.java:1-57"),
    Model::new("male_citizen", "MaleCitizenModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::MALE_CITIZEN, marks::MALE_CITIZEN, Some("MaleCitizenModel.java:19"), "MaleCitizenModel.java:1-72"),
    Model::new("female_citizen", "FemaleCitizenModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::FEMALE_CITIZEN, marks::FEMALE_CITIZEN, Some("FemaleCitizenModel.java:20"), "FemaleCitizenModel.java:1-71"),
    Model::new("male_citizennoble", "MaleNobleModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::MALE_NOBLE, marks::MALE_NOBLE, Some("MaleNobleModel.java:19"), "MaleNobleModel.java:1-75"),
    Model::new("female_citizennoble", "FemaleNobleModle", Super::Citizen, Grid::Humanoid, [128, 128],
        core::FEMALE_NOBLE, marks::FEMALE_NOBLE, Some("FemaleNobleModle.java:21"), "FemaleNobleModle.java:1-114"),
    Model::new("male_aristocrat", "MaleAristocratModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::MALE_ARISTOCRAT, marks::MALE_ARISTOCRAT, Some("MaleAristocratModel.java:19"), "MaleAristocratModel.java:1-67"),
    Model::new("female_aristocrat", "FemaleAristocratModel", Super::Citizen, Grid::Humanoid, [128, 128],
        core::FEMALE_ARISTOCRAT, marks::FEMALE_ARISTOCRAT, Some("FemaleAristocratModel.java:25"), "FemaleAristocratModel.java:1-150"),
    Model::new("male_child", "MaleChildModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::MALE_CHILD, marks::MALE_CHILD, Some("MaleChildModel.java:21"), "MaleChildModel.java:1-72"),
    Model::new("female_child", "FemaleChildModel", Super::Citizen, Grid::Humanoid, [128, 64],
        core::FEMALE_CHILD, marks::NONE, Some("FemaleChildModel.java:19"), "FemaleChildModel.java:1-55"),
    Model::new("male_archer", "MaleArcherModel", Super::Citizen, Grid::Humanoid, [128, 64],
        guards::MALE_ARCHER, marks::MALE_ARCHER, Some("MaleArcherModel.java:22"), "MaleArcherModel.java:1-84"),
    Model::new("female_archer", "FemaleArcherModel", Super::Citizen, Grid::Humanoid, [128, 64],
        guards::FEMALE_ARCHER, marks::FEMALE_ARCHER, Some("FemaleArcherModel.java:22"), "FemaleArcherModel.java:1-89"),
    Model::new("male_knight", "MaleKnightModel", Super::Citizen, Grid::Humanoid, [128, 64],
        guards::MALE_KNIGHT, marks::MALE_KNIGHT, Some("MaleKnightModel.java:20"), "MaleKnightModel.java:1-68"),
    Model::new("female_knight", "FemaleKnightModel", Super::Citizen, Grid::Humanoid, [128, 64],
        guards::FEMALE_KNIGHT, marks::FEMALE_KNIGHT, Some("FemaleKnightModel.java:21"), "FemaleKnightModel.java:1-80"),
    Model::new("male_cowfarmer", "MaleCowHerderModel", Super::Citizen, Grid::Humanoid, [128, 64],
        herders::MALE_COW_HERDER, marks::MALE_COW_HERDER, Some("MaleCowHerderModel.java:23"), "MaleCowHerderModel.java:1-84"),
    Model::new("female_cowfarmer", "FemaleCowHerderModel", Super::Citizen, Grid::Humanoid, [128, 64],
        herders::FEMALE_COW_HERDER, marks::FEMALE_COW_HERDER, Some("FemaleCowHerderModel.java:22"), "FemaleCowHerderModel.java:1-88"),
    Model::new("male_sheepfarmer", "MaleShepherdModel", Super::Citizen, Grid::Humanoid, [128, 64],
        herders::MALE_SHEPHERD, marks::MALE_SHEPHERD, Some("MaleShepherdModel.java:21"), "MaleShepherdModel.java:1-93"),
    Model::new("female_sheepfarmer", "FemaleShepherdModel", Super::Citizen, Grid::Humanoid, [128, 64],
        herders::FEMALE_SHEPHERD, marks::FEMALE_SHEPHERD, Some("FemaleShepherdModel.java:21"), "FemaleShepherdModel.java:1-93"),
    Model::new("mercenary", "MercenaryModel", Super::Humanoid, Grid::Humanoid, [128, 64],
        objects::MERCENARY, marks::NONE, Some("MercenaryModel.java:17"), "MercenaryModel.java:1-48"),
    Model::new("scarecrow", "ScarecrowModel", Super::Model, Grid::Humanoid, [128, 64],
        objects::SCARECROW, marks::NONE, None, "ScarecrowModel.java:1-125"),
    Model::new("spear", "SpearModel", Super::Model, Grid::Empty, [32, 32],
        objects::SPEAR, marks::NONE, None, "SpearModel.java:1-66"),
];

/// Le modele d'un nom, sous les trois ecritures qui existent dans le depot.
///
/// | Ecriture | Qui l'ecrit |
/// | --- | --- |
/// | `male_settler` | ce module, dans [`MODELS`] |
/// | `minecolonies:male_settler` | `crate::render::models` (colonne `male_layer`) |
/// | `minecolonies:male_settler#male_settler` | le jeu, et [`register_layers`] |
pub fn from_layer(name: &str) -> Option<&'static Model> {
    MODELS
        .iter()
        .find(|model| model.layer == name || model.layer_id() == name || model.id() == name)
}

/// Les 21 modeles, dans l'ordre de [`MODELS`].
pub fn models() -> impl Iterator<Item = &'static Model> {
    MODELS.iter()
}

/// La geometrie d'une couche : portee, ou refusee en la nommant.
///
/// C'est le seul chemin pour un appelant qui tient un nom de couche plutot qu'une
/// ligne de [`MODELS`] : un nom de [`rest`] est refuse par
/// [`Refusal::NotPorted`], pas rendu vide — un maillage vide donnerait un citoyen
/// invisible sans le dire.
pub fn geometry(layer: &str) -> Result<&'static Model, Refusal> {
    if let Some(model) = from_layer(layer) {
        return Ok(model);
    }
    if let Some(row) = rest::find(layer) {
        return Err(Refusal::NotPorted { layer: row.layer });
    }
    Err(Refusal::Unknown {
        name: layer.to_string(),
    })
}

/// Le maillage de chaque modele porte, pret pour `register_layer_definitions`.
///
/// C'est la forme exacte que le hook collecte — `Vec<(String, LayerDefinition)>`
/// (`crates/horizon-mod-vocab/src/hooks/register_layer_definitions.rs:46`) — pour
/// que la tranche du registre n'ait qu'a appeler cette fonction.
///
/// **21 couches, dont 18 des 82 couches de citoyens** : les 64 autres sont
/// nommees dans [`rest`] et leur `LayerDefinition` n'existe pas encore, donc les
/// enregistrer serait mentir.
pub fn register_layers(out: &mut Vec<(String, LayerDefinition)>) -> Result<(), Refusal> {
    for model in MODELS {
        out.push((model.id(), model.layer_definition()?));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::models::MODEL_TYPES;

    /// Les 24 couches de citoyens portees, dans l'ordre.
    const CITIZEN_LAYERS: [&str; 18] = [
        "male_settler",
        "female_settler",
        "male_citizen",
        "female_citizen",
        "male_citizennoble",
        "female_citizennoble",
        "male_aristocrat",
        "female_aristocrat",
        "male_child",
        "female_child",
        "male_archer",
        "female_archer",
        "male_knight",
        "female_knight",
        "male_cowfarmer",
        "female_cowfarmer",
        "male_sheepfarmer",
        "female_sheepfarmer",
    ];

    #[test]
    fn twenty_one_models_and_each_layer_is_unique() {
        assert_eq!(MODELS.len(), 21);
        let mut layers: Vec<&str> = MODELS.iter().map(|m| m.layer).collect();
        let before = layers.len();
        layers.sort_unstable();
        layers.dedup();
        assert_eq!(layers.len(), before, "deux modeles partagent une couche");
    }

    #[test]
    fn the_layer_id_is_the_shape_the_game_registers() {
        for model in MODELS {
            assert_eq!(model.id(), format!("{NAMESPACE}:{}#{}", model.layer, model.layer));
            assert!(!model.layer_id().contains('#'));
        }
        assert_eq!(MODELS[0].id(), "minecolonies:male_settler#male_settler");
        assert_eq!(MODELS[0].layer_id(), "minecolonies:male_settler");
    }

    #[test]
    fn the_eighteen_citizen_layers_are_the_registry_s_own() {
        // Le raccord : `crate::render::models::MODEL_TYPES` declare deja, pour ses
        // 42 types, le nom de couche que le jeu cuit. Nos 18 couches de citoyens
        // doivent y etre, et leur classe doit etre celle du fichier.
        let mut found = 0;
        for layer in CITIZEN_LAYERS {
            let model = from_layer(layer).expect("couche portee");
            let row = MODEL_TYPES
                .iter()
                .find(|t| t.male_layer == model.layer_id() || t.female_layer == Some(model.layer_id().as_str()))
                .unwrap_or_else(|| panic!("{layer} n'est dans aucune ligne de MODEL_TYPES"));
            assert!(row.source.contains(".java:"));
            found += 1;
        }
        assert_eq!(found, 18);
        // Les trois objets ne sont pas des types de citoyen : aucune ligne ne les
        // nomme, et c'est mesure ici pour que personne ne les y ajoute.
        for layer in ["mercenary", "scarecrow", "spear"] {
            let model = from_layer(layer).expect("objet");
            assert!(
                MODEL_TYPES
                    .iter()
                    .all(|t| t.male_layer != model.layer_id() && t.female_layer != Some(model.layer_id().as_str())),
                "{layer} n'est pas un type de citoyen"
            );
        }
    }

    #[test]
    fn the_counts_are_the_ones_the_tables_hold() {
        // 298 parties, 500 boites portees ; 1 215 et 2 286 dans `rest` ; 1 513 et
        // 2 786 dans le dossier Java entier (85 fichiers).
        let parts: usize = MODELS.iter().map(|m| m.parts().len()).sum();
        let boxes: usize = MODELS.iter().map(Model::cube_count).sum();
        assert_eq!(parts, 298);
        assert_eq!(boxes, 500);
        assert_eq!(parts + rest::part_count(), 1_513);
        assert_eq!(boxes + rest::box_count(), 2_786);
    }

    #[test]
    fn the_five_jobless_types_and_the_two_guards_are_all_there() {
        for name in ["settler", "citizen", "citizennoble", "aristocrat", "child", "archer", "knight"] {
            for sex in ["male_", "female_"] {
                let layer = format!("{sex}{name}");
                assert!(from_layer(&layer).is_some(), "{layer} manque");
            }
        }
        // Deux familles de gardiens sur cinq : les trois autres sont dans `rest`.
        for name in ["cowfarmer", "sheepfarmer"] {
            for sex in ["male_", "female_"] {
                assert!(from_layer(&format!("{sex}{name}")).is_some());
            }
        }
    }

    #[test]
    fn every_part_carries_its_java_source() {
        for model in MODELS {
            for part in model.parts() {
                assert!(
                    part.source.contains(".java:") && !part.source.starts_with(':'),
                    "{} / {} : source `{}`",
                    model.layer,
                    part.name,
                    part.source
                );
                assert_eq!(
                    part.source.split(':').next().expect("fichier"),
                    format!("{}.java", model.class),
                    "{} cite une autre classe",
                    model.layer
                );
            }
            assert!(model.source.contains(".java:"));
            assert_eq!(model.source.split(".java:").next().expect("fichier"), model.class);
        }
    }

    #[test]
    fn every_model_bakes_and_only_the_declared_hats_are_hidden() {
        for model in MODELS {
            let baked = model.bake().expect("le modele se cuit");
            match model.hides_hat_at {
                Some(at) => {
                    let hat = baked.get_child(HIDDEN_PART).expect("chapeau");
                    assert!(!hat.visible, "{} cache son chapeau", model.layer);
                    assert_eq!(hat.polygons.len(), 6, "{} : le chapeau reste une boite", model.layer);
                    assert!(at.contains(".java:") && at.starts_with(model.class), "{} : {at}", model.layer);
                }
                None => {
                    // Sans cache declare, le chapeau de la grille reste visible —
                    // quand la grille en a un : la lance part d'une racine nue.
                    if model.grid == Grid::Humanoid {
                        let hat = baked.get_child(HIDDEN_PART).expect("chapeau de la grille");
                        assert!(hat.visible, "{} ne cache rien", model.layer);
                    }
                }
            }
        }
    }

    #[test]
    fn the_grids_are_the_two_java_ones() {
        // 84 fichiers partent de l'humanoide, la lance d'une racine nue.
        let empty: Vec<&str> = MODELS.iter().filter(|m| m.grid == Grid::Empty).map(|m| m.layer).collect();
        assert_eq!(empty, ["spear"]);
        for model in MODELS {
            let mesh = model.mesh().expect("maillage");
            let root = mesh.root();
            let head = mesh.child(root, "head").is_some();
            assert_eq!(head, model.grid == Grid::Humanoid, "{} : grille {}", model.layer, model.grid == Grid::Humanoid);
        }
        // La lance n'a que ses trois parties, et pas de `hat`.
        let spear = from_layer("spear").expect("lance");
        let baked = spear.bake().expect("lance cuite");
        let handle = baked.get_child("handle").expect("manche");
        assert_eq!(handle.polygons.len(), 12, "deux boites, six faces chacune");
        assert!(handle.get_child("arrow_flair").is_some(), "une partie non nommee par le parseur");
        assert!(handle.get_child("arrow_head").is_some());
        assert!(baked.get_child("head").is_none(), "la grille vide n'a pas de tete");
        assert!(baked.get_child(HIDDEN_PART).is_none());
    }

    #[test]
    fn the_texture_sizes_are_the_measured_ones() {
        let size = |layer: &str| from_layer(layer).expect("modele").size;
        assert_eq!(size("female_citizennoble"), [128, 128], "FemaleNobleModle.java:122");
        assert_eq!(size("female_aristocrat"), [128, 128], "FemaleAristocratModel.java:122");
        assert_eq!(size("spear"), [32, 32], "SpearModel.java:50");
        assert_eq!(size("male_settler"), [128, 64]);
        let mut big = 0;
        for model in MODELS {
            let layer = model.layer_definition().expect("couche");
            assert_eq!([layer.texture_width, layer.texture_height], model.size, "{}", model.layer);
            if model.size == [128, 128] {
                big += 1;
            }
        }
        assert_eq!(big, 2, "deux modeles seulement passent a 128x128");
    }

    #[test]
    fn the_superclass_and_the_hat_line_agree_with_the_file() {
        for model in MODELS {
            match model.superclass {
                Super::Citizen => assert_eq!(model.grid, Grid::Humanoid),
                Super::Humanoid => {
                    assert_eq!(model.class, "MercenaryModel");
                    assert_eq!(model.grid, Grid::Humanoid);
                }
                Super::Model => assert!(model.class == "ScarecrowModel" || model.class == "SpearModel"),
            }
        }
    }

    #[test]
    fn a_layer_is_found_by_its_short_name_or_its_full_id() {
        for model in MODELS {
            assert_eq!(from_layer(model.layer).map(|m| m.layer), Some(model.layer));
            assert_eq!(from_layer(&model.id()).map(|m| m.layer), Some(model.layer));
            assert_eq!(from_layer(&model.layer_id()).map(|m| m.layer), Some(model.layer));
        }
        assert!(from_layer("male_settler#male_settler").is_none());
        assert!(from_layer("minecolonies:male_farmer").is_none(), "pas portee");
    }

    #[test]
    fn geometry_refuses_a_known_but_unported_layer_by_naming_it() {
        let ok = geometry("male_citizen").expect("portee");
        assert_eq!(ok.class, "MaleCitizenModel");
        let missing = geometry("male_farmer").expect_err("pas portee");
        assert_eq!(missing, Refusal::NotPorted { layer: "male_farmer" });
        assert!(missing.message().contains("male_farmer"));
        let unknown = geometry("male_huscarl").expect_err("inconnue");
        assert!(matches!(unknown, Refusal::Unknown { .. }));
        assert!(unknown.to_string().contains("male_huscarl"));
    }

    #[test]
    fn the_registry_seam_fills_twenty_one_unique_layers() {
        let mut out = Vec::new();
        register_layers(&mut out).expect("les 21 maillages se montent");
        assert_eq!(out.len(), 21);
        let mut ids: Vec<&str> = out.iter().map(|(id, _)| id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 21);
        assert_eq!(out[0].0, "minecolonies:male_settler#male_settler");
        assert_eq!(out[0].1.texture_width, 128);
        assert_eq!(out[20].1.texture_width, 32, "la lance a une texture 32x32");
    }

    #[test]
    fn the_spear_is_dead_code_in_java_and_the_port_says_so() {
        // `RendererSpear` cuit `ModelLayers.TRIDENT` (`RendererSpear.java:37`) ;
        // `SpearModel.createLayer()` (`:31`) n'a aucun appelant.
        let spear = from_layer("spear").expect("lance");
        assert_eq!(spear.size, [32, 32]);
        assert_eq!(spear.part("handle").map(|p| p.cubes.len()), Some(2));
        assert_eq!(spear.cube_count(), 4);
        assert_eq!(spear.hides_hat_at, None);
    }

    #[test]
    fn the_three_families_are_the_three_superclasses() {
        let count = |sup: Super| MODELS.iter().filter(|m| m.superclass == sup).count();
        assert_eq!(count(Super::Citizen), 18, "dix-huit villageois");
        assert_eq!(count(Super::Humanoid), 1, "le mercenaire");
        assert_eq!(count(Super::Model), 2, "l'epouvantail et la lance");
        assert_eq!(Super::Citizen.java_class(), "CitizenModel");
        assert_eq!(Super::Humanoid.java_class(), "HumanoidModel");
        assert_eq!(Super::Model.java_class(), "Model");
    }

    #[test]
    fn every_table_declares_its_parents_before_its_children() {
        // Ce que `mount` exige, et que Java ne verifie pas : un parent declare
        // avant son enfant. La grille de depart fournit les sept parties de
        // vanilla, donc un parent de premier niveau n'a pas besoin d'etre dans la
        // table.
        for model in MODELS {
            let mut seen: Vec<&str> = mesh::HUMANOID.iter().map(|p| p.name).collect();
            for part in model.parts() {
                if part.parent != mesh::ROOT {
                    assert!(
                        seen.contains(&part.parent),
                        "{} : `{}` nomme `{}` avant sa declaration",
                        model.layer,
                        part.name,
                        part.parent
                    );
                }
                seen.push(part.name);
            }
        }
    }

    #[test]
    fn nothing_in_this_module_opens_a_file_or_calls_a_host() {
        let sources = [
            include_str!("mod.rs"),
            include_str!("core.rs"),
            include_str!("guards.rs"),
            include_str!("herders.rs"),
            include_str!("objects.rs"),
            include_str!("marks.rs"),
            include_str!("rest.rs"),
        ];
        for source in sources {
            // Le corps de ce test cite les chaines qu'il interdit : on ne lit que
            // ce qui precede sa declaration.
            let rule = source
                .split("fn nothing_in_this_module_opens_a_file")
                .next()
                .unwrap_or("");
            assert!(!rule.contains("std::fs"), "un fichier ouvert");
            assert!(!rule.contains("std::net"), "une socket");
            assert!(!rule.contains("std::process"), "un processus");
            assert!(!rule.contains("Host"), "un appel a l'hote");
            assert!(!rule.contains("include_bytes!"), "une ressource embarquee");
        }
    }

    #[test]
    fn the_hat_hiding_line_is_the_one_of_the_file() {
        for model in MODELS {
            if let Some(at) = model.hides_hat_at {
                assert!(at.starts_with(model.class), "{} : {at}", model.layer);
            }
        }
        // Les six modeles de citoyens qui ne cachent pas leur chapeau ne sont pas
        // dans cette tranche ; ceux qui y sont le cachent tous.
        let without_hat: Vec<&str> = MODELS
            .iter()
            .filter(|m| m.superclass == Super::Citizen && m.hides_hat_at.is_none())
            .map(|m| m.layer)
            .collect();
        assert!(without_hat.is_empty(), "{without_hat:?}");
    }
}

