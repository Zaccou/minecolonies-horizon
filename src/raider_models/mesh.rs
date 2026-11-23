//! Un modele d'entite comme **donnee** : des parties nommees, une pose chacune,
//! et les boites qui les remplissent.
//!
//! Java reference : `net.minecraft.client.model.geom.builders`
//! (`MeshDefinition`, `PartDefinition.addOrReplaceChild`, `CubeListBuilder`,
//! `PartPose`) tel que les neuf fichiers de `core/client/model/raiders/`
//! l'utilisent. La cible est le type du SDK, pas un type a moi :
//! `mod_api::{MeshDefinition, CubeListBuilder, PartPose, LayerDefinition}`
//! (`crates/horizon-mod-vocab/src/client/model_layers.rs`), c'est-a-dire
//! exactement le vocabulaire de vanilla. Les tables des fichiers voisins
//! s'ecrivent dans le petit format ci-dessous et [`build`] les verse dedans.
//!
//! **Pourquoi une table et pas neuf `createMesh` en Rust.** Les neuf
//! `createMesh` Java font 1 087 lignes pour **380 boites** et **111 parties**,
//! et pas une ligne de logique : `addOrReplaceChild` et `texOffs(...).addBox(...)`
//! recopies. Une table garde les nombres exacts, laisse un test compter les
//! boites, et laisse [`build`] refuser une table dont l'ordre est faux — ce que
//! Java ne verifie pas.
//!
//! **Ce que `build` ne peut pas deviner : la visibilite.** Java cache le
//! chapeau dans le *constructeur* du modele (`hat.visible = false`,
//! `ModelAmazon.java:21`), apres le `bakeLayer` ; ni `MeshDefinition` ni
//! `LayerDefinition` ne portent de visibilite. [`super::Model::bake`] fait donc
//! les deux gestes de Java dans l'ordre de Java : cuire, puis cacher.
//! `MANQUANT.md` §2 dit ce qui manque si un jour un modele doit cacher autre
//! chose qu'un chapeau.

use mod_api::{
    CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartId, PartPose,
};

/// Le parent d'une partie de premier niveau.
///
/// Java ne le nomme pas : `partdefinition.addOrReplaceChild(...)` prend la
/// racine (`meshdefinition.getRoot()`, `ModelAmazon.java:27`). Une chaine vide
/// ne peut entrer en collision avec aucun nom de partie du depot.
pub const ROOT: &str = "";

/// Ce qu'une regle refuse, et pourquoi — jamais un `unwrap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Une partie nomme un parent qui n'est ni une des sept parties de vanilla
    /// ni une partie declaree plus haut dans la meme table.
    ///
    /// Java leverait un `NullPointerException` plus tard, au premier `getChild`
    /// (`ModelMummy.java:24`) ; ici l'ordre faux est vu au montage.
    ParentMissing {
        /// La partie dont le parent manque.
        part: &'static str,
        /// Le parent qu'elle nomme.
        parent: &'static str,
    },
    /// Une regle d'animation nomme une partie que le modele n'a pas.
    ///
    /// Java garderait un `ModelPart` nul et leverait au premier `setupAnim` ;
    /// ici c'est dit a l'appel.
    PartMissing {
        /// La partie cherchee.
        part: &'static str,
        /// La regle qui la cherche, `fichier.java:ligne`.
        asked_by: &'static str,
    },
}

impl Refusal {
    /// La phrase a mettre dans un journal ou un rapport.
    pub fn message(&self) -> String {
        match self {
            Refusal::ParentMissing { part, parent } => {
                format!("la partie `{part}` nomme le parent `{parent}`, absent de la table")
            }
            Refusal::PartMissing { part, asked_by } => {
                format!("`{asked_by}` cherche la partie `{part}`, absente du modele")
            }
        }
    }
}

impl core::fmt::Display for Refusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.message())
    }
}

