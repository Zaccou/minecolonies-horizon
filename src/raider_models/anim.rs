//! Ce que les neuf modeles de raider font bouger, et sous quelle entree.
//!
//! Java reference : les quatre `setupAnim` de la tranche —
//! `api/client/render/modeltype/AmazonModel.java:19-27` (les trois amazones),
//! `core/client/model/raiders/ModelMummy.java:109-125` (la momie **et** l'archer
//! momie, dont le fichier est identique), et
//! `core/client/model/raiders/ModelPharaoh.java:160-166`. Les trois norses
//! (`ModelShieldmaiden`, `ModelArcherNorsemen`, `ModelChiefNorsemen`) n'en
//! ecrivent aucun : leur base `NorsemenModel.java:10` est une sous-classe vide
//! de `HumanoidModel`.
//!
//! # Quatre classes d'animation pour neuf modeles
//!
//! | [`Anim`] | Modeles | Ce qui bouge |
//! | --- | --- | --- |
//! | [`Anim::Amazon`] | 3 | cinq decalages fixes en y, **a chaque image** |
//! | [`Anim::None`] | 3 norses | rien |
//! | [`Anim::Mummy`] | 2 momies | trois bandelettes, balancement de `ageInTicks` |
//! | [`Anim::Pharaoh`] | 1 pharaon | la bande doree (jambes) et la machoire (`ageInTicks`) |
//!
//! # Ce que le brief appelle « etats » : marche, attaque, mort
//!
//! Les cinq arguments de `setupAnim` sont `limbSwing`, `limbSwingAmount`,
//! `ageInTicks`, `netHeadYaw`, `headPitch` ; l'attaque et la mort ne sont pas des
//! arguments, un modele les lit sur l'entite (`entity.attackAnim`,
//! `entity.deathTime`) s'il en veut. **Aucun des neuf n'en lit aucun des deux**,
//! et `netHeadYaw`/`headPitch` ne sont utilises par personne non plus : la tete
//! tourne par `HumanoidModel.setupAnim`, que les quatre classes appellent en
//! `super`. Mesure :
//!
//! - **marche** : lue par le seul pharaon, et **indirectement** — sa bande doree
//!   prend `-max(rightLeg.xRot, leftLeg.xRot)`, et ces deux angles-la sont ce que
//!   vanilla pose depuis `limbSwing`. Un pharaon immobile a donc une bande
//!   droite, un pharaon qui marche une bande qui suit sa jambe ;
//! - **attaque** : rien. Le coup se voit par la pose de bras, qui n'est pas
//!   l'affaire du modele (`RenderUtils.getArmPose`, `src/render/states.rs`) ;
//! - **mort** : rien non plus. Le corps qui bascule est
//!   `LivingEntityRenderer.setupRotations`, vanilla, et la teinte rouge vient de
//!   `hasRedOverlay` du `LivingRenderState` (`src/render/mod.rs`, en-tete).
//!
//! [`DRIVEN`] est cette table-la, une ligne par entree reellement lue ; les deux
//! entrees que personne ne lit (`Attack`, `Death`) y sont **absentes**, et un
//! test le dit.
//!
//! # Deux pieges d'arithmetique, gardes tels quels
//!
//! 1. **Le `% 2.0F` de Java ne sert a rien**, et le portage le garde quand meme.
//!    `0.05F * sin(...) % 2.0F` porte sur une valeur dans `[-0.05, 0.05]`, et
//!    `0.1F * sin(...) % 2.0F` sur `[-0.1, 0.1]` : le reste par 2 est l'operande.
//!    Rust n'a pas d'operateur `%` sur `f32`, donc [`java_remainder`] refait la
//!    definition de la JLS (§15.17.3, `a - (a/b).trunc()*b`) et un test montre
//!    que c'est l'identite sur toute la plage atteinte — si quelqu'un change
//!    l'amplitude, la fonction reste juste.
//! 2. **L'amazone est decalee deux fois.** Le maillage pose deja `head` a
//!    `y = -3` (`ModelAmazon.java:32`) et `AmazonModel.setupAnim` retire encore 3
//!    a chaque image (`:22`) : la tete finit a **-6**, pas -3, et les jambes a
//!    5.5 au lieu de 9. C'est ce que fait Java ; le portage le copie au lieu de
//!    corriger, et un test le chiffre.
//!
//! # L'ordre des operations
//!
//! [`Anim::apply`] suppose la pose remise a son etat de cuisson — le
//! `reset_all_poses` que le SDK demande avant chaque image
//! (`crates/horizon-mod-vocab/src/client/model_layers.rs:712-718`) — parce que
//! Java ecrit des `-=`. Sans remise a zero, deux appels donnent deux fois le
//! decalage ; un test montre les deux et dit lequel est le bon.

