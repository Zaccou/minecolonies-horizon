//! Les deux types de recette que MineColonies déclare lui-même : l'enregistrement, et la
//! lecture typée des quatre fichiers.
//!
//! # La question, et la réponse mesurée
//!
//! **Oui** : l'API de mods d'Horizon sait enregistrer un type de recette propre à un mod.
//! La surface est dans le SDK installé, pas dans une supposition :
//!
//! | Ce qu'il faut | `fichier:ligne` |
//! | --- | --- |
//! | déclarer un type de recette | `.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/crafting_recipes.rs:180-181` (`register_recipe_type`) |
//! | enregistrer un sérialiseur **lu seulement** (jamais matché par le moteur) | `.../parts/recipe_serializers.rs:53-64` (`register_read_only_recipe_serializer`), `:1-4` (le contrat : « the engine publishes its source JSON through recipes_of_type and never matches it ») |
//! | enregistrer un sérialiseur **brut** (JSON conservé tel quel) | `.../parts/recipe_serializers.rs:65-69` (`register_raw_recipe_serializer`), `:36-52` (`Raw`) |
//! | enregistrer un type **fabriqué** (avec `matches`/`assemble`) | `.../parts/crafting_recipes.rs:159-170` (`register_crafting_recipe_serializer`), `:79-106` (`CraftingRecipeKind`) |
//! | l'application réelle de l'enregistrement | `.horizon/sdk/api/crates/horizon-mod-api/src/parts/crafting_recipes.rs:3-51` |
//! | `Registrar` en hérite | `.horizon/sdk/api/crates/horizon-mod-vocab/generated/parts_modules.rs:82` |
//! | relire les recettes en jeu | `.../src/host/recipes.rs:9-29` (`recipes_of_type`, qui rend le `json` du fichier pour un type de mod) |
//!
//! **Ce que la réponse ne couvre pas** : `matches`/`assemble` d'un type fabriqué ne reçoivent
//! aucun `Host` (`parts/crafting_recipes.rs:86-94`) et `ItemKey` est opaque
//! (`.../src/item/types.rs:35`, `pub struct ItemKey(pub(crate) u32)`). Un type **fabriqué** qui
//! nomme des items ne peut donc pas être écrit aujourd'hui : c'est `MANQUANT.md` §1 de ce
//! dossier, avec la signature proposée. Les deux types sont donc enregistrés **lus seulement**,
//! ce que Java fait pour `composting` (`Recipe<Container>` dont `matches` rend `false`,
//! `CompostRecipe.java:79-83`) et non pour `zero_waste` (`ZeroWasteRecipe.java:38`).
//!
//! # Ce que le moteur fait d'un type inconnu — la raison écrite était fausse
//!
//! La note reprise dans `MANQUANTS.md` et dans `src/crafting/register.rs` dit qu'un type
//! inconnu fait refuser **toute** la table. Dans l'arbre épinglé, c'est faux, et deux
//! `fichier:ligne` le disent :
//!
//! - `crates/horizon-client/src/crafting.rs:1626-1636` : un fichier dont le `type` ne commence pas
//!   par `minecraft:` devient un `RecipeSnapshot` de son type — il est **gardé** ;
//! - `:1637-1642` : il est rangé dans `by_type` puis `continue` — il ne coûte rien aux autres
//!   fichiers, et il est relisible par `Host::recipes_of_type` ;
//! - `:1509` : la vérification des **types d'ingrédient** (la seule qui jette un fichier,
//!   `:1521-1527`) n'est faite que pour les fichiers dont le `type` est `minecraft:`
//!   (`:1486-1488`) — donc jamais pour ces quatre-là ;
//! - la citation d'origine, `crafting/mod_kinds.rs:24-43`, ne désigne **aucun fichier** : ni ce
//!   chemin ni la chaîne « unregistered recipe serializer » n'existent dans l'arbre épinglé.
//!
//! Enregistrer ces deux types n'est donc pas ce qui évite une catastrophe ; c'est ce qui rend
//! chaque fichier **typé, vérifié au chargement et relisible** au lieu d'être une donnée opaque
//! que personne ne lit.
//!
//! # Les quatre fichiers, et pourquoi ils ne sont pas déplacés ici
//!
//! Ils restent dans `recettes-custom/`. Deux mesures l'imposent, aucune n'est un choix :
//!
//! 1. `data/minecolonies/horizon/recipe/` **est refusé par la clôture de contenu** :
//!    `crates/horizon-mod-package/src/content.rs:1148-1166` n'accepte sous
//!    `data/<ns>/horizon/` que `block/`, `item/`, `mob_effect/`, `creative_tab/`, `fluid/`,
//!    `entity_type/` et `menu/`, et nomme l'erreur pour tout le reste. Un fichier là-dedans
//!    empêcherait le paquet de se charger.
//! 2. `data/minecolonies/recipe/` est le bon dossier pour le moteur
//!    (`.../host/recipes.rs:10-11`), mais un autre module du port l'interdit par test :
//!    `src/recipes_content/mod.rs:116-159` compte exactement 154 fichiers et refuse la présence
//!    de `minecolonies:composting` / `minecolonies:zero_waste` dans ce dossier. Déplacer les
//!    quatre fichiers le fait échouer, et ce test n'appartient pas à ce dossier-ci.
//!
//! Le déplacement est donc une décision d'orchestration (deux lignes à changer dans
//! `src/recipes_content/mod.rs`, plus `MANQUANTS.md` à régénérer) ; `MANQUANT.md` §2 de ce
//! dossier la décrit. Tant qu'elle n'est pas prise, la table du moteur garde 154 recettes et
//! les quatre fichiers sont lisibles ici, hors table.
//!
//! # Qui appelle [`register`]
//!
//! `Hooks::register` de `src/lib.rs` — le seul hook où un mod déclare un type. Ce dossier ne
//! peut pas l'écrire (`src/lib.rs` ne lui appartient pas), et **`src/crafting/register.rs:56`
//! déclare déjà les deux mêmes noms** en brut : brancher les deux refuserait le démarrage
//! (« registered recipe type … twice », `horizon-mod-api/src/parts/crafting_recipes.rs:12-17`,
//! `:40-46`). Un seul des deux doit être appelé — celui-ci, qui valide les fichiers.

