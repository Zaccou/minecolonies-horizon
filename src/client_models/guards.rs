//! Les quatre modeles des gardes : `archer` et `knight`, deux sexes chacun.
//!
//! Java reference : `core/client/model/{Male,Female}{Archer,Knight}Model.java`.
//! `ModModelTypes.ARCHER_GUARD_ID` et `KNIGHT_GUARD_ID`
//! (`ModModelTypes.java:19-20`) les nomment ; `ModModelTypeInitializer.java:59, 62`
//! les enregistrent.
//!
//! Les deux modeles de garde portent une regle que les types sans metier n'ont
//! pas : le chapeau de l'archer n'apparait **qu'en travaillant**
//! (`isWorking(entity) && displayHat(entity)`), et le plastron de la garde
//! disparait des qu'une piece d'armure occupe l'emplacement de poitrine
//! (`!entity.hasItemInSlot(EquipmentSlot.CHEST)`).

use crate::raider_models::mesh::{Part, ROOT, cube, grown, grown_mirrored, mirrored, off, rot, p};

// MaleArcherModel.java — 15 parties, 29 boites ; 9 parties hors socle (SailorHat1, feather2_r1, feather1_r1, flap_r1, flap_r2, flap_r3, flap_r4, shortBeard, quiver).
pub const MALE_ARCHER: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "MaleArcherModel.java:30",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("SailorHat1", "head", rot(0.0, -7.45, -0.182, -3.0369, 0.0, 3.1416), "MaleArcherModel.java:33",
      &[cube(102, 0, [-4.0, 1.33, -5.318], [8.0, 0.0, 10.0]), cube(112, 32, [-4.0, -2.65, -5.318], [8.0, 4.0, 0.0]), grown(80, 0, [-4.0, -0.85, -4.218], [8.0, 2.0, 8.0], 0.2), cube(88, 10, [-3.0, -2.05, -3.218], [6.0, 1.0, 6.0])]),
    p("feather2_r1", "SailorHat1", rot(2.9, -1.1903, -2.1987, -2.891, 0.51, -3.0173), "MaleArcherModel.java:38", &[cube(110, 48, [0.0, -6.7, -1.6], [0.0, 7.0, 9.0])]),
    p("feather1_r1", "SailorHat1", rot(3.5, -2.2, -4.0, 0.0, 3.1416, 0.0), "MaleArcherModel.java:40", &[cube(106, 44, [-2.1, -0.5, -3.0], [5.0, 1.0, 6.0])]),
    p("flap_r1", "SailorHat1", rot(-0.0942, 1.35, -2.2385, 0.0, -0.9163, 0.0), "MaleArcherModel.java:42",
      &[cube(112, 40, [0.0, -4.0, -5.0], [8.0, 4.0, 0.0]), cube(101, 21, [0.0, -0.1, -5.0], [8.0, 0.0, 11.0])]),
    p("flap_r2", "SailorHat1", rot(-0.0739, 1.35, -2.2121, 0.0, -0.9163, 0.0), "MaleArcherModel.java:45", &[cube(90, 32, [7.9668, -4.0, -5.0], [0.0, 4.0, 11.0])]),
    p("flap_r3", "SailorHat1", rot(-0.483, 1.35, -1.4451, 0.0, 0.9163, 0.0), "MaleArcherModel.java:47",
      &[cube(112, 36, [-7.0, -4.0, -5.0], [8.0, 4.0, 0.0]), cube(101, 10, [-7.0, -0.101, -5.0], [8.0, 0.0, 11.0])]),
    p("flap_r4", "SailorHat1", rot(-0.455, 1.35, -1.4816, 0.0, 0.9163, 0.0), "MaleArcherModel.java:50", &[cube(90, 17, [-7.045, -4.0, -5.0], [0.0, 4.0, 11.0])]),
    p("shortBeard", "head", off(0.0, 24.0, 0.0), "MaleArcherModel.java:52",
      &[cube(24, 0, [-3.5, -24.0, -4.0], [7.0, 3.0, 1.0]), grown(24, 4, [-3.5, -23.0, -4.0], [7.0, 3.0, 1.0], 0.5)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "MaleArcherModel.java:55",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("quiver", "body", rot(-4.9, 2.0, 4.0, 0.0, 0.0, -0.6109), "MaleArcherModel.java:58",
      &[grown(84, 18, [-0.979, -4.9528, -1.25], [3.0, 14.0, 0.0], 0.05), grown(76, 17, [-1.0, -1.0, -2.0], [3.0, 14.0, 1.0], 0.1), grown(68, 17, [-1.0, -1.0, -2.0], [3.0, 14.0, 1.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "MaleArcherModel.java:62",
      &[cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(40, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "MaleArcherModel.java:65",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "MaleArcherModel.java:68",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "MaleArcherModel.java:71",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];

// FemaleArcherModel.java — 20 parties, 28 boites ; 14 parties hors socle (HairExtension, Ponytail, ponyTailTip_r1, ponytailBase_r1, WoodsmanHat, feather2_r1, middle_r1, flapBase_r1, flapRight_r1, flapRight_r2, flapLeft_r1, flapLeft_r2, breast, quiver).
pub const FEMALE_ARCHER: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "FemaleArcherModel.java:30",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("HairExtension", "head", off(0.0, 1.0, 0.0), "FemaleArcherModel.java:33", &[grown(56, 0, [-4.0, 0.0, 3.0], [8.0, 7.0, 1.0], 0.5)]),
    p("Ponytail", "head", off(0.0, 24.0, 0.0), "FemaleArcherModel.java:35", &[]),
    p("ponyTailTip_r1", "Ponytail", rot(-0.5, -25.0, 4.8, 0.2231, 0.0, 0.0), "FemaleArcherModel.java:37",
      &[grown_mirrored(88, 55, [0.0, 0.0, 0.0], [1.0, 5.0, 1.0], 0.1)]),
    p("ponytailBase_r1", "Ponytail", rot(-1.0, -28.0, 2.0, 0.5577, 0.0, 0.0), "FemaleArcherModel.java:39", &[mirrored(86, 48, [0.0, 0.0, 0.0], [2.0, 5.0, 2.0])]),
    p("WoodsmanHat", "head", rot(-0.6178, -7.3564, 0.0128, -0.0436, 0.0, 0.0), "FemaleArcherModel.java:41",
      &[grown(94, 1, [-3.3822, -0.7436, -3.9128], [8.0, 2.0, 9.0], 0.21)]),
    p("feather2_r1", "WoodsmanHat", rot(-1.9822, 0.0064, 1.4053, -0.1123, -0.2882, -0.2376), "FemaleArcherModel.java:43",
      &[cube(110, 48, [-1.1, -6.6, -2.5], [0.0, 7.0, 9.0])]),
    p("middle_r1", "WoodsmanHat", rot(0.6178, 0.6564, 0.2872, 0.1571, 0.0, 0.0), "FemaleArcherModel.java:45",
      &[grown(98, 12, [-3.5, -3.6, -3.62], [7.0, 3.0, 8.0], 0.175)]),
    p("flapBase_r1", "WoodsmanHat", rot(0.6178, 1.1564, -4.2128, 0.2204, -0.7732, -0.1552), "FemaleArcherModel.java:47",
      &[grown(108, 23, [-2.0, -3.45, -2.0], [5.0, 3.0, 5.0], 0.1)]),
    p("flapRight_r1", "WoodsmanHat", rot(-1.0299, 1.3564, -6.0018, 0.0, -0.6981, 0.0), "FemaleArcherModel.java:49",
      &[cube(102, 32, [-0.5, -2.0, -3.0], [1.0, 2.0, 6.0])]),
    p("flapRight_r2", "WoodsmanHat", rot(-3.3521, 0.7664, -4.0357, 0.0, -0.6981, 0.0), "FemaleArcherModel.java:51",
      &[grown(116, 32, [0.001, -1.5, -6.0], [0.0, 2.0, 6.0], 0.2)]),
    p("flapLeft_r1", "WoodsmanHat", rot(2.2655, 1.3564, -6.0018, 0.0, 0.6981, 0.0), "FemaleArcherModel.java:53",
      &[cube(102, 40, [-0.5, -2.01, -3.0], [1.0, 2.0, 6.0])]),
    p("flapLeft_r2", "WoodsmanHat", rot(4.5869, 0.7664, -4.0351, 0.0, 0.6981, 0.0), "FemaleArcherModel.java:55",
      &[grown(116, 40, [0.0, -1.5, -6.0], [0.0, 2.0, 6.0], 0.2)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "FemaleArcherModel.java:57",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("breast", "body", rot(-1.0, 3.0, 4.0, -0.5236, 0.0, 0.0), "FemaleArcherModel.java:60",
      &[cube(64, 49, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0]), grown(64, 55, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0], 0.25)]),
    p("quiver", "body", rot(-4.9, 2.0, 4.0, 0.0, 0.0, -0.6109), "FemaleArcherModel.java:63",
      &[grown(71, 20, [-0.979, -4.9528, -1.25], [3.0, 14.0, 0.0], 0.05), grown(63, 19, [-1.0, -1.0, -2.0], [3.0, 14.0, 1.0], 0.1), grown(55, 19, [-1.0, -1.0, -2.0], [3.0, 14.0, 1.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "FemaleArcherModel.java:67",
      &[cube(40, 16, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(40, 32, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "FemaleArcherModel.java:70",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "FemaleArcherModel.java:73",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "FemaleArcherModel.java:76",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];

// MaleKnightModel.java — 9 parties, 22 boites ; 3 parties hors socle (FancyHat, feather2_r1, shortBeard).
pub const MALE_KNIGHT: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "MaleKnightModel.java:28",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("FancyHat", "head", rot(0.1, -6.2375, 0.0, 0.0, -0.0175, -0.0436), "MaleKnightModel.java:31",
      &[grown(96, 0, [-4.0, -1.9525, -4.0], [8.0, 2.0, 8.0], 0.6), cube(76, 10, [-8.0, -0.3625, -5.0], [13.0, 1.0, 10.0]), cube(102, 21, [-5.0, -0.3625, -8.0], [10.0, 1.0, 3.0]), cube(116, 29, [-8.0, -0.3625, -8.0], [3.0, 1.0, 3.0]), cube(94, 29, [5.0, -2.3625, -8.0], [1.0, 3.0, 16.0]), cube(116, 33, [-8.0, -0.3625, 5.0], [3.0, 1.0, 3.0]), cube(102, 25, [-5.0, -0.3625, 5.0], [10.0, 1.0, 3.0])]),
    p("feather2_r1", "FancyHat", rot(-4.4, -1.1125, 1.318, -0.1858, -0.528, -0.0543), "MaleKnightModel.java:39", &[cube(92, 29, [-0.6, -6.3, -1.2], [0.0, 7.0, 9.0])]),
    p("shortBeard", "head", off(0.0, 24.0, 0.0), "MaleKnightModel.java:41",
      &[cube(24, 0, [-3.5, -24.0, -4.0], [7.0, 3.0, 1.0]), grown(24, 4, [-3.5, -23.0, -4.0], [7.0, 3.0, 1.0], 0.5)]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "MaleKnightModel.java:44",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "MaleKnightModel.java:47",
      &[cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(40, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "MaleKnightModel.java:50",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "MaleKnightModel.java:53",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "MaleKnightModel.java:56",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];

// FemaleKnightModel.java — 13 parties, 27 boites ; 7 parties hors socle (HairExtension, Ponytail, ponyTailTip_r1, ponytailBase_r1, FancyHat, feather2_r1, breast).
pub const FEMALE_KNIGHT: &[Part] = &[
    p("head", ROOT, off(0.0, 0.0, 0.0), "FemaleKnightModel.java:29",
      &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]), grown(32, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], 0.5)]),
    p("HairExtension", "head", off(0.0, 1.0, 0.0), "FemaleKnightModel.java:32", &[grown(56, 0, [-4.0, 0.0, 3.0], [8.0, 7.0, 1.0], 0.5)]),
    p("Ponytail", "head", off(0.0, 24.0, 0.0), "FemaleKnightModel.java:34", &[]),
    p("ponyTailTip_r1", "Ponytail", rot(-0.5, -25.0, 4.8, 0.2231, 0.0, 0.0), "FemaleKnightModel.java:36",
      &[grown_mirrored(88, 55, [0.0, 0.0, 0.0], [1.0, 5.0, 1.0], 0.1)]),
    p("ponytailBase_r1", "Ponytail", rot(-1.0, -28.0, 2.0, 0.5577, 0.0, 0.0), "FemaleKnightModel.java:38", &[mirrored(86, 48, [0.0, 0.0, 0.0], [2.0, 5.0, 2.0])]),
    p("FancyHat", "head", rot(0.1, -6.2375, 0.0, 0.0, -0.0175, -0.0436), "FemaleKnightModel.java:40",
      &[grown(96, 0, [-4.1, -1.9525, -4.0], [8.0, 2.0, 8.0], 0.6), cube(84, 10, [-7.1, -0.3625, -5.0], [12.0, 1.0, 10.0]), cube(104, 21, [-5.1, -0.3625, -7.0], [10.0, 1.0, 2.0]), cube(124, 27, [-6.1, -0.3625, -6.0], [1.0, 1.0, 1.0]), cube(106, 27, [4.9, -2.3625, -5.0], [1.0, 3.0, 10.0]), cube(124, 31, [4.9, -1.3625, 5.0], [1.0, 2.0, 1.0]), cube(124, 34, [4.9, -1.3625, -6.0], [1.0, 2.0, 1.0]), cube(124, 29, [-6.1, -0.3625, 5.0], [1.0, 1.0, 1.0]), cube(104, 24, [-5.1, -0.3625, 5.0], [10.0, 1.0, 2.0])]),
    p("feather2_r1", "FancyHat", rot(-4.4, -1.1125, 1.318, -0.1858, -0.528, -0.0543), "FemaleKnightModel.java:50",
      &[cube(88, 21, [-0.7, -5.9, -0.8], [0.0, 7.0, 9.0])]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "FemaleKnightModel.java:52",
      &[cube(16, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]), grown(16, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.25)]),
    p("breast", "body", rot(-1.0, 3.0, 4.0, -0.5236, 0.0, 0.0), "FemaleKnightModel.java:55",
      &[cube(64, 49, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0]), grown(64, 55, [-3.0, 1.8938, -5.716], [8.0, 3.0, 3.0], 0.25)]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "FemaleKnightModel.java:58",
      &[cube(40, 16, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(40, 32, [-2.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "FemaleKnightModel.java:61",
      &[cube(32, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0]), grown(48, 48, [-1.0, -2.0, -2.0], [3.0, 12.0, 4.0], 0.25)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.0), "FemaleKnightModel.java:64",
      &[cube(0, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.0), "FemaleKnightModel.java:67",
      &[cube(16, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]), grown(0, 48, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.25)]),
];
