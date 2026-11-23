//! Les neuf modeles d'entites de raid : leurs parties, leurs boites, leurs
//! animations.
//!
//! Java reference : `core/client/model/raiders/` — **9 fichiers, 1 235 lignes** —
//! plus leurs trois bases dans `api/client/render/modeltype/`
//! (`AmazonModel`, `NorsemenModel`, `EgyptianModel`).
//!
//! **Une phrase.** Un raider est un humanoide vanilla dont six parties sur sept
//! sont remplacees par des boites decrites ici, cachees ou animees par trois
//! regles, et le registre d'une autre tranche enregistre le maillage.
//!
//! | [`MODELS`] | classe Java | base | parties | boites | texture | [`Anim`] |
//! | --- | --- | --- | --- | --- | --- | --- |
//! | `amazon` | `ModelAmazon` | `AmazonModel` | 12 | 36 | 128×128 | `Amazon` |
//! | `amazon_chief` | `ModelAmazonChief` | `AmazonModel` | 21 | 83 | 128×128 | `Amazon` |
//! | `amazon_spearman` | `ModelAmazonSpearman` | `AmazonModel` | 11 | 36 | 128×128 | `Amazon` |
//! | `shield_maiden` | `ModelShieldmaiden` | `NorsemenModel` | 10 | 21 | 124×64 | `None` |
//! | `norsemen_archer` | `ModelArcherNorsemen` | `NorsemenModel` | 8 | 18 | 124×64 | `None` |
//! | `norsemen_chief` | `ModelChiefNorsemen` | `NorsemenModel` | 15 | 135 | 128×64 | `None` |
//! | `mummy` | `ModelMummy` | `EgyptianModel` | 14 | 13 | 64×64 | `Mummy` |
//! | `archer_mummy` | `ModelArcherMummy` | `EgyptianModel` | 14 | 13 | 64×64 | `Mummy` |
//! | `pharao` | `ModelPharaoh` | `EgyptianModel` | 20 | 38 | 128×64 | `Pharaoh` |
//!
//! Neuf lignes, **111 parties et 380 boites distinctes** (125 et 393 en comptant
//! `archer_mummy` deux fois : sa table est celle de `mummy`).
//!
//! # Deux premices du brief, verifiees contre la source
//!
//! 1. **« neuf fichiers, neuf geometries » — faux, il y en a huit.**
//!    `ModelArcherMummy.java` et `ModelMummy.java` ne different que par trois
//!    lignes : l'import d'`AbstractEntityEgyptianRaider`, le javadoc et le nom de
//!    classe (mesure : `diff ModelMummy.java ModelArcherMummy.java` rend
//!    exactement ces trois hunks). Meme `createMesh` — 14 parties, 13 boites,
//!    memes nombres — et meme `setupAnim`. Ce qui distingue un archer momie d'une
//!    momie est **le fichier de texture** (`archer_mummy.png` contre
//!    `mummy.png`, deux images differentes de 64×64), pas le modele. Le portage
//!    suit : une table, deux lignes de [`MODELS`].
//! 2. **« les etats marche, attaque, mort » — un seul des trois existe dans ces
//!    fichiers, et pas sous le nom qu'on attend.** Aucun des neuf ne lit
//!    l'attaque ni la mort (Java ne les passe meme pas a `setupAnim` : les cinq
//!    arguments sont `limbSwing`, `limbSwingAmount`, `ageInTicks`, `netHeadYaw`,
//!    `headPitch`). La marche n'arrive qu'au pharaon, par l'angle de ses jambes.
//!    [`anim::DRIVEN`] est la table exacte des entrees lues, et
//!    [`anim::Input::Attack`] / [`anim::Input::Death`] y sont absents **par
//!    mesure**. Le detail est dans l'en-tete de [`anim`].
//!
//! Deux autres choses que le brief ne dit pas et qui changent le portage :
//!
//! - **les parties viennent de vanilla, pas des neuf fichiers.** Chaque
//!   `createMesh` part de `HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F)`
//!   (`ModelAmazon.java:26`) et en remplace **six** parties sur sept. La
//!   septieme — `hat` — survit a la construction dans les neuf cas, et les neuf
//!   constructeurs la cachent (`hat.visible = false`, `ModelAmazon.java:21`).
//!   C'est pourquoi [`Model::bake`] fait deux gestes et non un : cuire le
//!   maillage, puis cacher ;
//! - **l'amazone est decalee deux fois** : le maillage pose `head` a `-3` et
//!   `AmazonModel.setupAnim` retire encore 3 a chaque image. Voir [`anim`].
//!
//! # Ce que ce module ne fait pas
//!
//! **Rien de graphique, rien de lourd.** Aucun fichier ouvert, aucun appel a
//! l'hote, aucun `VertexConsumer` : un maillage est une valeur, une pose est de
//! l'arithmetique, et les 47 tests de ces six fichiers tournent sans jeu, sans
//! wasm et sans ressources preparees.
//!
//! **Le registre n'est pas ici.** `src/model_registry` appartient a une autre
//! tranche ; ce module lui donne la fonction qu'elle appelle —
//! [`register_layers`], de la forme exacte de `Hooks::register_layer_definitions`
//! (`collect`, `(String, LayerDefinition)`) — et l'identifiant que le jeu attend,
//! `<mod>:<nom>#<nom>` (`ClientRegistryHandler.java:149-151` pour les amazones,
//! `:141-147` pour les momies et les norses). Si le registre n'appelle pas
//! [`register_layers`], les raiders gardent leur `minecraft:zombie` de
//! `data/minecolonies/horizon/entity_type/*.json` et sont dessines comme des
//! zombies : `MANQUANT.md` §5.
//!
//! **Ni texture ni renderer non plus** : le fichier PNG de chaque raider est deja
//! choisi dans `crate::render::entities` (`Renderer`, colonne `texture`, avec sa
//! regle d'index pour les norses), et la taille de ces images est ce que
//! [`Model::texture`] reprend — un test joint les deux tables par l'identifiant
//! de couche.

