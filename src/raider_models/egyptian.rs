//! Les trois maillages egyptiens : les deux momies et le pharaon.
//!
//! **Deux fichiers pour un maillage.** `ModelMummy.java` et
//! `ModelArcherMummy.java` sont le meme fichier a trois lignes pres — l'import
//! d'`AbstractEntityEgyptianRaider`, le javadoc et le nom de classe — donc
//! [`MUMMY`] sert les deux et [`super::MODELS`] porte deux lignes qui pointent
//! dessus. Ce qui distingue un archer momie d'une momie est la texture
//! (`archer_mummy.png` contre `mummy.png`), pas une boite.
//!
//! **La momie est un corps de vanilla avec trois bandelettes.** Ses six parties
//! sont re-ecrites avec d'autres nombres que ceux de vanilla (le bras gauche
//! prend `8` de large a `40, 16`, la jambe gauche partage `40, 16` avec lui), et
//! sa `legLeftLayer` (`ModelMummy.java:74-76`) est une partie **sans aucune
//! boite** — un noeud vide que personne ne lit, garde ici parce que Java le cree.
//! Les deux bandelettes du bras droit (`stripRightA`, `stripRightB`) et celle du
//! bras gauche (`stripLeftA`) sont ce que `setupAnim` fait contre-tourner.
//!
//! **Le pharaon est le plus long des trois : 20 parties, 38 boites**, dont 23
//! pour la tete et ses enfants — la machoire (`jaw`, `:143-149`, 4 boites), le
//! serpent (`snakeBody`, `:88` et `snakeHead`, `:93`), trois pans de chaque cote
//! du visage (`:98-127`), la queue (`headTail`, `:128`), le toit (`headTop`,
//! `:133`) et le capuchon (`headCap`, `:138`). C'est le seul modele de la
//! tranche dont `setupAnim` lise une entree de marche, et il la lit sur ses
//! jambes : voir [`super::anim::golden_strip_angle`].
//!
//! Les trois heritent d'`EgyptianModel`, vide.

use super::mesh::{cube, grown, grown_mirrored, mirrored, off, rot, p, Part, ROOT};


/// `ModelMummy.createMesh` (`ModelMummy.java:29-91`) : 14 parties,
/// 13 boites, texture 64 x 64.
pub const MUMMY: &[Part] = &[
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "ModelMummy.java:34", &[cube(40, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0])]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "ModelMummy.java:38", &[cube(24, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0])]),
    p("stripRightB", "right_arm", off(1.3, 5.0, 1.0), "ModelMummy.java:42", &[cube(36, -2, [0.0, 0.0, -1.0], [0.0, 5.0, 2.0])]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "ModelMummy.java:46", &[cube(0, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0])]),
    p("armRightLayer", "right_arm", off(0.0, 0.0, 0.0), "ModelMummy.java:50", &[grown(24, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.3)]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.1), "ModelMummy.java:54", &[cube(24, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0])]),
    p("stripLeftA", "left_arm", off(3.3, 5.0, 2.0), "ModelMummy.java:58", &[cube(40, -2, [0.0, 0.0, -1.0], [0.0, 7.0, 2.0])]),
    p("head", ROOT, off(0.0, 0.0, 0.0), "ModelMummy.java:62", &[cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0])]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.1), "ModelMummy.java:66", &[cube(40, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0])]),
    p("bodyLayer", "body", off(0.0, 0.0, 0.0), "ModelMummy.java:70", &[grown(0, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.5)]),
    p("legLeftLayer", "left_leg", off(0.0, 0.0, 0.0), "ModelMummy.java:74", &[]),
    p("armLeftLayer", "left_arm", off(0.0, 0.0, 0.0), "ModelMummy.java:78", &[grown(40, 32, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.3)]),
    p("stripRightA", "right_arm", off(-3.3, 7.0, 1.0), "ModelMummy.java:82", &[cube(32, -2, [0.0, 0.0, -1.0], [0.0, 10.0, 2.0])]),
    p("legRightLayer", "right_leg", off(0.0, 0.0, 0.0), "ModelMummy.java:86", &[grown(40, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.3)]),
];