pub mod composting;
pub mod zero_waste;

pub use composting::{parse as parse_composting, CompostingKind};
pub use zero_waste::{parse as parse_zero_waste, ZeroWasteKind};

use mod_api::{RecipeSerializer, Registrar};

/// Le nom de sérialiseur **et** de type de recette de `composting` : Java enregistre le même
/// chemin deux fois (`ModRecipeSerializerInitializer.java:21-22`), et le fichier écrit ce nom
/// dans son champ `type`.
pub const COMPOSTING: &str = "minecolonies:composting";

/// Le nom de sérialiseur de `zero_waste` (`ModRecipeSerializerInitializer.java:24`).
pub const ZERO_WASTE: &str = "minecolonies:zero_waste";

/// Le type de recette que `zero_waste` déclare : celui de la vanille, parce que
/// `ZeroWasteRecipe` étend `ShapelessRecipe` et n'enregistre aucun `RecipeType`
/// (`ZeroWasteRecipe.java:38`, `:56-61`).
pub const CRAFTING: &str = "minecraft:crafting";

/// Une déclaration : le nom que les fichiers écrivent, le type qu'il sert, et le sérialiseur
/// qui l'implémente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    /// La valeur du champ `type` d'un fichier, et le nom du sérialiseur enregistré.
    pub serializer: &'static str,
    /// Le type de recette que ce sérialiseur sert.
    pub recipe_type: &'static str,
    /// Le sérialiseur, par sa variante : `RecipeSerializer` a un type associé, donc il ne
    /// s'efface pas en `dyn` et la table nomme la variante à la place.
    pub kind: Kind,
}

/// Les deux sérialiseurs de ce dossier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `minecolonies:composting` — un barème, lu seulement.
    Composting,
    /// `minecolonies:zero_waste` — une recette sans forme, lue seulement pour l'instant.
    ZeroWaste,
}