pub mod amazon;
pub mod anim;
pub mod egyptian;
pub mod mesh;
pub mod norsemen;

use mod_api::{LayerDefinition, MeshDefinition, ModelPart};

pub use anim::{Anim, Frame, Input};
pub use mesh::Refusal;

/// L'espace de noms de tout ce que le mod declare.
pub const NAMESPACE: &str = "minecolonies";

/// La seule partie que les neuf constructeurs cachent (`hat.visible = false`).
///
/// Ni `MeshDefinition` ni `LayerDefinition` ne portent de visibilite : c'est une
/// propriete du `ModelPart` cuit, donc du constructeur en Java et de
/// [`Model::bake`] ici.
pub const HIDDEN_PART: &str = "hat";

/// La classe Java dont un modele herite, dans `api/client/render/modeltype/`.
///
/// Elle decide de l'animation ([`Anim`]) et du type d'entite que la classe
/// accepte (`AmazonModel<T extends AbstractEntityMinecoloniesMonster>`,
/// `NorsemenModel` sans parametre).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    /// `AmazonModel` (`AmazonModel.java:11`), qui decale cinq parties en y.
    Amazon,
    /// `NorsemenModel` (`NorsemenModel.java:10`), vide : `HumanoidModel` nu.
    Norsemen,
    /// `EgyptianModel` (`EgyptianModel.java:10`), vide lui aussi.
    Egyptian,
}

impl Base {
    /// Le nom de la classe Java.
    pub const fn java_class(self) -> &'static str {
        match self {
            Base::Amazon => "AmazonModel",
            Base::Norsemen => "NorsemenModel",
            Base::Egyptian => "EgyptianModel",
        }
    }

    /// `fichier.java:ligne` de sa declaration.
    pub const fn source(self) -> &'static str {
        match self {
            Base::Amazon => "api/client/render/modeltype/AmazonModel.java:11",
            Base::Norsemen => "api/client/render/modeltype/NorsemenModel.java:10",
            Base::Egyptian => "api/client/render/modeltype/EgyptianModel.java:10",
        }
    }
}