use mod_api::ModelPart;

use super::mesh::{Refusal, part, part_mut};

/// `(float) Math.PI` : le `3.1415927f` que Java passe a `Mth.sin`
/// (`ModelMummy.java:112`, `ModelPharaoh.java:154-157`).
pub const PI: f32 = core::f32::consts::PI;

/// Le `%` de Java sur deux `float` : `a - (a / b).trunc() * b`.
///
/// Rust n'implemente pas `Rem` pour `f32`, et la definition de la JLS n'est pas
/// celle d'un reste euclidien : le signe est celui du **dividende**, comme ici
/// (`(-0.5f32) reste 2 = -0.5`, pas 1.5).
pub fn java_remainder(a: f32, b: f32) -> f32 {
    a - (a / b).trunc() * b
}

/// `Math.max(float, float)` : le plus grand, et `NaN` des qu'un des deux l'est.
///
/// `f32::max` de Rust rend *l'autre* operande quand l'un est `NaN` ; Java rend
/// `NaN`. La difference ne se voit pas sur des angles de jambe, mais elle se
/// voit dans un test, donc elle est ecrite au lieu d'etre supposee.
pub fn java_max(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else if a >= b {
        // `>=` et non `>` : `Math.max(-0.0F, 0.0F)` rend `-0.0F`, et `>=` aussi.
        a
    } else {
        b
    }
}

/// Le `sinPi` prive de `ModelPharaoh` (`:154-157`) : `Mth.sin(f * PI)`.
pub fn sin_pi(f: f32) -> f32 {
    (f * PI).sin()
}

/// Les quatre classes d'animation des neuf modeles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anim {
    /// Rien du tout : `NorsemenModel` est une sous-classe vide.
    None,
    /// `AmazonModel.setupAnim` : cinq decalages en y, sans entree.
    Amazon,
    /// Les bandelettes de la momie (`ModelMummy.java:112-124`).
    Mummy,
    /// La bande doree et la machoire du pharaon (`ModelPharaoh.java:163-165`).
    Pharaoh,
}

impl Anim {
    /// Les quatre, dans l'ordre de la table ci-dessus.
    pub const ALL: [Anim; 4] = [Anim::None, Anim::Amazon, Anim::Mummy, Anim::Pharaoh];

    /// Le nom du `setupAnim` d'ou vient la classe, `fichier.java:lignes`.
    pub const fn source(self) -> &'static str {
        match self {
            Anim::None => "NorsemenModel.java:10 (sous-classe vide de HumanoidModel)",
            Anim::Amazon => "AmazonModel.java:19-27",
            Anim::Mummy => "ModelMummy.java:109-125, ModelArcherMummy.java:110-126",
            Anim::Pharaoh => "ModelPharaoh.java:160-166",
        }
    }

    /// Les entrees que cette classe lit vraiment, [`DRIVEN`] filtre.
    pub fn driven(self) -> impl Iterator<Item = &'static Driven> {
        DRIVEN.iter().filter(move |row| row.anim == self)
    }

    /// Pose le modele pour une image, apres remise a zero des poses.
    ///
    /// `root` est l'arbre cuit (`Model::bake`), pas le maillage : Java tourne des
    /// `ModelPart`, et son constructeur garde les bandelettes du `getChild`
    /// (`ModelMummy.java:24-26`).
    pub fn apply(self, root: &mut ModelPart, frame: Frame) -> Result<(), Refusal> {
        match self {
            Anim::None => Ok(()),
            Anim::Amazon => amazon(root),
            Anim::Mummy => mummy(root, frame.age_ticks),
            Anim::Pharaoh => pharaoh(root, frame.age_ticks),
        }
    }
}