/// Une boite, c'est-a-dire un `addBox` de Java, `fichier.java:ligne` mis a part.
///
/// Les nombres sont ceux de Java, en texels : `origin` est le coin au plus petit
/// x, y et z **dans le repere de la partie** (`+y` vers le bas, comme un modele
/// Minecraft), `size` la taille de la boite, `grow` le `CubeDeformation` ajoute
/// sur les trois axes, et `mirror` le miroir qui retourne la texture
/// gauche-droite sans la deplacer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cube {
    /// `texOffs(u, v)` : le coin haut-gauche des faces sur la texture.
    pub u: i32,
    /// `texOffs(u, v)` : la ligne du coin haut-gauche.
    pub v: i32,
    /// `addBox(x, y, z, ...)` : le coin au plus petit x, y, z.
    pub origin: [f32; 3],
    /// `addBox(..., w, h, d)` : la taille, qui est aussi celle des faces.
    pub size: [f32; 3],
    /// `new CubeDeformation(g)` : la croissance sur les trois axes, 0 pour la
    /// plupart des boites.
    pub grow: f32,
    /// Le `mirror()` du constructeur ou le `true` du dernier argument.
    pub mirror: bool,
}

/// Une boite nue : `texOffs(u, v).addBox(x, y, z, w, h, d)`.
pub const fn cube(u: i32, v: i32, origin: [f32; 3], size: [f32; 3]) -> Cube {
    Cube {
        u,
        v,
        origin,
        size,
        grow: 0.0,
        mirror: false,
    }
}

/// Une boite miroir : `texOffs(u, v).addBox(x, y, z, w, h, d, true)`.
pub const fn mirrored(u: i32, v: i32, origin: [f32; 3], size: [f32; 3]) -> Cube {
    Cube {
        u,
        v,
        origin,
        size,
        grow: 0.0,
        mirror: true,
    }
}

/// Une boite grosse : `addBox(x, y, z, w, h, d, new CubeDeformation(g))`.
pub const fn grown(u: i32, v: i32, origin: [f32; 3], size: [f32; 3], grow: f32) -> Cube {
    Cube {
        u,
        v,
        origin,
        size,
        grow,
        mirror: false,
    }
}

/// Une boite grosse **et** miroir : les cinq cas de
/// `ModelPharaoh.java:36, 43, 49, 50, 80`.
pub const fn grown_mirrored(u: i32, v: i32, origin: [f32; 3], size: [f32; 3], grow: f32) -> Cube {
    Cube {
        u,
        v,
        origin,
        size,
        grow,
        mirror: true,
    }
}

/// La `PartPose` d'une partie : ou elle se pose dans son parent, et comment elle
/// y tourne.
///
/// Java a deux constructeurs et les neuf fichiers n'utilisent que ceux-la :
/// `PartPose.offset(x, y, z)` et
/// `PartPose.offsetAndRotation(x, y, z, xRot, yRot, zRot)`. Les trois echelles
/// restent a 1, comme dans les deux (`PartPose` les initialise a `1.0F`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Position sur l'axe x, en texels.
    pub x: f32,
    /// Position sur l'axe y, en texels ; **+y va vers le bas**.
    pub y: f32,
    /// Position sur l'axe z, en texels.
    pub z: f32,
    /// Rotation autour de x, en radians.
    pub x_rot: f32,
    /// Rotation autour de y, en radians.
    pub y_rot: f32,
    /// Rotation autour de z, en radians.
    pub z_rot: f32,
}

/// `PartPose.offset(x, y, z)` : une position, aucune rotation.
pub const fn off(x: f32, y: f32, z: f32) -> Pose {
    rot(x, y, z, 0.0, 0.0, 0.0)
}

/// `PartPose.offsetAndRotation(x, y, z, xRot, yRot, zRot)`.
pub const fn rot(x: f32, y: f32, z: f32, x_rot: f32, y_rot: f32, z_rot: f32) -> Pose {
    Pose {
        x,
        y,
        z,
        x_rot,
        y_rot,
        z_rot,
    }
}

