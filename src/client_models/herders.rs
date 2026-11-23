//! Quatre des dix modeles de gardiens d'animaux : la vache et le mouton, deux
//! sexes chacun. Les trois autres familles (cochon, poule, lapin) sont inventoriees
//! dans [`crate::client_models::rest`] — elles ne sont pas portees en geometrie.
//!
//! Java reference : `core/client/model/{Male,Female}CowHerderModel.java` et
//! `{Male,Female}ShepherdModel.java`. Les identifiants ne disent pas la meme chose
//! que les classes : `COW_FARMER_ID` est `cowfarmer` mais la classe s'appelle
//! `CowHerderModel`, `PIG_FARMER_ID` est `pigfarmer` et la classe
//! `SwineHerderModel`, `SHEEP_FARMER_ID` est `sheepfarmer` et la classe
//! `ShepherdModel` (`ModModelTypes.java:22-25`). La couche garde le nom de
//! l'identifiant (`male_cowfarmer`, `male_sheepfarmer`,
//! `ClientRegistryHandler.java:103, 63`) et **pas** celui de la classe : c'est la
//! couche que le jeu cuit, et un test joint les deux tables.
//!
//! C'est la famille que le brief appelle « animaux » : il n'y a **aucun modele
//! d'animal** dans `core/client/model/`, seulement les villageois qui les gardent,
//! et leurs objets de travail (seau, chapeau de paille, baton de berger).

use crate::raider_models::mesh::{Part, ROOT, cube, grown, grown_mirrored, mirrored, off, rot, p};