/// Les deux déclarations, dans l'ordre où [`register`] les pose.
///
/// **C'est la seule source** : [`register`] la parcourt, et les tests la comparent aux quatre
/// fichiers. Retirer une ligne retire à la fois le type et son sérialiseur, et fait échouer
/// `every_file_names_a_declared_type` au lieu de laisser un fichier sans réponse.
pub static REGISTRATIONS: [Registration; 2] = [
    Registration {
        serializer: COMPOSTING,
        recipe_type: COMPOSTING,
        kind: Kind::Composting,
    },
    Registration {
        serializer: ZERO_WASTE,
        recipe_type: CRAFTING,
        kind: Kind::ZeroWaste,
    },
];

/// La déclaration d'un nom de sérialiseur, si ce module le déclare.
pub fn registration(serializer: &str) -> Option<&'static Registration> {
    REGISTRATIONS
        .iter()
        .find(|declared| declared.serializer == serializer)
}

/// Les trois gestes que [`register`] demande à un `Registrar`, nommés.
///
/// Aucun `Registrar` factice n'est exporté par le SDK (`PartRegistrar::new` est
/// `pub(crate)`, `horizon-mod-api/src/parts/shared.rs:99`), et ses deux helpers sont des
/// méthodes inhérentes sur `dyn Registrar` qui retombent **toutes les deux** sur
/// `add_recipe_serializer` (`parts/recipe_serializers.rs:65-69` : le brut passe par le
/// lu-seulement avec `Raw`). Un faux `dyn Registrar` ne pourrait donc pas distinguer un
/// enregistrement lu d'un enregistrement brut. Cette couture nomme les trois gestes :
/// [`Live`] les transmet au SDK, et le test les compte.
trait Recipes {
    fn register_recipe_type(&mut self, name: &str);
    fn register_read_only_recipe_serializer<S: RecipeSerializer>(
        &mut self,
        name: &str,
        recipe_type: &str,
        serializer: S,
    );
    /// Jamais demandé par [`register`] : c'est précisément ce que le test vérifie (« aucun
    /// brut »). La méthode existe pour que cette absence soit observable, d'où l'`allow`.
    #[allow(dead_code)]
    fn register_raw_recipe_serializer(&mut self, name: &str, recipe_type: &str);
}

/// Le `Registrar` du jeu, vu par [`register`] : chaque geste part tel quel au SDK.
struct Live<'a>(&'a mut dyn Registrar);

impl Recipes for Live<'_> {
    fn register_recipe_type(&mut self, name: &str) {
        self.0.register_recipe_type(name);
    }

    fn register_read_only_recipe_serializer<S: RecipeSerializer>(
        &mut self,
        name: &str,
        recipe_type: &str,
        serializer: S,
    ) {
        self.0
            .register_read_only_recipe_serializer(name, recipe_type, serializer);
    }

    fn register_raw_recipe_serializer(&mut self, name: &str, recipe_type: &str) {
        self.0.register_raw_recipe_serializer(name, recipe_type);
    }
}

/// Déclare les deux types, une fois, depuis `Hooks::register`.
///
/// Les deux sont enregistrés **lus seulement** : le moteur publie leur JSON par
/// `Host::recipes_of_type` et ne les matche jamais (`parts/recipe_serializers.rs:1-4`). C'est
/// exactement ce que fait déjà le jeu pour `composting`, dont le `matches` rend `false`
/// (`CompostRecipe.java:79-83`) ; pour `zero_waste` c'est la limite décrite dans `MANQUANT.md`
/// §1, pas une lecture du Java.
///
/// Un type de recette propre à un mod doit être déclaré avant son sérialiseur
/// (`parts/crafting_recipes.rs:180-181`, dont dépend `parts/recipe_serializers.rs:65-66`) ;
/// `minecraft:crafting` n'a pas à l'être (`horizon-mod-api/src/parts/crafting_recipes.rs:192-203`),
/// d'où le test sur [`CRAFTING`].
pub fn register(registrar: &mut dyn Registrar) {
    declare(&mut Live(registrar));
}