impl Pose {
    /// La `PartPose` du SDK, qui est celle que le jeu cuit.
    pub fn to_part_pose(self) -> PartPose {
        PartPose::offset_and_rotation(self.x, self.y, self.z, self.x_rot, self.y_rot, self.z_rot)
    }
}

/// Une partie d'un modele : son nom, son parent, sa pose, ses boites, sa source.
///
/// Le nom est celui que Java passe en chaine a `addOrReplaceChild` — casse
/// comprise, `hairBack1` (majuscule, `ModelAmazonChief.java:34`) et `hairback1`
/// (`ModelAmazon.java:34`) coexistent dans deux fichiers differents, et
/// `ModelMummy.java:24` cherche `left_arm`/`stripLeftA` exactement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// Le nom de la partie dans le modele (`head`, `right_arm`, `stripLeftA`).
    pub name: &'static str,
    /// Le nom de son parent, ou [`ROOT`].
    pub parent: &'static str,
    /// Sa pose dans son parent (`PartPose`).
    pub pose: Pose,
    /// Ses `addBox`, dans l'ordre du fichier Java.
    pub cubes: &'static [Cube],
    /// `fichier.java:ligne` de l'`addOrReplaceChild` qui la declare.
    pub source: &'static str,
}

/// Une partie d'une table, dans l'ordre de sa declaration Java.
///
/// Les quatre raccourcis sont volontairement courts : une table de 380 boites se
/// lit comme le `addBox` qu'elle recopie, pas comme du code.
pub const fn p(
    name: &'static str,
    parent: &'static str,
    pose: Pose,
    source: &'static str,
    cubes: &'static [Cube],
) -> Part {
    Part {
        name,
        parent,
        pose,
        cubes,
        source,
    }
}

/// Les sept parties de vanilla, telles que `HumanoidModel.createMesh` les
/// declare, et que les neuf modeles remplacent une a une.
///
/// `HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F)` est l'appel de chaque
/// `createMesh` de la tranche (`ModelAmazon.java:26`, `ModelMummy.java:31`,
/// `ModelPharaoh.java:30`, ...) : la grille de depart **n'est pas** celle des
/// neuf fichiers, c'est celle de vanilla, et chaque fichier en remplace ensuite
/// six parties. La septieme — `hat` — n'est jamais nommee par aucun des neuf :
/// elle survit donc a la construction, et c'est pour cela que les neuf
/// constructeurs doivent la cacher (`hat.visible = false`).
///
/// **Les nombres, et ce qui les verifie.** Six de ces sept lignes sont
/// re-declarees boite pour boite par deux fichiers de la tranche, avec les memes
/// valeurs : `ModelShieldmaiden.java:25-70` et `ModelArcherNorsemen.java:23-71`
/// ecrivent `head` (`texOffs(0, 0)`, `-4, -8, -4`, `8, 8, 8`), `body`
/// (`16, 16`, `-4, 0, -2`, `8, 12, 4`), les deux bras (`40, 16` a `-5, 2, 0` et
/// `32, 48` a `5, 2, 0`), les deux jambes (`0, 16` et `16, 48`, a `-1.9, 12, 0`
/// et `1.9, 12, 0`) — c'est la preuve la plus proche qu'offre le depot que
/// « vanilla » vaut bien ces nombres-la. La septieme, `hat` (`32, 0`, la meme
/// boite que la tete grossie de `0.5`), n'a **aucune** source dans la tranche :
/// `MANQUANT.md` §1.
pub const HUMANOID: &[Part] = &[
    p(
        "head",
        ROOT,
        off(0.0, 0.0, 0.0),
        "HumanoidModel.createMesh (hors tranche)",
        &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0])],
    ),
    p(
        "hat",
        ROOT,
        off(0.0, 0.0, 0.0),
        "HumanoidModel.createMesh (hors tranche)",
        &[grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)],
    ),
    p(
        "body",
        ROOT,
        off(0.0, 0.0, 0.0),
        "ModelShieldmaiden.java:31",
        &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0])],
    ),
    p(
        "right_arm",
        ROOT,
        off(-5.0, 2.0, 0.0),
        "ModelShieldmaiden.java:48",
        &[cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0])],
    ),
    p(
        "left_arm",
        ROOT,
        off(5.0, 2.0, 0.0),
        "ModelShieldmaiden.java:54",
        &[cube(32, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0])],
    ),
    p(
        "right_leg",
        ROOT,
        off(-1.9, 12.0, 0.0),
        "ModelShieldmaiden.java:60",
        &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0])],
    ),
    p(
        "left_leg",
        ROOT,
        off(1.9, 12.0, 0.0),
        "ModelShieldmaiden.java:66",
        &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0])],
    ),
];