// MaleCowHerderModel.java — 13 parties, 27 boites ; 7 parties hors socle (straw, straw_r1, RoundHat, shortBeard, bucketwithHandle, handle_r1, bucket).
pub const MALE_COW_HERDER: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "MaleCowHerderModel.java:31",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("straw", "head", off(0.0, -6.4375, -0.1), "MaleCowHerderModel.java:34", &[]),
    p("straw_r1", "straw", rot(1.0, 4.4375, -3.4, -0.3927, -0.4363, 0.0), "MaleCowHerderModel.java:36", &[grown(92, 30, [-2.4, -1.9375, -6.1], [4.0, 7.0, 8.0], -2.0)]),
    p("RoundHat", "head", rot(0.0, -6.0375, -0.1, -0.0873, 0.0, 0.0), "MaleCowHerderModel.java:38",
      &[grown(96, 0, [-4.0, -2.9525, -4.0], [8.0, 3.0, 8.0], 0.6), cube(76, 11, [-8.0, -0.3625, -5.0], [16.0, 1.0, 10.0]), cube(98, 22, [-5.0, -0.3625, -8.0], [10.0, 1.0, 3.0]), cube(93, 22, [-7.0, -0.3625, -7.0], [2.0, 1.0, 2.0]), cube(85, 22, [5.0, -0.3625, -7.0], [2.0, 1.0, 2.0]), cube(93, 26, [-7.0, -0.3625, 5.0], [2.0, 1.0, 2.0]), cube(85, 26, [5.0, -0.3625, 5.0], [2.0, 1.0, 2.0]), cube(98, 26, [-5.0, -0.3625, 5.0], [10.0, 1.0, 3.0])]),
    p("shortBeard", "head", off(0.0, 24.0, 0.0), "MaleCowHerderModel.java:47",
      &[cube(24, 0, [-3.5, -24.0, -4.0], [7.0, 3.0, 1.0]), grown(24, 4, [-3.5, -23.0, -4.0], [7.0, 3.0, 1.0], 0.5)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "MaleCowHerderModel.java:50",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "MaleCowHerderModel.java:53",
      &[cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(40, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "MaleCowHerderModel.java:56",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "MaleCowHerderModel.java:59",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("bucketwithHandle", "right_leg", rot(-0.1, 0.0, 0.0, 0.0, 1.5708, 0.1309), "MaleCowHerderModel.java:62", &[]),
    p("handle_r1", "bucketwithHandle", rot(0.0, 3.5, -3.2, -0.4363, 0.0, 0.0), "MaleCowHerderModel.java:64",
      &[grown(118, 59, [-2.0, -4.0, -0.9], [4.0, 4.0, 1.0], 0.2)]),
    p("bucket", "bucketwithHandle", rot(0.0, 3.3, -3.5, 0.1745, 0.0, 0.0), "MaleCowHerderModel.java:66",
      &[grown(112, 42, [-2.0, -0.5248, -1.7164], [4.0, 1.0, 4.0], 0.15), cube(112, 47, [-2.0, -0.5248, -1.7164], [4.0, 4.0, 4.0]), grown(116, 55, [-1.5, 2.8752, -1.2164], [3.0, 1.0, 3.0], 0.2)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "MaleCowHerderModel.java:70",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];

// FemaleCowHerderModel.java — 17 parties, 29 boites ; 11 parties hors socle (HairExtension, Ponytail, ponyTailTip_r1, ponytailBase_r1, LassCap, detailBottom_r1, detail_r1, breast, bucketwithHandle, handle_r1, bucket).
pub const FEMALE_COW_HERDER: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "FemaleCowHerderModel.java:30",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("HairExtension", "head", off(0.0, 1.0, 0.0), "FemaleCowHerderModel.java:33", &[grown(56, 0, [-4.0, 0.0, 3.0], [8.0, 7.0, 1.0], 0.5)]),
    p("Ponytail", "head", off(0.0, 24.0, 0.0), "FemaleCowHerderModel.java:35", &[]),
    p("ponyTailTip_r1", "Ponytail", rot(-0.5, -25.0, 4.8, 0.2231, 0.0, 0.0), "FemaleCowHerderModel.java:37",
      &[grown_mirrored(88, 55, [0.0, 0.0, 0.0], [1.0, 5.0, 1.0], 0.1)]),
    p("ponytailBase_r1", "Ponytail", rot(-1.0, -28.0, 2.0, 0.5577, 0.0, 0.0), "FemaleCowHerderModel.java:39", &[mirrored(86, 48, [0.0, 0.0, 0.0], [2.0, 5.0, 2.0])]),
    p("LassCap", "head", off(0.0, -3.9974, 0.4484), "FemaleCowHerderModel.java:41",
      &[cube(108, 0, [-5.0, -4.6026, -4.9584], [1.0, 8.0, 9.0]), grown(92, 32, [-4.5, -4.6026, -4.9484], [9.0, 1.0, 9.0], 0.01), grown(97, 1, [-4.5, -3.6026, 3.0716], [9.0, 7.0, 1.0], -0.01), cube(68, 0, [4.0, -4.6026, -4.9584], [1.0, 8.0, 9.0]), cube(119, 0, [-5.0, 3.3974, -3.9484], [0.0, 2.0, 1.0]), mirrored(119, 3, [5.0, 3.3974, -3.9484], [0.0, 2.0, 1.0])]),
    p("detailBottom_r1", "LassCap", rot(-0.2, -5.3651, 3.3152, -0.9163, 0.0, 0.0), "FemaleCowHerderModel.java:48",
      &[grown(88, 21, [-4.8, 3.65, -2.6], [10.0, 1.0, 10.0], 0.1)]),
    p("detail_r1", "LassCap", rot(0.0, -5.6026, 2.5516, -0.9163, 0.0, 0.0), "FemaleCowHerderModel.java:50",
      &[grown(80, 9, [-5.0, -0.6, -1.1], [10.0, 4.0, 8.0], 0.01)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "FemaleCowHerderModel.java:52",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("breast", "body", rot(-1.0, 3.0, 4.0, -0.5236, 0.0, 0.0), "FemaleCowHerderModel.java:55",
      &[cube(64, 49, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0]), grown(64, 55, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0], 0.25)]),
    p("bucketwithHandle", "body", rot(-2.4, 12.7869, -4.2168, -0.234, 0.1413, 0.0895), "FemaleCowHerderModel.java:58", &[]),
    p("handle_r1", "bucketwithHandle", rot(0.0, -0.5869, -0.1832, -0.4363, 0.0, 0.0), "FemaleCowHerderModel.java:60",
      &[grown(118, 59, [-2.0, -4.0, -0.9], [4.0, 4.0, 1.0], 0.2)]),
    p("bucket", "bucketwithHandle", rot(0.0, -0.7869, -0.4832, 0.1745, 0.0, 0.0), "FemaleCowHerderModel.java:62",
      &[grown(112, 42, [-2.0, -0.5, -2.0], [4.0, 1.0, 4.0], 0.15), cube(112, 47, [-2.0, -0.5, -2.0], [4.0, 4.0, 4.0]), grown(116, 55, [-1.5, 2.9, -1.5], [3.0, 1.0, 3.0], 0.2)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "FemaleCowHerderModel.java:66",
      &[cube(40, 16, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(40, 32, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "FemaleCowHerderModel.java:69",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "FemaleCowHerderModel.java:72",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "FemaleCowHerderModel.java:75",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];

// MaleShepherdModel.java — 21 parties, 27 boites ; 15 parties hors socle (straw, straw_r1, Cap, center, tip, sideFront, sideLeft, sideRight, sideBack, visor, shortBeard, FoldedRightArm, staff_r1, shoulderArm, foreArm).
pub const MALE_SHEPHERD: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "MaleShepherdModel.java:29",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("straw", "head", off(0.0, -6.4375, -0.1), "MaleShepherdModel.java:32", &[]),
    p("straw_r1", "straw", rot(1.0, 4.4375, -3.4, -0.3927, -0.4363, 0.0), "MaleShepherdModel.java:34", &[grown(102, 30, [-2.4, -1.9375, -6.1], [4.0, 7.0, 8.0], -2.0)]),
    p("Cap", "head", rot(0.0, -7.6, 0.1, -0.0873, 0.0, 0.0), "MaleShepherdModel.java:36", &[]),
    p("center", "Cap", off(0.0, -1.0, 0.0), "MaleShepherdModel.java:38", &[grown(64, 0, [-4.0, 0.5, -4.0], [8.0, 1.0, 8.0], 0.51)]),
    p("tip", "Cap", rot(0.0, -4.2, 0.0, 0.0, -0.7418, 0.0), "MaleShepherdModel.java:40", &[grown(88, 0, [-0.5, 3.0, -0.5], [1.0, 1.0, 1.0], 0.4)]),
    p("sideFront", "Cap", rot(0.0, -0.6, -0.5, 0.1745, 0.0, 0.0), "MaleShepherdModel.java:42", &[grown(92, 0, [-4.0, -0.3454, -4.0685], [8.0, 1.0, 1.0], 0.5)]),
    p("sideLeft", "Cap", rot(0.0, -0.6, -0.5, 0.1745, -1.5708, 0.0), "MaleShepherdModel.java:44", &[grown(110, 0, [-3.5, -0.3975, -4.364], [8.0, 1.0, 1.0], 0.5)]),
    p("sideRight", "Cap", rot(0.0, -0.6, 0.5, 0.1745, 1.5708, 0.0), "MaleShepherdModel.java:46", &[grown(92, 2, [-3.5, -0.3801, -4.2655], [8.0, 1.0, 1.0], 0.5)]),
    p("sideBack", "Cap", rot(0.0, -0.6, 0.5, 0.1745, 3.1416, 0.0), "MaleShepherdModel.java:48", &[grown(110, 2, [-4.0, -0.2933, -3.7731], [8.0, 1.0, 1.0], 0.5)]),
    p("visor", "Cap", rot(0.0, 0.9, -5.5, 0.0873, 0.0, 0.0), "MaleShepherdModel.java:50", &[cube(88, 4, [-4.0, -0.5, -1.5], [8.0, 1.0, 3.0])]),
    p("shortBeard", "head", off(0.0, 24.0, 0.0), "MaleShepherdModel.java:52",
      &[cube(24, 0, [-3.5, -24.0, -4.0], [7.0, 3.0, 1.0]), grown(24, 4, [-3.5, -23.0, -4.0], [7.0, 3.0, 1.0], 0.5)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "MaleShepherdModel.java:55",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "MaleShepherdModel.java:58",
      &[cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(40, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "MaleShepherdModel.java:61",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "MaleShepherdModel.java:64",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "MaleShepherdModel.java:67",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("FoldedRightArm", "body", off(-5.0, 2.0, 0.0), "MaleShepherdModel.java:70", &[]),
    p("staff_r1", "FoldedRightArm", rot(-0.5, 3.0, -3.5, 0.0436, 0.0, 0.0), "MaleShepherdModel.java:72", &[cube(88, 19, [-0.5, -13.0, -0.5], [1.0, 32.0, 1.0])]),
    p("shoulderArm", "FoldedRightArm", off(0.0, 0.0, 0.0), "MaleShepherdModel.java:74",
      &[cube(56, 16, [-3.01, -2.01, -2.0], [4.0, 6.0, 4.0]), grown(56, 26, [-3.011, -2.0, -2.01], [4.0, 6.0, 4.0], 0.25)]),
    p("foreArm", "FoldedRightArm", rot(-1.0, 4.5, 0.5, -1.5708, 0.0, 0.0), "MaleShepherdModel.java:77",
      &[grown(72, 16, [-2.01, -1.5, -2.5], [4.0, 7.0, 4.0], 0.01), grown(72, 27, [-2.01, -1.45, -2.5], [4.0, 7.0, 4.0], 0.251)]),
];

// FemaleShepherdModel.java — 19 parties, 30 boites ; 13 parties hors socle (HairExtension, Ponytail, ponyTailTip_r1, ponytailBase_r1, LassCap, detailBottom_r1, detail_r1, breast, FoldedRightArm, staff, staff_r1, shoulderArm, foreArm).
pub const FEMALE_SHEPHERD: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "FemaleShepherdModel.java:29",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("HairExtension", "head", off(0.0, 1.0, 0.0), "FemaleShepherdModel.java:32", &[grown(56, 0, [-4.0, 0.0, 3.0], [8.0, 7.0, 1.0], 0.5)]),
    p("Ponytail", "head", off(0.0, 24.0, 0.0), "FemaleShepherdModel.java:34", &[]),
    p("ponyTailTip_r1", "Ponytail", rot(-0.5, -25.0, 4.8, 0.2231, 0.0, 0.0), "FemaleShepherdModel.java:36",
      &[grown_mirrored(88, 55, [0.0, 0.0, 0.0], [1.0, 5.0, 1.0], 0.1)]),
    p("ponytailBase_r1", "Ponytail", rot(-1.0, -28.0, 2.0, 0.5577, 0.0, 0.0), "FemaleShepherdModel.java:38", &[mirrored(86, 48, [0.0, 0.0, 0.0], [2.0, 5.0, 2.0])]),
    p("LassCap", "head", off(0.0, -3.9974, 0.4484), "FemaleShepherdModel.java:40",
      &[cube(108, 0, [-5.0, -4.6026, -4.9584], [1.0, 8.0, 9.0]), grown(92, 32, [-4.5, -4.6026, -4.9484], [9.0, 1.0, 9.0], 0.01), grown(97, 1, [-4.5, -3.6026, 3.0716], [9.0, 7.0, 1.0], -0.01), cube(59, 31, [4.0, -4.6026, -4.9584], [1.0, 8.0, 9.0]), cube(119, 0, [-5.0, 3.3974, -3.9484], [0.0, 2.0, 1.0]), mirrored(119, 3, [5.0, 3.3974, -3.9484], [0.0, 2.0, 1.0])]),
    p("detailBottom_r1", "LassCap", rot(-0.2, -5.3651, 3.3152, -0.9163, 0.0, 0.0), "FemaleShepherdModel.java:47",
      &[grown(88, 21, [-4.8, 3.65, -2.6], [10.0, 1.0, 10.0], 0.1)]),
    p("detail_r1", "LassCap", rot(0.0, -5.6026, 2.5516, -0.9163, 0.0, 0.0), "FemaleShepherdModel.java:49",
      &[grown(92, 52, [-5.0, -0.6, -1.1], [10.0, 4.0, 8.0], 0.01)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "FemaleShepherdModel.java:51",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("breast", "body", rot(-1.0, 3.0, 4.0, -0.5236, 0.0, 0.0), "FemaleShepherdModel.java:54",
      &[cube(64, 49, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0]), grown(64, 55, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "FemaleShepherdModel.java:57",
      &[cube(40, 16, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(40, 32, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "FemaleShepherdModel.java:60",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "FemaleShepherdModel.java:63",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "FemaleShepherdModel.java:66",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("FoldedRightArm", "body", off(-5.0, 2.0, 0.0), "FemaleShepherdModel.java:69", &[]),
    p("staff", "FoldedRightArm", off(-0.5, 3.0, -3.5), "FemaleShepherdModel.java:71", &[]),
    p("staff_r1", "staff", rot(0.0, 0.0, 0.0, 0.0436, 0.0, 0.0), "FemaleShepherdModel.java:73", &[cube(84, 0, [-0.5, -13.0, -0.5], [1.0, 32.0, 1.0])]),
    p("shoulderArm", "FoldedRightArm", off(0.0, 0.0, 0.0), "FemaleShepherdModel.java:75",
      &[cube(54, 16, [-2.01, -2.01, -2.0], [3.0, 6.0, 4.0]), grown(54, 26, [-2.011, -2.0, -2.01], [3.0, 6.0, 4.0], 0.25)]),
    p("foreArm", "FoldedRightArm", rot(-1.0, 4.5, 0.5, -1.5708, 0.0, 0.0), "FemaleShepherdModel.java:78",
      &[grown(68, 16, [-1.01, -1.5, -2.5], [3.0, 7.0, 4.0], 0.01), grown(70, 27, [-1.01, -1.45, -2.5], [3.0, 7.0, 4.0], 0.251)]),
];
