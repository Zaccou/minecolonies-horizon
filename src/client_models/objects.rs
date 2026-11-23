//! Les trois modeles qui ne sont pas des villageois : le mercenaire, l'epouvantail
//! et la lance.
//!
//! Java reference : `core/client/model/MercenaryModel.java` (7 parties, 14
//! boites), `ScarecrowModel.java` (11 parties, 11 boites), `SpearModel.java`
//! (3 parties, 4 boites).
//!
//! **Trois grilles de depart differentes, mesurees :** le mercenaire et
//! l'epouvantail partent de `HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F)`
//! (`MercenaryModel.java:24`, `ScarecrowModel.java:53`) ; la lance part de
//! `new MeshDefinition()` (`SpearModel.java:33`), une grille **vide**, et c'est
//! pourquoi [`crate::client_models::Grid::Empty`] existe.
//!
//! **La lance est du code mort dans Java, et le portage le dit.** `SpearModel` a
//! bien une `createLayer()` (`SpearModel.java:31-50`) mais **aucun appelant** :
//! `RendererSpear` cuit la couche vanilla `ModelLayers.TRIDENT`
//! (`RendererSpear.java:37`) et passe l'arbre entier au constructeur, qui le
//! stocke sans `getChild` (`SpearModel.java:25-29`). La lance est donc dessinee
//! avec le trident de vanilla et la texture du mod. La geometrie est portee
//! quand meme — elle est dans le dossier, elle est exacte — mais aucune couche du
//! jeu ne la cuit aujourd'hui : voir `MANQUANT.md` §3.

use crate::raider_models::mesh::{Part, ROOT, cube, grown, off, rot, p};

// MercenaryModel.java — 7 parties, 14 boites ; 1 partie hors socle (shortBeard).
pub const MERCENARY: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "MercenaryModel.java:25",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("shortBeard", "head", off(0.0, 24.0, 0.0), "MercenaryModel.java:28",
      &[cube(24, 0, [-3.5, -24.0, -4.0], [7.0, 3.0, 1.0]), grown(24, 4, [-3.5, -23.0, -4.0], [7.0, 3.0, 1.0], 0.5)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "MercenaryModel.java:31",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "MercenaryModel.java:34",
      &[cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(40, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "MercenaryModel.java:37",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "MercenaryModel.java:40",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "MercenaryModel.java:43",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];

// ScarecrowModel.java — 11 parties, 11 boites ; 6 parties hors socle (post, leftArmPeg, rightArmPeg, torso, rightLegPeg, leftLegPeg).
pub const SCARECROW: &[Part] = &[
    p("head", ROOT, rot(7.0, 24.0, -1.0, 0.0, 0.1858931, -0.1092638), "ScarecrowModel.java:55", &[cube(0, 0, [-8.2, -35.6, -4.2], [8.0, 8.0, 8.0])]),
    p("post", ROOT, off(0.0, 24.0, 0.0), "ScarecrowModel.java:59", &[cube(0, 32, [-1.0, -16.0, -1.0], [2.0, 16.0, 2.0])]),
    p("leftArmPeg", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, -1.351339), "ScarecrowModel.java:63", &[cube(9, 33, [23.5, 1.0, -1.0], [2.0, 2.0, 2.0])]),
    p("rightArmPeg", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, 1.351339), "ScarecrowModel.java:67", &[cube(9, 33, [-28.0, 15.8, -1.0], [2.0, 2.0, 2.0])]),
    p("torso", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, -0.0349066), "ScarecrowModel.java:71", &[cube(16, 16, [-10.3, -27.6, -2.0], [8.0, 12.0, 4.0])]),
    p("rightLegPeg", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, 0.0872665), "ScarecrowModel.java:75", &[cube(9, 33, [-11.0, -4.0, -1.0], [2.0, 2.0, 2.0])]),
    p("leftLegPeg", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, -0.0872665), "ScarecrowModel.java:79", &[cube(9, 33, [-4.5, -5.0, -1.0], [2.0, 2.0, 2.0])]),
    p("left_arm", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, -1.351339), "ScarecrowModel.java:83", &[cube(40, 16, [22.5, -10.0, -1.99], [4.0, 12.0, 4.0])]),
    p("right_arm", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, 1.351339), "ScarecrowModel.java:87", &[cube(40, 16, [-29.0, 4.8, -1.99], [4.0, 12.0, 4.0])]),
    p("right_leg", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, 0.0872665), "ScarecrowModel.java:91", &[cube(0, 16, [-12.0, -15.0, -1.99], [4.0, 12.0, 4.0])]),
    p("left_leg", ROOT, rot(7.0, 24.0, 0.0, 0.0, 0.0, -0.0872665), "ScarecrowModel.java:95", &[cube(0, 16, [-5.5, -16.0, -1.98], [4.0, 12.0, 4.0])]),
];

// SpearModel.java — 3 parties, 4 boites ; 3 parties hors socle (handle, arrow_flair, arrow_head).
pub const SPEAR: &[Part] = &[
    p("handle", ROOT, off(0.0, 2.875, 0.0), "SpearModel.java:36",
      &[cube(0, 0, [-0.5, -4.875, -0.5], [1.0, 26.0, 1.0]), cube(4, 0, [-1.0, 5.125, -1.0], [2.0, 5.0, 2.0])]),
    p("arrow_flair", "handle", rot(0.0, -6.375, 0.0, 0.0, 0.7854, 0.0), "SpearModel.java:42", &[cube(4, 7, [-1.0, -1.5, -1.0], [2.0, 3.0, 2.0])]),
    p("arrow_head", "handle", rot(0.0, -9.375, 0.0, 0.0, -0.7854, 0.0), "SpearModel.java:46", &[cube(4, 7, [-0.5, -1.5, -0.5], [1.0, 3.0, 1.0])]),
];