/// Ce qu'une image donne a `setupAnim` : le seul argument que ces modeles lisent.
///
/// `limbSwing`, `limbSwingAmount`, `netHeadYaw` et `headPitch` n'ont pas de champ
/// ici parce qu'aucun des neuf fichiers ne les lit : la marche n'arrive au
/// pharaon que par l'angle des jambes, deja pose dans l'arbre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// `ageInTicks` de l'entite a l'image : les ticks vecus plus le tick partiel.
    pub age_ticks: f32,
}

impl Frame {
    /// Une image a `age_ticks`.
    pub const fn at(age_ticks: f32) -> Frame {
        Frame { age_ticks }
    }
}

/// Les cinq decalages d'`AmazonModel.setupAnim` (`:22-26`), dans son ordre.
///
/// Le maillage porte deja une partie de ces valeurs (`ModelAmazon.java:32` pose
/// `head` a `-3`, `:90` et `:96` les jambes a `9`) : Java les applique deux fois, et
/// le total est ce que voit le joueur. Voir l'en-tete, §« L'amazone est decalee
/// deux fois ».
pub const AMAZON_SHIFT: &[(&str, f32)] = &[
    ("head", -3.0),
    ("right_leg", -3.5),
    ("left_leg", -3.5),
    ("right_arm", -2.0),
    ("left_arm", -2.0),
];

/// Une entree de `setupAnim` et les parties qu'elle fait bouger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Driven {
    /// La classe d'animation qui la lit.
    pub anim: Anim,
    /// L'entree lue.
    pub input: Input,
    /// Les parties qui bougent a cause d'elle.
    pub parts: &'static [&'static str],
    /// Ce que le mouvement est, en une phrase.
    pub how: &'static str,
    /// `fichier.java:ligne` de la lecture.
    pub source: &'static str,
}

/// Les entrees d'un `setupAnim`, plus les deux que le brief nomme et que les
/// modeles n'ont pas.
///
/// `Walk` et `WalkAmount` sont deux arguments distincts de Java ; le pharaon lit
/// une *consequence* (`rightLeg.xRot`), donc la ligne de [`DRIVEN`] porte sur
/// les deux a la fois et le dit dans `how`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// `limbSwing` : l'avancee du cycle de marche.
    Walk,
    /// `limbSwingAmount` : son amplitude, 0 a l'arret.
    WalkAmount,
    /// `ageInTicks` : le compteur de ticks vecus.
    Age,
    /// `netHeadYaw` : le cap de la tete. Lu par `HumanoidModel`, pas par eux.
    HeadYaw,
    /// `headPitch` : l'inclinaison de la tete. Idem.
    HeadPitch,
    /// L'attaque. **Aucun** des neuf modeles ne la lit.
    Attack,
    /// La mort. **Aucun** des neuf modeles ne la lit.
    Death,
}

impl Input {
    /// Les sept, dans l'ordre de la table.
    pub const ALL: [Input; 7] = [
        Input::Walk,
        Input::WalkAmount,
        Input::Age,
        Input::HeadYaw,
        Input::HeadPitch,
        Input::Attack,
        Input::Death,
    ];
}

/// Les trois entrees que les neuf modeles lisent vraiment, et elles seules.
///
/// Ni `Attack` ni `Death` : un raider qui frappe a la meme pose qu'un raider qui
/// marche, et un raider qui meurt ne bascule que par le moteur. `HeadYaw` et
/// `HeadPitch` manquent aussi, parce que c'est `HumanoidModel.setupAnim` qui les
/// applique, en dessous de ces quatre classes.
pub const DRIVEN: &[Driven] = &[
    Driven {
        anim: Anim::Mummy,
        input: Input::Age,
        parts: &["stripLeftA", "stripRightA", "stripRightB"],
        how: "un balancement de 0.05 rad, sinus de periode 60 ticks (PI * age / 30)",
        source: "ModelMummy.java:112-124",
    },
    Driven {
        anim: Anim::Pharaoh,
        input: Input::Age,
        parts: &["jaw"],
        how: "la machoire ouvre de 0.2 a 0.4 rad sur 40 ticks, et glisse de 0.05 a cote",
        source: "ModelPharaoh.java:164-165",
    },
    Driven {
        anim: Anim::Pharaoh,
        input: Input::Walk,
        parts: &["bodyGoldenStrip"],
        how: "la bande doree prend -max(jambe droite, jambe gauche), donc l'angle que vanilla pose depuis limbSwing",
        source: "ModelPharaoh.java:163",
    },
];