/// Un des neuf modeles : son maillage, sa texture et son animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    /// Le chemin de couche, sans espace de noms : `amazon`, `pharao`.
    ///
    /// C'est le `ResourceLocation` du `ModelLayerLocation` **et** son nom de
    /// couche, qui sont la meme chaine dans les neuf cas
    /// (`ClientRegistryHandler.java:149-151`, `:141-147`).
    pub layer: &'static str,
    /// La classe Java qui construit le maillage.
    pub class: &'static str,
    /// Sa base, qui decide de l'animation.
    pub base: Base,
    /// Les parties, dans l'ordre de `createMesh`.
    pub parts: &'static [mesh::Part],
    /// La taille de la texture que Java passe a `LayerDefinition.create`.
    ///
    /// Mesuree deux fois le 23/11/2026 : le second argument de
    /// `LayerDefinition.create(mesh, W, H)` (`ModelAmazon.java:113`,
    /// `ModelShieldmaiden.java:86`, `ModelMummy.java:90`, ...) et la taille du
    /// PNG que le renderer charge (`file textures/entity/raiders/*.png`). Les
    /// neuf couples concordent — 128×128 pour les trois amazones, 124×64 pour la
    /// shieldmaiden et l'archer norse, 128×64 pour le chef norse et le pharaon,
    /// 64×64 pour les deux momies.
    pub texture: [u32; 2],
    /// La classe d'animation, deduite de `base` et du fichier.
    pub anim: Anim,
    /// La ligne du constructeur qui cache le chapeau, `fichier.java:ligne`.
    pub hides_hat_at: &'static str,
    /// `fichier.java:premiere-derniere` de la classe et de son `createMesh`.
    pub source: &'static str,
}

impl Model {
    /// L'identifiant de couche que le jeu enregistre : `minecolonies:amazon#amazon`.
    pub fn id(&self) -> String {
        format!("{NAMESPACE}:{}#{}", self.layer, self.layer)
    }

    /// L'identifiant sous lequel `crate::render::entities` nomme le modele :
    /// `minecolonies:amazon`, sans la couche.
    pub fn model_id(&self) -> String {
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

    /// Le maillage monte sur la grille de vanilla ([`mesh::build`]).
    pub fn mesh(&self) -> Result<MeshDefinition, Refusal> {
        mesh::build(self.parts)
    }

    /// Ce que `register_layer_definitions` enregistre : `LayerDefinition.create`.
    pub fn layer_definition(&self) -> Result<LayerDefinition, Refusal> {
        mesh::layer(self.parts, self.texture[0], self.texture[1])
    }

    /// Ce que le constructeur Java construit : le maillage cuit, chapeau cache.
    ///
    /// Deux gestes, dans l'ordre de Java : `bakeLayer` puis
    /// `hat.visible = false` (`ModelAmazon.java:18-22`). L'arbre rendu est pret
    /// pour [`Anim::apply`], qui suppose une remise a zero des poses a chaque
    /// image.
    pub fn bake(&self) -> Result<ModelPart, Refusal> {
        let mut root = self.layer_definition()?.bake_root();
        mesh::part_mut(&mut root, HIDDEN_PART, self.hides_hat_at)?.visible = false;
        Ok(root)
    }

    /// La taille de la texture, largeur puis hauteur.
    pub fn texture_size(&self) -> [u32; 2] {
        self.texture
    }
}

/// Les neuf modeles, dans l'ordre de `ClientRegistryHandler.registerLayerDefinitions`
/// (`:163-173`) : les amazones, puis les egyptiens, puis les norses.
///
/// Cet ordre-la n'est pas celui du tableau de l'en-tete (qui va par famille de
/// Java) : c'est celui du fichier qui les declare.
pub const MODELS: &[Model] = &[
    Model {
        layer: "amazon",
        class: "ModelAmazon",
        base: Base::Amazon,
        parts: amazon::AMAZON,
        texture: [128, 128],
        anim: Anim::Amazon,
        hides_hat_at: "ModelAmazon.java:21",
        source: "ModelAmazon.java:13-114",
    },
    Model {
        layer: "amazon_chief",
        class: "ModelAmazonChief",
        base: Base::Amazon,
        parts: amazon::CHIEF_AMAZON,
        texture: [128, 128],
        anim: Anim::Amazon,
        hides_hat_at: "ModelAmazonChief.java:21",
        source: "ModelAmazonChief.java:13-197",
    },
    Model {
        layer: "amazon_spearman",
        class: "ModelAmazonSpearman",
        base: Base::Amazon,
        parts: amazon::SPEARMAN_AMAZON,
        texture: [128, 128],
        anim: Anim::Amazon,
        hides_hat_at: "ModelAmazonSpearman.java:21",
        source: "ModelAmazonSpearman.java:13-111",
    },
    Model {
        layer: "mummy",
        class: "ModelMummy",
        base: Base::Egyptian,
        parts: egyptian::MUMMY,
        texture: [64, 64],
        anim: Anim::Mummy,
        hides_hat_at: "ModelMummy.java:23",
        source: "ModelMummy.java:14-91",
    },
    Model {
        layer: "archer_mummy",
        class: "ModelArcherMummy",
        base: Base::Egyptian,
        parts: egyptian::MUMMY,
        texture: [64, 64],
        anim: Anim::Mummy,
        hides_hat_at: "ModelArcherMummy.java:24",
        source: "ModelArcherMummy.java:15-92",
    },
    Model {
        layer: "pharao",
        class: "ModelPharaoh",
        base: Base::Egyptian,
        parts: egyptian::PHARAO,
        texture: [128, 64],
        anim: Anim::Pharaoh,
        hides_hat_at: "ModelPharaoh.java:23",
        source: "ModelPharaoh.java:15-152",
    },
    Model {
        layer: "shield_maiden",
        class: "ModelShieldmaiden",
        base: Base::Norsemen,
        parts: norsemen::SHIELDMAIDEN,
        texture: [124, 64],
        anim: Anim::None,
        hides_hat_at: "ModelShieldmaiden.java:17",
        source: "ModelShieldmaiden.java:11-87",
    },
    Model {
        layer: "norsemen_archer",
        class: "ModelArcherNorsemen",
        base: Base::Norsemen,
        parts: norsemen::ARCHER_NORSEMEN,
        texture: [124, 64],
        anim: Anim::None,
        hides_hat_at: "ModelArcherNorsemen.java:15",
        source: "ModelArcherNorsemen.java:9-74",
    },
    Model {
        layer: "norsemen_chief",
        class: "ModelChiefNorsemen",
        base: Base::Norsemen,
        parts: norsemen::CHIEF_NORSEMEN,
        texture: [128, 64],
        anim: Anim::None,
        hides_hat_at: "ModelChiefNorsemen.java:15",
        source: "ModelChiefNorsemen.java:9-219",
    },
];

/// Le modele d'un nom, sous les **trois** ecritures qui existent dans le depot.
///
/// | Ecriture | Qui l'ecrit |
/// | --- | --- |
/// | `amazon` | ce module, dans [`MODELS`] |
/// | `minecolonies:amazon` | `crate::render::entities` (colonne `model`) |
/// | `minecolonies:amazon#amazon` | le jeu, et [`register_layers`] |
///
/// Les trois designent la meme couche ; deux appelants reels, deux graphies, donc
/// les trois sont acceptees. Un nom qui ressemble mais ne designe pas un de ces
/// neuf modeles — une autre couche du meme modele (`#chest`), un raider sans
/// maillage (`barbarian`) — n'est refuse par aucune des trois.
pub fn from_layer(name: &str) -> Option<&'static Model> {
    MODELS.iter().find(|model| {
        model.layer == name || model.model_id() == name || model.id() == name
    })
}