/// `ModelPharaoh.createMesh` (`ModelPharaoh.java:28-152`) : 20 parties,
/// 38 boites, texture 128 x 64.
pub const PHARAO: &[Part] = &[
    p("left_arm", ROOT, off(5.0, 2.0, 0.0), "ModelPharaoh.java:33", &[
        cube(24, 16, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0]),
        grown_mirrored(24, 32, [-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.3),
    ]),
    p("left_leg", ROOT, off(1.9, 12.0, 0.1), "ModelPharaoh.java:39", &[
        cube(40, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]),
        mirrored(56, 20, [-2.4, -0.5, -2.5], [5.0, 6.0, 5.0]),
        grown_mirrored(40, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.2),
    ]),
    p("body", ROOT, off(0.0, 0.0, 0.0), "ModelPharaoh.java:46", &[
        cube(0, 16, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]),
        grown_mirrored(44, 0, [-5.5, -0.2, -2.5], [11.0, 5.0, 5.0], 0.15),
        grown_mirrored(0, 32, [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 0.3),
        mirrored(52, 11, [-4.5, 8.5, -2.5], [9.0, 4.0, 5.0]),
    ]),
    p("bodyJewel", "body", rot(0.0, 10.0, -2.0, 0.0, 0.0, 0.7854), "ModelPharaoh.java:54", &[grown(0, 0, [-1.5, -1.5, -1.0], [3.0, 3.0, 1.0], -0.3)]),
    p("bodyGoldenStrip", "body", off(0.0, 10.0, -2.6), "ModelPharaoh.java:59", &[cube(38, 12, [-1.5, 0.0, 0.0], [3.0, 8.0, 0.0])]),
    p("right_arm", ROOT, off(-5.0, 2.0, 0.0), "ModelPharaoh.java:64", &[
        cube(40, 16, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]),
        grown(40, 32, [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], 0.3),
    ]),
    p("right_leg", ROOT, off(-1.9, 12.0, 0.1), "ModelPharaoh.java:70", &[
        cube(24, 16, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]),
        cube(56, 20, [-2.6, -0.5, -2.5], [5.0, 6.0, 5.0]),
        grown(24, 32, [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], 0.2),
    ]),
    p("head", ROOT, off(0.0, 0.0, -1.0), "ModelPharaoh.java:77", &[
        cube(0, 0, [-4.0, -8.0, -4.0], [8.0, 6.0, 8.0]),
        grown_mirrored(80, 0, [-4.5, -8.5, -4.5], [9.0, 9.0, 9.0], 0.1),
        mirrored(38, 48, [-3.0, -2.0, 0.0], [6.0, 2.0, 4.0]),
        mirrored(14, 59, [-4.5, -2.85, 1.0], [9.0, 3.0, 0.0]),
        mirrored(0, 14, [-2.5, -2.0, -3.5], [5.0, 1.0, 0.0]),
        mirrored(10, 10, [-2.5, -2.0, -3.5], [0.0, 1.0, 4.0]),
        mirrored(10, 10, [2.5, -2.0, -3.5], [0.0, 1.0, 4.0]),
    ]),
    p("snakeBody", "head", rot(0.0, -7.5, -4.6, -0.3491, 0.0, 0.0), "ModelPharaoh.java:88", &[cube(76, 2, [-0.5, -3.0, -1.0], [1.0, 3.0, 1.0])]),
    p("snakeHead", "head", rot(0.0, -10.65, -4.5, 0.2793, 0.0, 0.0), "ModelPharaoh.java:93", &[grown(77, 3, [-1.5, -1.0, -2.0], [3.0, 3.0, 3.0], -0.99)]),
    p("headRightSideTop", "head", rot(-4.6, -11.4, 0.86, 0.0, 0.0, -0.8901), "ModelPharaoh.java:98", &[grown(0, 51, [-5.15, 0.13, 0.19], [5.0, 4.0, 2.0], 0.13)]),
    p("headRightSideMiddle", "head", rot(-7.82, -7.11, 0.86, 0.0, 0.0, 0.2688), "ModelPharaoh.java:103", &[grown(14, 51, [0.0, 0.0, 0.19], [5.0, 6.0, 2.0], 0.14)]),
    p("headRightSideBottom", "head", rot(-9.58, -1.23, 0.91, 0.0, -0.9147, 0.2688), "ModelPharaoh.java:108", &[cube(0, 57, [0.0, -1.0, -4.0], [3.0, 1.0, 4.0])]),
    p("headLeftSideTop", "head", rot(4.6, -11.4, 0.86, 0.0, 0.0, 0.8901), "ModelPharaoh.java:113", &[grown(0, 51, [0.15, 0.13, 0.19], [5.0, 4.0, 2.0], 0.13)]),
    p("headLeftSideMiddle", "head", rot(7.82, -7.11, 0.86, 0.0, 0.0, -0.2688), "ModelPharaoh.java:118", &[grown(14, 51, [-5.0, 0.0, 0.19], [5.0, 6.0, 2.0], 0.14)]),
    p("headLeftSideBottom", "head", rot(9.58, -1.23, 0.91, 0.0, 0.9147, -0.2688), "ModelPharaoh.java:123", &[cube(0, 57, [-3.0, -1.0, -4.0], [3.0, 1.0, 4.0])]),
    p("headTail", "head", off(1.5, 0.4, 2.5), "ModelPharaoh.java:128", &[grown(28, 51, [-3.0, 0.0, 0.0], [3.0, 6.0, 2.0], -0.2)]),
    p("headTop", "head", rot(0.0, -8.55, -4.45, 0.4714, 0.0, 0.0), "ModelPharaoh.java:133", &[grown(76, 18, [-4.5, 0.0, 0.0], [9.0, 4.0, 8.0], 0.09)]),
    p("headCap", "head", off(0.0, -11.4, 0.85), "ModelPharaoh.java:138", &[grown(18, 49, [-4.5, 0.15, 0.19], [9.0, 0.0, 2.0], 0.13)]),
    p("jaw", "head", off(0.0, -2.0, 0.0), "ModelPharaoh.java:143", &[
        cube(33, 54, [-2.5, 1.0, -4.0], [5.0, 1.0, 5.0]),
        mirrored(10, 11, [2.5, 0.0, -4.0], [0.0, 1.0, 4.0]),
        mirrored(0, 15, [-2.5, 0.0, -4.0], [5.0, 1.0, 0.0]),
        mirrored(10, 11, [-2.5, 0.0, -4.0], [0.0, 1.0, 4.0]),
    ]),
];