/// Le balancement des bandelettes de la momie : `f` de `ModelMummy.java:112`.
///
/// `0.05F * Mth.sin((float) Math.PI * ageInTicks / 30.0F) % 2.0F`, dans cet ordre
/// exact : `(PI * age) / 30`, puis le reste par 2 (voir [`java_remainder`]).
pub fn strip_sway(age_ticks: f32) -> f32 {
    java_remainder(0.05 * (PI * age_ticks / 30.0).sin(), 2.0)
}

/// L'angle des trois bandelettes pour un bras :
/// `(-1.1 * bras.xRot + f, -bras.yRot, -bras.zRot + f)` (`ModelMummy.java:113-116`).
pub fn strip_angle(arm_x_rot: f32, arm_y_rot: f32, arm_z_rot: f32, sway: f32) -> [f32; 3] {
    [-1.1 * arm_x_rot + sway, -arm_y_rot, -arm_z_rot + sway]
}

/// L'angle de la bande doree du pharaon : `-Math.max(rightLeg, leftLeg)`
/// (`ModelPharaoh.java:163`).
pub fn golden_strip_angle(right_leg_x_rot: f32, left_leg_x_rot: f32) -> f32 {
    -java_max(right_leg_x_rot, left_leg_x_rot)
}

/// La machoire du pharaon a `age_ticks` : `(xRot, yRot)` (`ModelPharaoh.java:164-165`).
///
/// `0.3F - 0.1F * sinPi(age / 20.0F) % 2.0F` et
/// `0.05F * sinPi((age + 10.0F) / 20.0F) % 2.0F`. Noter la parenthese : la momie
/// fait `PI * age / 30`, le pharaon `age / 20` puis `* PI` dans `sinPi` — deux
/// ordres de calcul, donc deux flottants qui peuvent differer au dernier bit.
pub fn jaw_angle(age_ticks: f32) -> [f32; 2] {
    let x = 0.3 - java_remainder(0.1 * sin_pi(age_ticks / 20.0), 2.0);
    let y = java_remainder(0.05 * sin_pi((age_ticks + 10.0) / 20.0), 2.0);
    [x, y]
}

/// `AmazonModel.setupAnim` (`:22-26`) : cinq `-=` en y.
fn amazon(root: &mut ModelPart) -> Result<(), Refusal> {
    for &(name, shift) in AMAZON_SHIFT {
        part_mut(root, name, "AmazonModel.java:22-26")?.offset_pos([0.0, shift, 0.0]);
    }
    Ok(())
}

/// `ModelMummy.setupAnim` (`:112-124`), identique dans `ModelArcherMummy`.
fn mummy(root: &mut ModelPart, age_ticks: f32) -> Result<(), Refusal> {
    let sway = strip_sway(age_ticks);
    // Le couple (bras, bandelettes) de `ModelMummy.java:113-124` : une bandelette
    // a gauche, deux a droite.
    for (arm, strips) in [
        ("left_arm", &["stripLeftA"][..]),
        ("right_arm", &["stripRightA", "stripRightB"][..]),
    ] {
        let (x, y, z) = {
            let arm = part(root, arm, "ModelMummy.java:113")?;
            (arm.x_rot, arm.y_rot, arm.z_rot)
        };
        let angle = strip_angle(x, y, z, sway);
        for &strip in strips {
            let strip = part_mut(root, arm, "ModelMummy.java:113")?
                .get_child_mut(strip)
                .ok_or(Refusal::PartMissing {
                    part: strip,
                    asked_by: "ModelMummy.java:113",
                })?;
            strip.set_rotation(angle[0], angle[1], angle[2]);
        }
    }
    Ok(())
}