/// Les boites d'une partie, dans l'ordre, avec l'etat du constructeur remis a
/// chaque boite.
///
/// Java porte le miroir et le `texOffs` sur le *constructeur*, et `mirror()`
/// n'agit que sur les boites suivantes : `ModelChiefNorsemen.java:30` met un
/// `.mirror()` apres la premiere boite de la tete, et les trente-trois suivantes
/// sont miroir, la premiere non. Poser les deux avant chaque boite redonne
/// exactement cet etat-la.
pub fn cubes(list: &[Cube]) -> CubeListBuilder {
    let mut builder = CubeListBuilder::create();
    for box_ in list {
        builder = builder
            .tex_offs(box_.u, box_.v)
            .set_mirror(box_.mirror)
            .add_box_with(box_.origin, box_.size, CubeDeformation::new(box_.grow));
    }
    builder
}

/// La grille de vanilla seule : sept parties, une boite chacune.
pub fn humanoid() -> MeshDefinition {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for part in HUMANOID {
        mesh.add_or_replace_child(root, part.name, cubes(part.cubes), part.pose.to_part_pose());
    }
    mesh
}

/// Monte une table sur la grille de vanilla.
///
/// C'est `createMesh` : `HumanoidModel.createMesh(...)` puis un
/// `addOrReplaceChild` par partie, dans l'ordre du fichier. Une partie deja
/// presente est **remplacee** et garde ses enfants, comme
/// `MeshDefinition::add_or_replace_child` et Java le font — c'est ainsi que six
/// des sept parties de vanilla disparaissent, et que `hat` reste.
///
/// L'ordre compte : un parent doit etre declare avant son enfant. Java ne le
/// verifie pas et paierait un `NullPointerException` au premier `getChild` ;
/// ici c'est [`Refusal::ParentMissing`].
pub fn build(table: &'static [Part]) -> Result<MeshDefinition, Refusal> {
    let mut mesh = humanoid();
    let root = mesh.root();
    // Les sept parties de vanilla sont atteignables des la racine ; les tables
    // de la tranche y accrochent aussi leurs propres parties.
    let mut ids: Vec<(&'static str, PartId)> = Vec::new();
    for vanilla in HUMANOID {
        if let Some(id) = mesh.child(root, vanilla.name) {
            ids.push((vanilla.name, id));
        }
    }
    for part in table {
        let parent = if part.parent == ROOT {
            root
        } else {
            ids.iter()
                .find(|entry| entry.0 == part.parent)
                .map(|entry| entry.1)
                .ok_or(Refusal::ParentMissing {
                    part: part.name,
                    parent: part.parent,
                })?
        };
        let id = mesh.add_or_replace_child(
            parent,
            part.name,
            cubes(part.cubes),
            part.pose.to_part_pose(),
        );
        ids.push((part.name, id));
    }
    Ok(mesh)
}

/// La table montee, avec la taille de sa texture (`LayerDefinition.create`).
pub fn layer(table: &'static [Part], width: u32, height: u32) -> Result<LayerDefinition, Refusal> {
    Ok(LayerDefinition::create(build(table)?, width, height))
}

/// La partie `name` du modele, ou le refus qui la nomme.
///
/// Les regles d'animation passent par ici au lieu d'un `unwrap` : un modele
/// recolte sur une table incomplete doit dire quelle partie manque, pas paniquer
/// dans un rendu.
pub fn part<'a>(
    model: &'a ModelPart,
    name: &'static str,
    asked_by: &'static str,
) -> Result<&'a ModelPart, Refusal> {
    model.get_child(name).ok_or(Refusal::PartMissing {
        part: name,
        asked_by,
    })
}