/// Les neuf modeles, dans l'ordre de [`MODELS`].
pub fn models() -> impl Iterator<Item = &'static Model> {
    MODELS.iter()
}

/// Le maillage de chaque modele, pret pour `register_layer_definitions`.
///
/// C'est la forme exacte que le hook collecte — `Vec<(String, LayerDefinition)>`
/// (`crates/horizon-mod-vocab/src/hooks/register_layer_definitions.rs:46`) — pour
/// que la tranche du registre n'ait qu'a appeler cette fonction depuis son
/// `register_layer_definitions` sans rien savoir des maillages.
pub fn register_layers(out: &mut Vec<(String, LayerDefinition)>) -> Result<(), Refusal> {
    for model in MODELS {
        out.push((model.id(), model.layer_definition()?));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::entities::{Model as RenderModel, RENDERERS};

    #[test]
    fn nine_models_and_each_layer_is_unique() {
        assert_eq!(MODELS.len(), 9);
        let mut layers: Vec<&str> = MODELS.iter().map(|m| m.layer).collect();
        let before = layers.len();
        layers.sort_unstable();
        layers.dedup();
        assert_eq!(layers.len(), before, "deux modeles partagent une couche");
    }

    #[test]
    fn the_layer_id_is_the_shape_the_game_registers() {
        for model in MODELS {
            assert_eq!(
                model.id(),
                format!("{NAMESPACE}:{}#{}", model.layer, model.layer)
            );
            assert!(model.model_id().starts_with(&format!("{NAMESPACE}:")));
            assert!(!model.model_id().contains('#'));
        }
        assert_eq!(
            MODELS[0].id(),
            "minecolonies:amazon#amazon",
            "ClientRegistryHandler.java:149"
        );
    }

    #[test]
    fn every_model_is_a_renderer_s_layer_in_the_other_slice() {
        // Le raccord : `src/render/entities` dit deja quel modele chaque entite
        // demande ; ses neuf lignes de raider doivent tomber sur nos neuf.
        for model in MODELS {
            let model_id = model.model_id();
            assert!(
                RENDERERS
                    .iter()
                    .any(|r| matches!(r.model, RenderModel::Own(id) if id == model_id)),
                "{} n'est dans aucune ligne de RENDERERS",
                model.layer
            );
        }
        // Et le raccord ne va que dans un sens : neuf lignes de renderer portent
        // un modele du mod, et ce sont les notres plus le mercenaire.
        let owns: Vec<&str> = RENDERERS
            .iter()
            .filter_map(|r| match r.model {
                RenderModel::Own(id) => Some(id),
                _ => None,
            })
            .filter(|id| id.starts_with(&format!("{NAMESPACE}:")))
            .collect();
        // Dix aujourd'hui : les neuf raiders et le mercenaire. Le `>=` laisse
        // l'autre tranche ajouter un modele sans casser ce test, mais garde la
        // borne basse : si un renderer perd son maillage, on le voit.
        assert!(owns.len() >= 10, "neuf raiders et le mercenaire");
        assert_eq!(
            owns.iter().filter(|id| from_layer(id).is_some()).count(),
            9,
            "nos neuf couches doivent etre dans la table des renderers"
        );
    }

    #[test]
    fn the_counts_are_the_ones_the_tables_hold() {
        // 380 boites et 111 parties distinctes ; 393 et 125 en comptant deux fois
        // la table que les deux momies partagent.
        let mut distinct: Vec<&'static [mesh::Part]> = Vec::new();
        for model in MODELS {
            if !distinct.iter().any(|table| *table == model.parts) {
                distinct.push(model.parts);
            }
        }
        assert_eq!(distinct.len(), 8, "huit maillages pour neuf modeles");
        assert_eq!(
            distinct.iter().map(|t| t.len()).sum::<usize>(),
            111,
            "parties distinctes"
        );
        assert_eq!(
            distinct
                .iter()
                .map(|t| t.iter().map(|p| p.cubes.len()).sum::<usize>())
                .sum::<usize>(),
            380,
            "boites distinctes"
        );
        assert_eq!(
            MODELS.iter().map(|m| m.cube_count()).sum::<usize>(),
            393,
            "boites en comptant la table des deux momies deux fois"
        );
        assert_eq!(
            MODELS.iter().map(|m| m.parts().len()).sum::<usize>(),
            125,
            "parties en comptant la table des deux momies deux fois"
        );
    }

    #[test]
    fn the_two_mummies_share_one_table() {
        let mummy = from_layer("mummy").expect("momie");
        let archer = from_layer("archer_mummy").expect("archer momie");
        assert_eq!(mummy.parts, archer.parts);
        assert_eq!(mummy.anim, archer.anim);
        // Ce qui les distingue est la texture, pas le modele.
        assert_eq!(mummy.texture, archer.texture);
        assert_ne!(mummy.layer, archer.layer);
        assert_eq!(mummy.cube_count(), archer.cube_count());
    }

    #[test]
    fn every_model_bakes_and_the_hat_is_hidden_only_after_baking() {
        for model in MODELS {
            let mesh = model.mesh().expect("le maillage se monte");
            let raw = LayerDefinition::create(mesh, model.texture[0], model.texture[1]).bake_root();
            assert!(
                raw.get_child(HIDDEN_PART).expect("chapeau").visible,
                "{} : le maillage ne cache rien",
                model.layer
            );
            let baked = model.bake().expect("le modele se cuit");
            let hat = baked.get_child(HIDDEN_PART).expect("chapeau");
            assert!(!hat.visible, "{} garde son chapeau", model.layer);
            assert_eq!(
                hat.polygons.len(),
                6,
                "{} : le chapeau reste une boite grossie",
                model.layer
            );
        }
    }

    #[test]
    fn every_part_carries_its_java_source() {
        for model in MODELS {
            for part in model.parts() {
                assert!(
                    part.source.contains(".java:"),
                    "{} / {} n'a pas de source : {}",
                    model.layer,
                    part.name,
                    part.source
                );
            }
            assert!(model.source.contains(".java:"));
            assert_eq!(
                model.source.split(':').next().expect("fichier"),
                format!("{}.java", model.class)
            );
        }
    }

    #[test]
    fn every_hat_line_is_the_hiding_line_of_its_file() {
        // Neuf constructeurs, neuf `hat.visible = false` : la ligne citee doit
        // appartenir au fichier de la classe du modele.
        for model in MODELS {
            let file = model.hides_hat_at.split(':').next().expect("fichier");
            assert_eq!(
                file,
                format!("{}.java", model.class),
                "{} cache son chapeau depuis un autre fichier",
                model.layer
            );
        }
    }

    #[test]
    fn the_animation_follows_the_base_class() {
        for model in MODELS {
            match model.base {
                Base::Amazon => assert_eq!(model.anim, Anim::Amazon, "{}", model.layer),
                Base::Norsemen => assert_eq!(model.anim, Anim::None, "{}", model.layer),
                Base::Egyptian => assert!(
                    model.anim == Anim::Mummy || model.anim == Anim::Pharaoh,
                    "{}",
                    model.layer
                ),
            }
            assert!(model.base.source().contains(".java:"));
        }
        let count = |anim: Anim| MODELS.iter().filter(|m| m.anim == anim).count();
        assert_eq!(count(Anim::Amazon), 3);
        assert_eq!(count(Anim::None), 3);
        assert_eq!(count(Anim::Mummy), 2);
        assert_eq!(count(Anim::Pharaoh), 1);
    }

    #[test]
    fn the_texture_sizes_are_the_nine_measured_ones() {
        let size = |layer: &str| from_layer(layer).expect("modele").texture_size();
        assert_eq!(size("amazon"), [128, 128]);
        assert_eq!(size("amazon_chief"), [128, 128]);
        assert_eq!(size("amazon_spearman"), [128, 128]);
        assert_eq!(size("shield_maiden"), [124, 64]);
        assert_eq!(size("norsemen_archer"), [124, 64]);
        assert_eq!(size("norsemen_chief"), [128, 64]);
        assert_eq!(size("mummy"), [64, 64]);
        assert_eq!(size("archer_mummy"), [64, 64]);
        assert_eq!(size("pharao"), [128, 64]);
        for model in MODELS {
            let layer = model.layer_definition().expect("couche");
            assert_eq!(
                [layer.texture_width, layer.texture_height],
                model.texture,
                "{}",
                model.layer
            );
        }
    }

    #[test]
    fn the_registry_seam_fills_nine_unique_layers() {
        let mut out = Vec::new();
        register_layers(&mut out).expect("les neuf maillages se montent");
        assert_eq!(out.len(), 9);
        let mut ids: Vec<&str> = out.iter().map(|(id, _)| id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 9);
        assert_eq!(out[0].0, "minecolonies:amazon#amazon");
        assert_eq!(out[0].1.texture_width, 128);
    }

    #[test]
    fn a_layer_is_found_by_its_short_name_or_its_full_id() {
        for model in MODELS {
            assert_eq!(from_layer(model.layer).map(|m| m.layer), Some(model.layer));
            assert_eq!(from_layer(&model.id()).map(|m| m.layer), Some(model.layer));
        }
        assert!(
            from_layer("barbarian").is_none(),
            "les barbares n'ont pas de maillage"
        );
        // La forme de `crate::render::entities` est acceptee aussi.
        assert_eq!(
            from_layer("minecolonies:amazon").map(|m| m.layer),
            Some("amazon")
        );
        assert!(
            from_layer("minecolonies:amazon#chest").is_none(),
            "une autre couche du meme modele n'est pas la notre"
        );
        assert!(from_layer("minecolonies:barbarian").is_none());
    }

    #[test]
    fn every_model_has_the_six_parts_java_rewrites() {
        let rewritten = [
            "head",
            "body",
            "right_arm",
            "left_arm",
            "right_leg",
            "left_leg",
        ];
        for model in MODELS {
            for name in rewritten {
                assert!(
                    model.part(name).is_some(),
                    "{} n'a pas de partie {name}",
                    model.layer
                );
            }
        }
    }

    #[test]
    fn the_family_counts_match_the_java_registry() {
        // `ClientRegistryHandler.java:163-173` enregistre neuf couches de raider.
        assert_eq!(
            MODELS.iter().filter(|m| m.base == Base::Amazon).count(),
            3,
            "trois amazones"
        );
        assert_eq!(
            MODELS.iter().filter(|m| m.base == Base::Egyptian).count(),
            3,
            "deux momies et un pharaon"
        );
        assert_eq!(
            MODELS.iter().filter(|m| m.base == Base::Norsemen).count(),
            3,
            "une shieldmaiden, un archer, un chef"
        );
    }
}