/// `ModelPharaoh.setupAnim` (`:163-165`).
fn pharaoh(root: &mut ModelPart, age_ticks: f32) -> Result<(), Refusal> {
    let (right, left) = (
        part(root, "right_leg", "ModelPharaoh.java:163")?.x_rot,
        part(root, "left_leg", "ModelPharaoh.java:163")?.x_rot,
    );
    {
        let strip = part_mut(root, "body", "ModelPharaoh.java:163")?
            .get_child_mut("bodyGoldenStrip")
            .ok_or(Refusal::PartMissing {
                part: "bodyGoldenStrip",
                asked_by: "ModelPharaoh.java:163",
            })?;
        strip.x_rot = golden_strip_angle(right, left);
    }
    let angles = jaw_angle(age_ticks);
    let jaw = part_mut(root, "head", "ModelPharaoh.java:164")?
        .get_child_mut("jaw")
        .ok_or(Refusal::PartMissing {
            part: "jaw",
            asked_by: "ModelPharaoh.java:164",
        })?;
    jaw.x_rot = angles[0];
    jaw.y_rot = angles[1];
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raider_models::{Model, from_layer};

    fn baked(layer: &str) -> ModelPart {
        from_layer(layer)
            .expect("le modele est dans la table")
            .bake()
            .expect("le modele se monte")
    }

    fn model(layer: &str) -> &'static Model {
        from_layer(layer).expect("le modele est dans la table")
    }

    #[test]
    fn the_java_remainder_keeps_the_dividend_s_sign() {
        assert_eq!(java_remainder(0.05, 2.0), 0.05);
        assert_eq!(java_remainder(-0.05, 2.0), -0.05);
        assert_eq!(java_remainder(5.0, 2.0), 1.0);
        assert_eq!(java_remainder(-5.0, 2.0), -1.0);
        assert_eq!(java_remainder(4.0, 2.0), 0.0);
    }

    #[test]
    fn the_modulo_by_two_is_the_identity_over_the_reached_range() {
        // C'est le point de l'en-tete : `% 2.0F` ne change rien ici, parce que
        // |0.05 * sin| <= 0.05 et |0.1 * sin| <= 0.1.
        let mut age = 0.0;
        while age < 240.0 {
            let sway = 0.05 * (PI * age / 30.0).sin();
            assert_eq!(java_remainder(sway, 2.0), sway);
            let bite = 0.1 * sin_pi(age / 20.0);
            assert_eq!(java_remainder(bite, 2.0), bite);
            age += 0.25;
        }
    }

    #[test]
    fn java_max_is_not_rust_max_on_nan() {
        assert_eq!(java_max(0.5, 0.2), 0.5);
        assert_eq!(java_max(0.2, 0.5), 0.5);
        assert!(java_max(f32::NAN, 0.5).is_nan());
        assert!(java_max(0.5, f32::NAN).is_nan());
        // `Math.max(-0.0F, 0.0F)` rend `-0.0F`, parce que Java compare par `>=` :
        // l'un des deux zeros est plus grand au sens de `>=`, et c'est `a`.
        assert!(java_max(-0.0, 0.0).is_sign_negative());
        assert!(java_max(0.0, -0.0).is_sign_positive());
    }

    #[test]
    fn sin_pi_is_a_sine_of_period_two() {
        assert_eq!(sin_pi(0.0), 0.0);
        assert!((sin_pi(0.5) - 1.0).abs() < 1e-6);
        assert!(sin_pi(1.0).abs() < 1e-6);
        assert!((sin_pi(1.5) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_strip_sway_has_a_period_of_sixty_ticks() {
        for age in [0.0, 3.5, 17.0, 40.0] {
            assert!((strip_sway(age) - strip_sway(age + 60.0)).abs() < 1e-5);
        }
    }

    #[test]
    fn the_strip_sway_stays_inside_its_amplitude() {
        let mut age = 0.0;
        while age < 60.0 {
            let sway = strip_sway(age);
            assert!(sway.abs() <= 0.050_001, "sway({age}) = {sway}");
            age += 0.5;
        }
        assert_eq!(strip_sway(0.0), 0.0);
    }

    #[test]
    fn a_strip_counter_rotates_its_arm() {
        // 1.1 fois l'angle du bras, et le balancement ajoute a x et z seulement.
        let angle = strip_angle(0.5, 0.25, -0.125, 0.02);
        assert!((angle[0] - (-0.55 + 0.02)).abs() < 1e-6);
        assert_eq!(angle[1], -0.25);
        assert!((angle[2] - (0.125 + 0.02)).abs() < 1e-6);
        assert_eq!(strip_angle(0.0, 0.0, 0.0, 0.0), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn the_pharaoh_strip_follows_the_most_forward_leg() {
        assert_eq!(golden_strip_angle(0.0, 0.0), 0.0);
        assert_eq!(golden_strip_angle(0.5, 0.2), -0.5);
        assert_eq!(golden_strip_angle(0.2, 0.5), -0.5);
        // Une jambe qui part en arriere donne une bande qui penche de l'autre
        // cote : -max(-0.3, -0.1) = -(-0.1) = +0.1.
        assert_eq!(golden_strip_angle(-0.3, -0.1), 0.1);
    }

    #[test]
    fn the_jaw_opens_once_per_forty_ticks() {
        // xRot = 0.3 - 0.1 * sin(PI * age / 20) : ferme a l'age 0, ouvert a 10.
        assert!((jaw_angle(0.0)[0] - 0.3).abs() < 1e-6, "ferme a l'age 0");
        assert!((jaw_angle(10.0)[0] - 0.2).abs() < 1e-6, "ouvert a l'age 10");
        for age in [0.0, 7.0, 33.0] {
            assert!((jaw_angle(age)[0] - jaw_angle(age + 40.0)[0]).abs() < 1e-5);
            assert!((jaw_angle(age)[1] - jaw_angle(age + 40.0)[1]).abs() < 1e-5);
        }
    }

    #[test]
    fn the_jaw_sways_sideways_by_a_twentieth_of_a_radian() {
        assert!((jaw_angle(0.0)[1] - 0.05).abs() < 1e-6);
        let mut age = 0.0;
        while age < 40.0 {
            let [x, y] = jaw_angle(age);
            assert!(y.abs() <= 0.050_001);
            assert!((0.19..=0.41).contains(&x), "xRot = {x} a l'age {age}");
            age += 0.5;
        }
    }

    #[test]
    fn the_amazon_shift_is_five_rows_in_java_s_order() {
        assert_eq!(AMAZON_SHIFT.len(), 5);
        let names: Vec<&str> = AMAZON_SHIFT.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            names,
            ["head", "right_leg", "left_leg", "right_arm", "left_arm"]
        );
        assert_eq!(AMAZON_SHIFT[0].1, -3.0);
        assert_eq!(AMAZON_SHIFT[1].1, -3.5);
        assert_eq!(AMAZON_SHIFT[3].1, -2.0);
    }

    #[test]
    fn an_amazon_is_shifted_twice_because_the_mesh_already_shifts_it() {
        // Le maillage pose `head` a -3 (`ModelAmazon.java:32`) et l'animation
        // retire encore 3 (`AmazonModel.java:22`) : -6, pas -3.
        let mut root = baked("amazon");
        assert_eq!(root.get_child("head").expect("tete").y, -3.0);
        Anim::Amazon.apply(&mut root, Frame::at(0.0)).expect("pose");
        assert_eq!(root.get_child("head").expect("tete").y, -6.0);
        // Les jambes : posees a 9, moins 3.5.
        assert_eq!(root.get_child("right_leg").expect("jambe").y, 5.5);
        assert_eq!(root.get_child("left_leg").expect("jambe").y, 5.5);
        // Les bras : poses a 0, moins 2.
        assert_eq!(root.get_child("right_arm").expect("bras").y, -2.0);
        assert_eq!(root.get_child("left_arm").expect("bras").y, -2.0);
        // Le corps ne bouge pas.
        assert_eq!(root.get_child("body").expect("corps").y, 0.0);
    }

    #[test]
    fn a_pose_must_be_reset_between_frames_or_it_accumulates() {
        let mut root = baked("amazon");
        Anim::Amazon.apply(&mut root, Frame::at(0.0)).expect("pose");
        Anim::Amazon.apply(&mut root, Frame::at(0.0)).expect("pose");
        assert_eq!(
            root.get_child("head").expect("tete").y,
            -9.0,
            "deux images sans remise a zero font deux fois le decalage"
        );
        root.reset_all_poses();
        Anim::Amazon.apply(&mut root, Frame::at(0.0)).expect("pose");
        assert_eq!(root.get_child("head").expect("tete").y, -6.0);
    }

    #[test]
    fn the_norsemen_do_not_move_at_all() {
        for layer in ["shield_maiden", "norsemen_archer", "norsemen_chief"] {
            let mut root = baked(layer);
            let before = root.get_child("head").expect("tete").y;
            Anim::None.apply(&mut root, Frame::at(37.0)).expect("pose");
            assert_eq!(root.get_child("head").expect("tete").y, before);
            assert!(Anim::None.driven().next().is_none());
        }
    }

    #[test]
    fn a_mummy_strip_follows_its_arm_and_the_clock() {
        let mut root = baked("mummy");
        root.get_child_mut("left_arm")
            .expect("bras gauche")
            .set_rotation(0.4, 0.1, -0.2);
        root.get_child_mut("right_arm")
            .expect("bras droit")
            .set_rotation(-0.6, 0.0, 0.0);
        Anim::Mummy.apply(&mut root, Frame::at(15.0)).expect("pose");
        let sway = strip_sway(15.0);
        let left = root
            .get_child("left_arm")
            .expect("bras")
            .get_child("stripLeftA")
            .expect("bandelette");
        assert!((left.x_rot - (-1.1 * 0.4 + sway)).abs() < 1e-6);
        assert!((left.y_rot + 0.1).abs() < 1e-6);
        assert!((left.z_rot - (0.2 + sway)).abs() < 1e-6);
        // Les deux bandelettes du bras droit prennent le meme angle.
        let right = root.get_child("right_arm").expect("bras");
        let a = right.get_child("stripRightA").expect("bandelette").z_rot;
        let b = right.get_child("stripRightB").expect("bandelette").z_rot;
        assert_eq!(a, b);
    }

    #[test]
    fn the_archer_mummy_animates_exactly_like_the_mummy() {
        // Les deux fichiers Java sont identiques a trois lignes pres (l'import,
        // le javadoc, le nom de classe) : meme maillage, meme `setupAnim`.
        let mut plain = baked("mummy");
        let mut archer = baked("archer_mummy");
        Anim::Mummy.apply(&mut plain, Frame::at(9.0)).expect("pose");
        Anim::Mummy
            .apply(&mut archer, Frame::at(9.0))
            .expect("pose");
        let a = plain
            .get_child("left_arm")
            .expect("bras")
            .get_child("stripLeftA");
        let b = archer
            .get_child("left_arm")
            .expect("bras")
            .get_child("stripLeftA");
        assert_eq!(a.expect("bandelette").x_rot, b.expect("bandelette").x_rot);
        assert_eq!(plain.polygons.len(), 0, "la racine n'a pas de faces");
    }

    #[test]
    fn the_pharaoh_poses_his_strip_from_his_legs_and_his_jaw_from_the_clock() {
        let mut root = baked("pharao");
        root.get_child_mut("right_leg")
            .expect("jambe")
            .set_rotation(0.7, 0.0, 0.0);
        root.get_child_mut("left_leg")
            .expect("jambe")
            .set_rotation(-0.2, 0.0, 0.0);
        Anim::Pharaoh
            .apply(&mut root, Frame::at(20.0))
            .expect("pose");
        let strip = root
            .get_child("body")
            .expect("corps")
            .get_child("bodyGoldenStrip")
            .expect("bande doree");
        assert_eq!(strip.x_rot, -0.7);
        let jaw = root
            .get_child("head")
            .expect("tete")
            .get_child("jaw")
            .expect("machoire");
        let expected = jaw_angle(20.0);
        assert_eq!([jaw.x_rot, jaw.y_rot], expected);
        assert_eq!(jaw.z_rot, 0.0, "Java ne touche pas a z");
    }

    #[test]
    fn a_model_whose_part_is_missing_says_which_one() {
        // Un arbre sans aucune partie : l'amazone ne touche que des parties de
        // vanilla, donc c'est un maillage vide qui la fait refuser, pas un
        // humanide nu.
        let mut empty =
            mod_api::LayerDefinition::create(mod_api::MeshDefinition::new(), 64, 64).bake_root();
        assert_eq!(
            Anim::Amazon.apply(&mut empty, Frame::at(0.0)).err(),
            Some(Refusal::PartMissing {
                part: "head",
                asked_by: "AmazonModel.java:22-26"
            })
        );
        // Les deux autres cherchent des parties qui n'existent que chez elles.
        let mut vanilla =
            mod_api::LayerDefinition::create(crate::raider_models::mesh::humanoid(), 64, 64)
                .bake_root();
        assert_eq!(
            Anim::Pharaoh.apply(&mut vanilla, Frame::at(0.0)).err(),
            Some(Refusal::PartMissing {
                part: "bodyGoldenStrip",
                asked_by: "ModelPharaoh.java:163"
            })
        );
        assert_eq!(
            Anim::Mummy.apply(&mut vanilla, Frame::at(0.0)).err(),
            Some(Refusal::PartMissing {
                part: "stripLeftA",
                asked_by: "ModelMummy.java:113"
            })
        );
    }

    #[test]
    fn no_raider_reads_the_attack_or_the_death() {
        for row in DRIVEN {
            assert_ne!(row.input, Input::Attack);
            assert_ne!(row.input, Input::Death);
        }
        for anim in Anim::ALL {
            assert!(
                !anim.driven().any(|row| row.input == Input::Attack),
                "{anim:?} lit l'attaque"
            );
            assert!(
                !anim.driven().any(|row| row.input == Input::Death),
                "{anim:?} lit la mort"
            );
        }
    }

    #[test]
    fn only_the_pharaoh_walks_and_only_through_his_legs() {
        let walking: Vec<&Driven> = DRIVEN
            .iter()
            .filter(|row| row.input == Input::Walk || row.input == Input::WalkAmount)
            .collect();
        assert_eq!(walking.len(), 1);
        assert_eq!(walking[0].anim, Anim::Pharaoh);
        assert_eq!(walking[0].parts.len(), 1);
        assert_eq!(walking[0].parts[0], "bodyGoldenStrip");
        assert!(walking[0].how.contains("jambe") || walking[0].how.contains("leg"));
    }

    #[test]
    fn only_two_classes_read_the_clock_and_one_reads_nothing() {
        assert_eq!(Anim::Amazon.driven().count(), 0);
        assert_eq!(Anim::None.driven().count(), 0);
        assert_eq!(Anim::Mummy.driven().count(), 1);
        assert_eq!(Anim::Pharaoh.driven().count(), 2);
        assert!(Anim::Mummy.driven().all(|row| row.input == Input::Age));
        let parts: Vec<&str> = Anim::Mummy
            .driven()
            .flat_map(|row| row.parts)
            .copied()
            .collect();
        assert_eq!(parts, ["stripLeftA", "stripRightA", "stripRightB"]);
    }

    #[test]
    fn every_driven_row_names_a_model_that_takes_it_and_a_source() {
        for row in DRIVEN {
            assert!(
                row.source.contains(".java:"),
                "{} n'a pas de source",
                row.how
            );
            let model = match row.anim {
                Anim::Mummy => model("mummy"),
                Anim::Pharaoh => model("pharao"),
                other => panic!("{other:?} n'a pas de ligne dans DRIVEN"),
            };
            let mut root = model.bake().expect("montage");
            row.anim
                .apply(&mut root, Frame::at(0.0))
                .expect("la pose doit passer sur le vrai modele");
        }
    }

    #[test]
    fn input_has_seven_entries_and_each_anim_names_its_source() {
        assert_eq!(Input::ALL.len(), 7);
        for anim in Anim::ALL {
            assert!(anim.source().contains(".java:"));
        }
        assert_eq!(Anim::ALL.len(), 4);
    }
}