/// Le corps de [`register`], au-dessus de la couture [`Recipes`] que les tests comptent.
fn declare(recipes: &mut impl Recipes) {
    for entry in REGISTRATIONS.iter() {
        if entry.recipe_type != CRAFTING {
            recipes.register_recipe_type(entry.recipe_type);
        }
        match entry.kind {
            Kind::Composting => recipes.register_read_only_recipe_serializer(
                entry.serializer,
                entry.recipe_type,
                CompostingKind,
            ),
            Kind::ZeroWaste => recipes.register_read_only_recipe_serializer(
                entry.serializer,
                entry.recipe_type,
                ZeroWasteKind,
            ),
        }
    }
}

/// Décode un fichier par le type qu'il écrit, et rend son JSON **tel quel**.
///
/// C'est le chemin de lecture en jeu : `Host::recipes_of_type(kind)` rend des `Recipe` dont le
/// `json` est le fichier (`host/recipes.rs:9-16`, `item/crafting.rs:143-175`), et
/// [`parse_composting`] / [`parse_zero_waste`] en tirent la valeur typée.
///
/// Un type que ce module ne déclare pas est un refus nommé, jamais un silence.
pub fn decode(serializer: &str, json: &str) -> Result<String, String> {
    match serializer {
        COMPOSTING => CompostingKind.decode(json),
        ZERO_WASTE => ZeroWasteKind.decode(json),
        other => Err(format!("crafting.refusal.unknown_kind: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::serde_json::Value as Json;
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    /// Le dossier que le moteur lit (`host/recipes.rs:10-11`).
    const PACK: &str = "data/minecolonies/recipe";
    /// Le dossier où les quatre fichiers sont tenus.
    const HELD: &str = "recettes-custom";

    fn manifest() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn json_files(dir: &Path) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                    .filter(|path| path.to_string_lossy().ends_with(".json"))
                    .collect()
            })
            .unwrap_or_default();
        paths.sort();
        paths
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    /// Le `type` d'un fichier de recette, ou un échec qui nomme le fichier.
    fn declared_type(text: &str, path: &Path) -> String {
        let json: Json = mod_api::serde_json::from_str(text)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        json.get("type")
            .and_then(Json::as_str)
            .unwrap_or_else(|| panic!("{}: no type field", path.display()))
            .to_owned()
    }

    /// Les fichiers des deux dossiers qui écrivent un type déclaré ici, dans les deux sens :
    /// tenus hors table, ou déjà déplacés dans le dossier du moteur.
    fn custom_files() -> Vec<(PathBuf, String)> {
        let root = manifest();
        let mut files = Vec::new();
        for dir in [root.join(HELD), root.join(PACK)] {
            for path in json_files(&dir) {
                let text = read(&path);
                if registration(&declared_type(&text, &path)).is_some() {
                    files.push((path, text));
                }
            }
        }
        files.sort_by(|left, right| left.0.cmp(&right.0));
        files
    }

    #[test]
    fn every_file_names_a_declared_type() {
        // Quatre fichiers, deux types : c'est le fait mesuré du dossier.
        let files = custom_files();
        assert_eq!(
            files.len(),
            4,
            "les quatre fichiers de recettes maison doivent rester trouvables \
             (dans `{HELD}/` ou dans `{PACK}/`)"
        );

        let mut names: Vec<String> = files
            .iter()
            .map(|(path, _)| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "compostables.json",
                "compostables_poor.json",
                "compostables_rich.json",
                "soy_milk.json",
            ],
            "un cinquième fichier d'un type maison, ou un fichier disparu"
        );

        // **Le test qui échoue si un enregistrement est retiré** : chaque fichier doit nommer
        // une entrée de `REGISTRATIONS`, et un type non déclaré n'a pas de sérialiseur.
        let mut declared = BTreeSet::new();
        for (path, text) in &files {
            let name = declared_type(text, path);
            assert!(
                registration(&name).is_some(),
                "{} nomme {name}, que `REGISTRATIONS` ne déclare pas : le fichier n'aurait \
                 aucun sérialiseur",
                path.display()
            );
            declared.insert(name);
        }
        assert_eq!(
            declared,
            BTreeSet::from([COMPOSTING.to_owned(), ZERO_WASTE.to_owned()]),
            "les deux types que `ModRecipeSerializerInitializer.java:21-24` enregistre"
        );
        assert_eq!(REGISTRATIONS.len(), declared.len(), "une déclaration sans fichier");
    }

    #[test]
    fn every_file_decodes_through_its_declared_kind() {
        // `decode` rend le fichier **verbatim** (le contenu se copie, il ne se réécrit pas) et
        // ne le rend que s'il passe les règles du Java.
        for (path, text) in custom_files() {
            let name = declared_type(&text, &path);
            let value = decode(&name, &text)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert_eq!(value, text, "{}: le JSON doit ressortir tel quel", path.display());
        }
    }

    #[test]
    fn an_undeclared_type_is_a_named_refusal() {
        assert_eq!(
            decode("minecolonies:not_a_recipe", "{}"),
            Err("crafting.refusal.unknown_kind: minecolonies:not_a_recipe".to_owned())
        );
    }

    #[test]
    fn the_engine_table_is_the_same_before_and_after_this_module() {
        // Le compte, dans les deux sens : ce module n'ajoute ni ne retire **aucune** recette à
        // la table du moteur. 154 avant, 154 après ; les quatre fichiers maison restent
        // lisibles à côté tant qu'ils ne sont pas déplacés (voir `MANQUANT.md` §2).
        let pack = manifest().join(PACK);
        let in_pack = json_files(&pack).len();
        let moved = custom_files()
            .iter()
            .filter(|entry| entry.0.as_path().starts_with(pack.as_path()))
            .count();
        assert_eq!(
            in_pack,
            crate::recipes_content::MEASURED_RECIPES.files + moved,
            "la table du moteur = les 154 recettes converties, plus les fichiers maison \
             seulement s'ils ont été déplacés"
        );
        assert_eq!(
            in_pack, 154,
            "avant : 154 fichiers dans `{PACK}/`, aucun des quatre types maison (mesuré)"
        );
    }

    /// Un `Registrar` qui ne déclare rien et se souvient de ce qu'on lui demande.
    #[derive(Default)]
    struct Recording {
        recipe_types: Vec<String>,
        read_only: Vec<(String, String)>,
        raw: usize,
    }

    impl Recipes for Recording {
        fn register_recipe_type(&mut self, name: &str) {
            self.recipe_types.push(name.to_owned());
        }

        fn register_read_only_recipe_serializer<S: RecipeSerializer>(
            &mut self,
            name: &str,
            recipe_type: &str,
            _serializer: S,
        ) {
            self.read_only
                .push((name.to_owned(), recipe_type.to_owned()));
        }

        fn register_raw_recipe_serializer(&mut self, _name: &str, _recipe_type: &str) {
            self.raw += 1;
        }
    }

    #[test]
    fn composting_and_zero_waste_are_registered_read_only() {
        let mut recording = Recording::default();
        declare(&mut recording);
        assert_eq!(
            recording.recipe_types,
            [COMPOSTING.to_owned()],
            "seul `composting` a un type à lui ; `zero_waste` répond à `minecraft:crafting`"
        );
        assert_eq!(
            recording.read_only,
            [
                (COMPOSTING.to_owned(), COMPOSTING.to_owned()),
                (ZERO_WASTE.to_owned(), CRAFTING.to_owned()),
            ],
            "deux sérialiseurs lus seulement, chacun sur son type"
        );
        assert_eq!(
            recording.raw, 0,
            "aucun sérialiseur brut : un brut ne valide pas le fichier au chargement"
        );
    }

    #[test]
    fn the_registered_names_are_the_types_the_files_write() {
        assert_eq!(COMPOSTING, crate::crafting::Kind::Composting.type_name());
        assert_eq!(ZERO_WASTE, crate::crafting::Kind::ZeroWaste.type_name());
    }

    #[test]
    fn the_two_names_belong_to_the_namespace_the_package_declares() {
        // `horizon-mod.toml` declares `namespaces = ["minecolonies"]`, and a mod
        // cannot register a name outside it.
        assert_eq!(COMPOSTING.split_once(':').map(|(ns, _)| ns), Some("minecolonies"));
        assert_eq!(ZERO_WASTE.split_once(':').map(|(ns, _)| ns), Some("minecolonies"));
        assert_eq!(CRAFTING, "minecraft:crafting");
    }
}