/// La partie `name` du modele, mutable, ou le refus qui la nomme.
pub fn part_mut<'a>(
    model: &'a mut ModelPart,
    name: &'static str,
    asked_by: &'static str,
) -> Result<&'a mut ModelPart, Refusal> {
    model.get_child_mut(name).ok_or(Refusal::PartMissing {
        part: name,
        asked_by,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vanilla_grid_is_seven_parts_of_one_box() {
        assert_eq!(HUMANOID.len(), 7);
        for part in HUMANOID {
            assert_eq!(part.parent, ROOT, "{} n'est pas a la racine", part.name);
            assert_eq!(part.cubes.len(), 1, "{} n'a pas une boite", part.name);
            assert_eq!(part.pose, off(part.pose.x, part.pose.y, part.pose.z));
        }
        let names: Vec<&str> = HUMANOID.iter().map(|row| row.name).collect();
        assert_eq!(
            names,
            [
                "head",
                "hat",
                "body",
                "right_arm",
                "left_arm",
                "right_leg",
                "left_leg"
            ]
        );
    }

    #[test]
    fn the_hat_is_the_only_vanilla_part_no_table_rewrites() {
        // Les six autres sont re-ecrites par les tables de la tranche ; la
        // septieme ne l'est par aucune, et c'est pourquoi les neuf modeles la
        // cachent au lieu de la remplacer.
        let rewritten = [
            "head",
            "body",
            "right_arm",
            "left_arm",
            "right_leg",
            "left_leg",
        ];
        let tables = [
            super::super::amazon::AMAZON,
            super::super::norsemen::SHIELDMAIDEN,
        ];
        for name in rewritten {
            assert!(
                tables
                    .iter()
                    .any(|t| t.iter().any(|p| p.name == name && p.parent == ROOT)),
                "{name} devrait etre reecrite par au moins une table"
            );
        }
        assert!(
            !tables.iter().any(|t| t.iter().any(|p| p.name == "hat")),
            "aucune table de la tranche ne reecrit le chapeau"
        );
    }

    #[test]
    fn a_cube_carries_java_s_three_shapes() {
        assert_eq!(cube(1, 2, [3.0, 4.0, 5.0], [6.0, 7.0, 8.0]).grow, 0.0);
        assert!(!cube(1, 2, [3.0, 4.0, 5.0], [6.0, 7.0, 8.0]).mirror);
        assert_eq!(mirrored(1, 2, [0.0; 3], [1.0; 3]).grow, 0.0);
        assert!(mirrored(1, 2, [0.0; 3], [1.0; 3]).mirror);
        assert_eq!(grown(1, 2, [0.0; 3], [1.0; 3], 0.25).grow, 0.25);
        let both = grown_mirrored(24, 32, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.3);
        assert!(both.mirror);
        assert_eq!(both.grow, 0.3);
        assert_eq!((both.u, both.v), (24, 32));
    }

    #[test]
    fn a_pose_keeps_java_s_order_of_axes() {
        let pose = rot(1.0, 2.0, 3.0, 0.5, 0.6, 0.7);
        let sdk = pose.to_part_pose();
        assert_eq!((sdk.x, sdk.y, sdk.z), (1.0, 2.0, 3.0));
        assert_eq!((sdk.x_rot, sdk.y_rot, sdk.z_rot), (0.5, 0.6, 0.7));
        assert_eq!((sdk.x_scale, sdk.y_scale, sdk.z_scale), (1.0, 1.0, 1.0));
    }

    #[test]
    fn building_a_table_keeps_the_vanilla_hat() {
        let mesh = build(super::super::amazon::AMAZON).expect("la table amazon se monte");
        let root = mesh.root();
        assert!(
            mesh.child(root, "hat").is_some(),
            "le chapeau doit survivre"
        );
        let baked = LayerDefinition::create(mesh, 128, 128).bake_root();
        let hat = part(&baked, "hat", "test").expect("chapeau");
        assert!(hat.visible, "la visibilite n'est pas l'affaire du maillage");
        assert_eq!(hat.polygons.len(), 6);
    }

    #[test]
    fn a_table_out_of_order_names_the_parent_it_misses() {
        // `hairback1` n'est ni une partie de vanilla ni une partie declaree ici :
        // c'est le seul cas qui doit refuser (`left_arm`, lui, existe deja).
        const BROKEN: &[Part] = &[p("strip", "hairback1", off(0.0, 0.0, 0.0), "test", &[])];
        assert_eq!(
            build(BROKEN),
            Err(Refusal::ParentMissing {
                part: "strip",
                parent: "hairback1"
            })
        );
    }

    #[test]
    fn a_parent_from_vanilla_is_enough_even_when_the_table_does_not_declare_it() {
        // `body` est une partie de vanilla : y accrocher un enfant marche sans
        // la redeclarer, comme `ModelShieldmaiden.java:37` accroche `skirt`.
        const ON_VANILLA: &[Part] = &[p("skirt", "body", off(0.0, 0.0, 0.0), "test", &[])];
        let mesh = build(ON_VANILLA).expect("le parent vanilla suffit");
        let body = mesh.child(mesh.root(), "body").expect("corps");
        assert!(mesh.child(body, "skirt").is_some());
    }

    #[test]
    fn every_raider_table_mounts_and_every_box_bakes_six_faces() {
        for model in super::super::MODELS {
            let baked = model.bake().expect("la table se monte");
            for (name, part) in baked.children() {
                let table = model
                    .parts()
                    .iter()
                    .find(|p| p.name == name && !p.cubes.is_empty());
                if let Some(table) = table {
                    assert_eq!(
                        part.polygons.len(),
                        table.cubes.len() * 6,
                        "{} / {name} : une boite Java fait six faces",
                        model.layer
                    );
                }
            }
        }
    }

    #[test]
    fn a_missing_part_is_named_rather_than_unwrapped() {
        let mesh = build(super::super::amazon::AMAZON).expect("montage");
        let root = LayerDefinition::create(mesh, 128, 128).bake_root();
        // `handstuff` est enfant de `right_arm`, pas de la racine.
        assert_eq!(
            part(&root, "handstuff", "test").err(),
            Some(Refusal::PartMissing {
                part: "handstuff",
                asked_by: "test"
            })
        );
        // `ModelPart` ne porte pas son nom : il n'existe que dans les `children`
        // du parent (`crates/horizon-mod-vocab/src/client/model_layers.rs:578`),
        // et `children()` / `get_child` sont les deux seules facons de le lire.
        // Java est bati pareil. L'identite se verifie donc par l'adresse et par
        // une propriete de la partie, pas par un champ `name` qui n'existe pas.
        let head = part(&root, "head", "test").expect("la tete existe");
        assert!(core::ptr::eq(head, root.get_child("head").expect("tete")));
        assert_eq!(head.polygons.len(), 6, "une boite Java fait six faces");
        assert_eq!(head.y, -3.0, "la pose que ModelAmazon.java:32 lui donne");
    }

    #[test]
    fn a_refusal_says_what_it_refused() {
        let missing = Refusal::ParentMissing {
            part: "feather",
            parent: "hairback1",
        };
        assert!(missing.message().contains("feather"));
        assert!(missing.message().contains("hairback1"));
        assert_eq!(format!("{missing}"), missing.message());
        let absent = Refusal::PartMissing {
            part: "jaw",
            asked_by: "ModelPharaoh.java:164",
        };
        assert!(absent.message().contains("ModelPharaoh.java:164"));
    }
}
