//! Les regles de `setupAnim` : quelle partie montre, et a quel moment.
//!
//! Java reference : le `setupAnim` de chacun des 21 modeles portes, et les deux
//! portes de `CitizenModel` qu'elles lisent —
//! `isWorking` (`CitizenModel.java:104-108`) et `displayHat`
//! (`CitizenModel.java:114-123`).
//!
//! **Une phrase.** Une regle est un chemin dans l'arbre cuit et une condition ;
//! Java ecrit `body.getChild("dress").visible = entity.getPose() != Pose.SLEEPING`
//! (`FemaleCitizenModel.java:69`), le port ecrit la meme chose en donnee.
//!
//! # Ce qui est repris, et ce qui est ajoute
//!
//! [`crate::render::states`] porte deja le vocabulaire des conditions
//! ([`Condition`]), les dix-sept marques de rendu ([`MARKS`]) et `displayHat`.
//! Ce fichier **ne le reecrit pas** : [`Rule::State`] enveloppe son enum. Il ajoute
//! ce que cet enum ne sait pas encore dire, mesure sur les 21 modeles :
//!
//! | Ajout | Java | Combien |
//! | --- | --- | --- |
//! | [`Rule::ChestEmpty`] | `!entity.hasItemInSlot(EquipmentSlot.CHEST)` (`FemaleKnightModel.java:78`) | 1 regle |
//! | [`Rule::StaffOut`] | `showPole` = `!sleeping && isWorking && mainHand empty` (`MaleShepherdModel.java:87`) | 2 modeles |
//! | [`Rule::NotStaffOut`] | `!showPole`, sur le bras droit (`MaleShepherdModel.java:89`) | 2 modeles |
//!
//! `MANQUANT.md` §1 demande que `Condition` gagne ces trois portes plutot que de
//! les garder ici ; c'est une ligne a ajouter dans une autre tranche, pas une API
//! a inventer.
//!
//! # Deux simplifications, avec leur preuve
//!
//! - `entity.getPose() != Pose.SLEEPING && displayHat(entity)`
//!   (`FemaleAristocratModel.java:132`) vaut `displayHat(entity)` : `displayHat`
//!   rend deja `false` quand la pose est `SLEEPING` (`CitizenModel.java:118`). La
//!   table ecrit [`Condition::Hat`] et la ligne Java est citee dans la source de
//!   la regle.
//! - `isWorking(entity)` est `marks.contains("working")`
//!   (`CitizenModel.java:106-109`), et c'est **une sous-chaine**, pas une egalite :
//!   [`crate::render::states::is_working`] le fait deja, et un test de cette
//!   tranche verifie qu'aucune marque n'est une sous-chaine d'une autre.
//!
//! **Ce que ce fichier ne fait pas** : aucun dessin, aucun `VertexConsumer`, aucun
//! `BlockEntityDrawContext`. Une regle est un booleen, une pose est un arbre.

use crate::client_models::Refusal;
use crate::render::states::{Condition, Ctx, HatInputs, display_hat, is_working};
use mod_api::ModelPart;

/// Une condition de visibilite : celle de `render::states`, ou l'une des trois que
/// son enum ne sait pas encore dire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Une regle deja exprimee par [`crate::render::states::Condition`].
    State(Condition),
    /// `!entity.hasItemInSlot(EquipmentSlot.CHEST)` : le plastron de la garde
    /// disparait sous une piece d'armure (`FemaleKnightModel.java:78`).
    ChestEmpty,
    /// `showPole`, le baton du berger : la condition composee de Java —
    /// `!sleeping && isWorking && mainHand empty` (`MaleShepherdModel.java:87`,
    /// `FemaleShepherdModel.java:88`).
    StaffOut,
    /// `!showPole` : le bras droit revient quand le baton s'en va
    /// (`MaleShepherdModel.java:89`).
    NotStaffOut,
}

impl Rule {
    /// La phrase de Java, telle qu'elle s'ecrirait dans un rapport.
    pub const fn java(self) -> &'static str {
        match self {
            Rule::State(Condition::Working) => "isWorking(entity)",
            Rule::State(Condition::WorkingAndHat) => "isWorking(entity) && displayHat(entity)",
            Rule::State(Condition::Hat) => "displayHat(entity)",
            Rule::State(Condition::NotSleeping) => "entity.getPose() != Pose.SLEEPING",
            Rule::State(Condition::NotSleepingWorking) => {
                "entity.getPose() != Pose.SLEEPING && isWorking(entity)"
            }
            Rule::State(Condition::Mark(_)) => "entity.getRenderMetadata().contains(RENDER_META_*)",
            Rule::State(Condition::NotMark(_)) => "!entity.getRenderMetadata().contains(RENDER_META_*)",
            Rule::State(Condition::MarkAndWorking(_)) => {
                "entity.getRenderMetadata().contains(RENDER_META_*) && isWorking(entity)"
            }
            Rule::State(Condition::MarkNotSleeping(_)) => {
                "entity.getPose() != Pose.SLEEPING && contains(RENDER_META_*)"
            }
            Rule::State(Condition::MarkNotSleepingWorking(_)) => {
                "!sleeping && contains(RENDER_META_*) && isWorking(entity)"
            }
            Rule::ChestEmpty => "!entity.hasItemInSlot(EquipmentSlot.CHEST)",
            Rule::StaffOut => "showPole",
            Rule::NotStaffOut => "!showPole",
        }
    }

    /// Si la partie se voit dans cette image.
    pub fn holds(self, frame: &Frame<'_>) -> bool {
        match self {
            Rule::State(condition) => condition.holds(&frame.state),
            Rule::ChestEmpty => frame.chest_empty,
            Rule::StaffOut => frame.staff_out(),
            Rule::NotStaffOut => !frame.staff_out(),
        }
    }
}

impl From<Condition> for Rule {
    fn from(value: Condition) -> Rule {
        Rule::State(value)
    }
}

/// Les entrees d'une image : les trois de `render::states::Ctx`, plus les deux
/// emplacements que trois regles lisent.
///
/// Aucune de ces cinq valeurs ne s'invente ici : elles viennent de l'entite, comme
/// en Java. `MANQUANT.md` §2 dit pourquoi une image ne peut pas les lire
/// elle-meme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    /// Les marques de rendu, la pose et `displayHat` (`render::states::Ctx`).
    pub state: Ctx<'a>,
    /// `entity.getItemBySlot(EquipmentSlot.CHEST).isEmpty()`.
    pub chest_empty: bool,
    /// `entity.getMainHandItem().isEmpty()`.
    pub main_hand_empty: bool,
}

impl<'a> Frame<'a> {
    /// Une image depuis les trois entrees de `Ctx`.
    pub const fn new(state: Ctx<'a>, chest_empty: bool, main_hand_empty: bool) -> Frame<'a> {
        Frame {
            state,
            chest_empty,
            main_hand_empty,
        }
    }

    /// Une image depuis ce qu'une entite porte : `displayHat` est calcule ici, pas
    /// ailleurs, pour qu'il n'y ait qu'une reponse.
    pub fn from_entity(
        marks: &'a str,
        sleeping: bool,
        hat: HatInputs,
        chest_empty: bool,
        main_hand_empty: bool,
    ) -> Frame<'a> {
        Frame::new(
            Ctx {
                marks,
                sleeping,
                hat: display_hat(hat),
            },
            chest_empty,
            main_hand_empty,
        )
    }

    /// `showPole` : `!sleeping && isWorking && mainHand empty`
    /// (`MaleShepherdModel.java:87`).
    pub fn staff_out(&self) -> bool {
        !self.state.sleeping && is_working(self.state.marks) && self.main_hand_empty
    }

    /// Une image neutre : debout, sans marque, les deux emplacements vides. C'est
    /// l'etat d'un citoyen qui n'a rien en main et rien sur la tete, celui dont le
    /// `setupAnim` ne montre que les parties permanentes.
    pub const NEUTRAL: Frame<'static> = Frame {
        state: Ctx {
            marks: "",
            sleeping: false,
            hat: true,
        },
        chest_empty: true,
        main_hand_empty: true,
    };
}

/// Une regle : le chemin d'une partie et la condition qui la montre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkRow {
    /// Le chemin dans l'arbre, ecrit comme Java l'ecrit :
    /// `body.getChild("dress")` est `body/dress`,
    /// `body.getChild("LogPack").getChild("Logs")` est `body/LogPack/Logs`.
    pub part: &'static str,
    /// Ce qui doit tenir pour qu'elle soit dessinee.
    pub when: Rule,
    /// `fichier.java:ligne` de l'affectation.
    pub source: &'static str,
}

/// Une ligne de table, courte a ecrire : `MarkRow::row("body/dress", Hat, "...")`.
const fn row(part: &'static str, when: Rule, source: &'static str) -> MarkRow {
    MarkRow { part, when, source }
}

/// Aucune regle : un modele dont les parties sont toutes permanentes.
pub const NONE: &[MarkRow] = &[];

/// Le chapeau de marin du citoyen et du noble : `displayHat` seul
/// (`MaleCitizenModel.java:70`, `MaleNobleModel.java:73`).
pub const MALE_CITIZEN: &[MarkRow] = &[row(
    "head/SailorHat1",
    Rule::State(Condition::Hat),
    "MaleCitizenModel.java:70",
)];

/// La robe de la citoyenne : cachee quand elle dort (`FemaleCitizenModel.java:69`).
pub const FEMALE_CITIZEN: &[MarkRow] = &[row(
    "body/dress",
    Rule::State(Condition::NotSleeping),
    "FemaleCitizenModel.java:69",
)];

/// Le chapeau du noble (`MaleNobleModel.java:73`).
pub const MALE_NOBLE: &[MarkRow] = &[row(
    "head/SailorHat1",
    Rule::State(Condition::Hat),
    "MaleNobleModel.java:73",
)];

/// Les quatre regles de la noble : deux chapeaux et deux habits de nuit
/// (`FemaleNobleModle.java:109-112`).
pub const FEMALE_NOBLE: &[MarkRow] = &[
    row("head/SimpleHat", Rule::State(Condition::NotSleeping), "FemaleNobleModle.java:109"),
    row("head/Hat", Rule::State(Condition::Hat), "FemaleNobleModle.java:110"),
    row("body/NobleDress", Rule::State(Condition::NotSleeping), "FemaleNobleModle.java:111"),
    row("body/handbag", Rule::State(Condition::NotSleeping), "FemaleNobleModle.java:112"),
];

/// Le chapeau de l'aristocrate (`MaleAristocratModel.java:65`).
pub const MALE_ARISTOCRAT: &[MarkRow] = &[row(
    "head/FancyHat",
    Rule::State(Condition::Hat),
    "MaleAristocratModel.java:65",
)];

/// Les cinq regles de l'aristocrate : trois jupes, le chapeau et l'ombrelle
/// (`FemaleAristocratModel.java:129-133`).
///
/// `umbrellaArm` est un **champ** du modele, pas un nom dans l'arbre
/// (`this.umbrellaArm = part.getChild("FoldedLeftArm")`,
/// `FemaleAristocratModel.java:23`) : le chemin est donc celui de la partie.
pub const FEMALE_ARISTOCRAT: &[MarkRow] = &[
    row("body/SkirtMiddle", Rule::State(Condition::NotSleeping), "FemaleAristocratModel.java:129"),
    row("body/SkirtBottom", Rule::State(Condition::NotSleeping), "FemaleAristocratModel.java:130"),
    row("body/SkirtTop", Rule::State(Condition::NotSleeping), "FemaleAristocratModel.java:131"),
    // Java ecrit `!sleeping && displayHat` ; `displayHat` teste deja `sleeping`
    // (`CitizenModel.java:118`), donc la regle est `Hat`.
    row("head/FancyHat", Rule::State(Condition::Hat), "FemaleAristocratModel.java:132"),
    row("FoldedLeftArm", Rule::State(Condition::NotSleeping), "FemaleAristocratModel.java:133"),
];

/// Le petit chapeau de marin de l'enfant : cache quand il dort
/// (`MaleChildModel.java:70`).
pub const MALE_CHILD: &[MarkRow] = &[row(
    "head/littleSailorHat",
    Rule::State(Condition::NotSleeping),
    "MaleChildModel.java:70",
)];

/// L'archer : le chapeau n'apparait **qu'en travaillant**, et le carquois suit la
/// marque `arrow` (`MaleArcherModel.java:81-82`).
pub const MALE_ARCHER: &[MarkRow] = &[
    row("head/SailorHat1", Rule::State(Condition::WorkingAndHat), "MaleArcherModel.java:81"),
    row("body/quiver", Rule::State(Condition::Mark("arrow")), "MaleArcherModel.java:82"),
];

/// L'archere : meme carquois, chapeau de bucheron (`FemaleArcherModel.java:86-87`).
pub const FEMALE_ARCHER: &[MarkRow] = &[
    row("head/WoodsmanHat", Rule::State(Condition::WorkingAndHat), "FemaleArcherModel.java:86"),
    row("body/quiver", Rule::State(Condition::Mark("arrow")), "FemaleArcherModel.java:87"),
];

/// Le chevalier (`MaleKnightModel.java:66`).
pub const MALE_KNIGHT: &[MarkRow] = &[row(
    "head/FancyHat",
    Rule::State(Condition::Hat),
    "MaleKnightModel.java:66",
)];

/// La garde : son plastron disparait sous une armure de poitrine
/// (`FemaleKnightModel.java:77-78`).
pub const FEMALE_KNIGHT: &[MarkRow] = &[
    row("head/FancyHat", Rule::State(Condition::Hat), "FemaleKnightModel.java:77"),
    row("body/breast", Rule::ChestEmpty, "FemaleKnightModel.java:78"),
];

/// Le vacher : le seau est **dans la jambe droite**, le chapeau de paille suit
/// `displayHat` et la paille disparait au lit (`MaleCowHerderModel.java:80-82`).
pub const MALE_COW_HERDER: &[MarkRow] = &[
    row("right_leg/bucketwithHandle", Rule::State(Condition::Mark("bucket")), "MaleCowHerderModel.java:80"),
    row("head/RoundHat", Rule::State(Condition::Hat), "MaleCowHerderModel.java:81"),
    row("head/straw", Rule::State(Condition::NotSleeping), "MaleCowHerderModel.java:82"),
];

/// La vachere : le seau est **dans le corps**, pas dans la jambe
/// (`FemaleCowHerderModel.java:85-86`).
pub const FEMALE_COW_HERDER: &[MarkRow] = &[
    row("body/bucketwithHandle", Rule::State(Condition::Mark("bucket")), "FemaleCowHerderModel.java:85"),
    row("head/LassCap", Rule::State(Condition::Hat), "FemaleCowHerderModel.java:86"),
];

/// Le berger : le baton remplace le bras droit, qui revient sans lui
/// (`MaleShepherdModel.java:88-91`).
pub const MALE_SHEPHERD: &[MarkRow] = &[
    row("body/FoldedRightArm", Rule::StaffOut, "MaleShepherdModel.java:88"),
    row("right_arm", Rule::NotStaffOut, "MaleShepherdModel.java:89"),
    row("head/straw", Rule::State(Condition::NotSleeping), "MaleShepherdModel.java:90"),
    row("head/Cap", Rule::State(Condition::Hat), "MaleShepherdModel.java:91"),
];

/// La bergere : le meme baton, la coiffe a la place du chapeau de paille
/// (`FemaleShepherdModel.java:89-91`).
pub const FEMALE_SHEPHERD: &[MarkRow] = &[
    row("body/FoldedRightArm", Rule::StaffOut, "FemaleShepherdModel.java:89"),
    row("right_arm", Rule::NotStaffOut, "FemaleShepherdModel.java:90"),
    row("head/LassCap", Rule::State(Condition::Hat), "FemaleShepherdModel.java:91"),
];

/// Applique les regles d'un modele a son arbre cuit.
///
/// Un chemin de Java est resolu partie par partie ; un chemin qui n'existe pas
/// rend [`Refusal::MarkPathMissing`] en nommant la ligne Java fautive, au lieu de
/// laisser un `getChild` nul lever plus tard comme Java le ferait.
pub fn apply(
    layer: &'static str,
    root: &mut ModelPart,
    rows: &'static [MarkRow],
    frame: &Frame<'_>,
) -> Result<(), Refusal> {
    for rule in rows {
        let part = walk(root, rule.part.split('/').collect::<Vec<_>>().as_slice()).ok_or(
            Refusal::MarkPathMissing {
                layer,
                path: rule.part,
                source: rule.source,
            },
        )?;
        part.visible = rule.when.holds(frame);
    }
    Ok(())
}

/// Descend un chemin de `body/dress` dans l'arbre.
///
/// Recursif et non iteratif : une boucle qui reassigne un `&mut` a chaque tour ne
/// passe pas l'emprunt, et un `Refusal` vaut mieux qu'un `unsafe`.
fn walk<'a>(part: &'a mut ModelPart, path: &[&str]) -> Option<&'a mut ModelPart> {
    match path.split_first() {
        None => Some(part),
        Some((name, rest)) => {
            let child = part.get_child_mut(name)?;
            walk(child, rest)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_models::{MODELS, from_layer};

    fn frame(marks: &'static str, sleeping: bool, hat: bool, chest_empty: bool, main: bool) -> Frame<'static> {
        Frame::new(Ctx { marks, sleeping, hat }, chest_empty, main)
    }

    #[test]
    fn every_mark_path_exists_in_its_model() {
        // Le test qui compte : 45 regles, 21 modeles, aucun chemin invente.
        let mut total = 0;
        for model in MODELS {
            let mut root = model.bake().expect("modele cuit");
            model
                .pose(&mut root, &Frame::NEUTRAL)
                .unwrap_or_else(|err| panic!("{} : {err}", model.layer));
            total += model.marks.len();
        }
        assert_eq!(total, 33, "les 33 regles de setupAnim portees");
    }

    #[test]
    fn a_model_without_a_rule_keeps_every_part_visible() {
        let settler = from_layer("male_settler").expect("settler");
        assert!(settler.marks.is_empty());
        let mut root = settler.bake().expect("cuit");
        settler.pose(&mut root, &Frame::NEUTRAL).expect("aucune regle");
        for name in ["head", "body", "right_arm", "left_arm", "right_leg", "left_leg"] {
            let part = root.get_child(name).expect("partie");
            assert!(part.visible, "{name}");
        }
        // Le bouc est un enfant de la tete, pas de la racine (`MaleSettlerModel.java:29`).
        let beard = root.get_child("head").expect("tete").get_child("shortBeard").expect("bouc");
        assert!(beard.visible);
        // Une seule chose est cachee sans regle : le chapeau de la grille, que le
        // constructeur cache (`MaleSettlerModel.java:18`).
        assert!(!root.get_child("hat").expect("chapeau").visible);
    }

    #[test]
    fn the_dress_of_the_citizen_is_hidden_only_while_asleep() {
        let model = from_layer("female_citizen").expect("citoyenne");
        assert_eq!(model.marks.len(), 1);
        let mut root = model.bake().expect("cuit");
        model.pose(&mut root, &frame("", false, true, true, true)).expect("reve");
        assert!(root.get_child("body").expect("corps").get_child("dress").expect("robe").visible);
        model.pose(&mut root, &frame("", true, false, true, true)).expect("sommeil");
        assert!(!root.get_child("body").expect("corps").get_child("dress").expect("robe").visible);
    }

    #[test]
    fn the_archer_s_hat_needs_work_and_the_quiver_needs_the_arrow() {
        let model = from_layer("male_archer").expect("archer");
        let mut root = model.bake().expect("cuit");
        model.pose(&mut root, &frame("", false, true, true, true)).expect("au repos");
        let hat = root.get_child("head").expect("tete").get_child("SailorHat1").expect("chapeau");
        assert!(!hat.visible, "sans la marque `working`, pas de chapeau");
        let quiver = root.get_child("body").expect("corps").get_child("quiver").expect("carquois");
        assert!(!quiver.visible);
        model.pose(&mut root, &frame("working", false, true, true, true)).expect("au travail");
        assert!(root.get_child("head").expect("tete").get_child("SailorHat1").expect("chapeau").visible);
        model.pose(&mut root, &frame("working arrow", false, true, true, true)).expect("fleche");
        assert!(root.get_child("body").expect("corps").get_child("quiver").expect("carquois").visible);
    }

    #[test]
    fn the_knight_s_breastplate_gives_way_to_a_chest_item() {
        let model = from_layer("female_knight").expect("garde");
        let mut root = model.bake().expect("cuit");
        model.pose(&mut root, &frame("", false, true, true, true)).expect("torse nu");
        assert!(root.get_child("body").expect("corps").get_child("breast").expect("plastron").visible);
        model.pose(&mut root, &frame("", false, true, false, true)).expect("armure");
        assert!(!root.get_child("body").expect("corps").get_child("breast").expect("plastron").visible);
    }

    #[test]
    fn the_herder_s_pole_replaces_the_right_arm() {
        let model = from_layer("male_sheepfarmer").expect("berger");
        let mut root = model.bake().expect("cuit");
        // Au repos, le bras est la ; il n'y a pas de baton.
        model.pose(&mut root, &frame("", false, true, true, true)).expect("repos");
        assert!(root.get_child("right_arm").expect("bras").visible);
        assert!(!root.get_child("body").expect("corps").get_child("FoldedRightArm").expect("baton").visible);
        // Au travail, la main vide : le baton remplace le bras.
        model.pose(&mut root, &frame("working", false, true, true, true)).expect("baton");
        assert!(!root.get_child("right_arm").expect("bras").visible);
        assert!(root.get_child("body").expect("corps").get_child("FoldedRightArm").expect("baton").visible);
        // Au travail mais la main pleine : le bras reste.
        model.pose(&mut root, &frame("working", false, true, true, false)).expect("main pleine");
        assert!(root.get_child("right_arm").expect("bras").visible);
        // Endormi : ni bras de baton, ni baton.
        model.pose(&mut root, &frame("working", true, false, true, true)).expect("sommeil");
        assert!(root.get_child("right_arm").expect("bras").visible);
    }

    #[test]
    fn the_cow_herder_s_bucket_hangs_in_two_different_places() {
        let male = from_layer("male_cowfarmer").expect("vacher");
        assert!(male.marks.iter().any(|r| r.part == "right_leg/bucketwithHandle"));
        let female = from_layer("female_cowfarmer").expect("vachere");
        assert!(female.marks.iter().any(|r| r.part == "body/bucketwithHandle"));
        let mut root = male.bake().expect("cuit");
        male.pose(&mut root, &frame("bucket", false, true, true, true)).expect("seau");
        let leg = root.get_child("right_leg").expect("jambe");
        assert!(leg.get_child("bucketwithHandle").expect("seau").visible);
        // Sans marque, le seau ne se voit pas ; la paille reste.
        male.pose(&mut root, &frame("", false, true, true, true)).expect("sans seau");
        assert!(!root.get_child("right_leg").expect("jambe").get_child("bucketwithHandle").expect("seau").visible);
        assert!(root.get_child("head").expect("tete").get_child("straw").expect("paille").visible);
    }

    #[test]
    fn the_redundant_hat_rule_of_the_aristocrat_is_hat() {
        // `!sleeping && displayHat` -> `Hat`, parce que `displayHat` teste deja
        // l'endormissement (`CitizenModel.java:118`).
        let rule = FEMALE_ARISTOCRAT
            .iter()
            .find(|r| r.part == "head/FancyHat")
            .expect("regle du chapeau");
        assert_eq!(rule.when, Rule::State(Condition::Hat));
        assert!(rule.when.java().contains("displayHat"));
        let asleep = frame("", true, false, true, true);
        assert!(!rule.when.holds(&asleep));
        let awake = frame("", false, true, true, true);
        assert!(rule.when.holds(&awake));
    }

    #[test]
    fn the_umbrella_of_the_aristocrat_follows_the_field_not_a_get_child() {
        // `umbrellaArm = part.getChild("FoldedLeftArm")` : le chemin est celui de
        // la partie, et elle existe bien dans l'arbre.
        let model = from_layer("female_aristocrat").expect("aristocrate");
        let mut root = model.bake().expect("cuit");
        model.pose(&mut root, &frame("", true, false, true, true)).expect("sommeil");
        assert!(!root.get_child("FoldedLeftArm").expect("ombrelle").visible);
        model.pose(&mut root, &frame("", false, true, true, true)).expect("reveil");
        assert!(root.get_child("FoldedLeftArm").expect("ombrelle").visible);
    }

    #[test]
    fn a_missing_path_is_refused_by_naming_the_java_line() {
        const WRONG: &[MarkRow] = &[row("body/nope", Rule::State(Condition::Hat), "MaleCitizenModel.java:70")];
        let model = from_layer("male_citizen").expect("citoyen");
        let mut root = model.bake().expect("cuit");
        let err = apply("male_citizen", &mut root, WRONG, &Frame::NEUTRAL).expect_err("refus");
        assert_eq!(
            err,
            Refusal::MarkPathMissing {
                layer: "male_citizen",
                path: "body/nope",
                source: "MaleCitizenModel.java:70"
            }
        );
        assert!(err.to_string().contains("body/nope"));
    }

    #[test]
    fn the_rule_names_are_the_java_ones() {
        assert_eq!(Rule::ChestEmpty.java(), "!entity.hasItemInSlot(EquipmentSlot.CHEST)");
        assert_eq!(Rule::StaffOut.java(), "showPole");
        assert_eq!(Rule::NotStaffOut.java(), "!showPole");
        assert_eq!(Rule::from(Condition::Working).java(), "isWorking(entity)");
        assert_eq!(Rule::from(Condition::WorkingAndHat).java(), "isWorking(entity) && displayHat(entity)");
    }

    #[test]
    fn staff_out_is_the_three_gates_of_java() {
        // Les trois portes : `!sleeping && isWorking && mainHand empty`.
        assert!(frame("working", false, true, true, true).staff_out());
        assert!(!frame("", false, true, true, true).staff_out(), "sans la marque `working`");
        assert!(!frame("working", true, false, true, true).staff_out(), "endormi au travail");
        assert!(!frame("working", false, true, true, false).staff_out(), "main pleine");
        assert!(is_working("working") && !is_working(""));
        assert!(Rule::StaffOut.holds(&frame("working", false, true, true, true)));
        assert!(Rule::NotStaffOut.holds(&frame("", false, true, true, true)));
    }

    #[test]
    fn the_hat_gate_is_the_one_of_citizen_model() {
        // `Frame::from_entity` doit rendre la meme reponse que `display_hat`.
        let asleep = HatInputs { sleeping: true, head_empty: true, view_allows: Some(true) };
        assert!(!Frame::from_entity("", true, asleep, true, true).state.hat);
        let helmet = HatInputs { sleeping: false, head_empty: false, view_allows: Some(true) };
        assert!(!Frame::from_entity("", false, helmet, true, true).state.hat);
        let bare = HatInputs { sleeping: false, head_empty: true, view_allows: None };
        assert!(Frame::from_entity("", false, bare, true, true).state.hat);
        let skin = HatInputs { sleeping: false, head_empty: true, view_allows: Some(false) };
        assert!(!Frame::from_entity("", false, skin, true, true).state.hat);
    }

    #[test]
    fn the_female_noble_has_two_hats_and_two_clothes() {
        let model = from_layer("female_citizennoble").expect("noble");
        assert_eq!(model.marks.len(), 4);
        assert_eq!(FEMALE_NOBLE[0].part, "head/SimpleHat");
        assert_eq!(FEMALE_NOBLE[1].part, "head/Hat");
        assert_eq!(FEMALE_NOBLE[2].part, "body/NobleDress");
        assert_eq!(FEMALE_NOBLE[3].part, "body/handbag");
        // Deux chapeaux pour une tete : `SimpleHat` tient au sommeil, `Hat` a
        // `displayHat`, et ils ne se cachent pas au meme moment.
        let mut root = model.bake().expect("cuit");
        model.pose(&mut root, &frame("", true, false, true, true)).expect("sommeil");
        let head = root.get_child("head").expect("tete");
        assert!(!head.get_child("SimpleHat").expect("coiffe").visible);
        assert!(!head.get_child("Hat").expect("chapeau").visible);
        model.pose(&mut root, &frame("", false, false, true, true)).expect("chapeau interdit");
        let head = root.get_child("head").expect("tete");
        assert!(head.get_child("SimpleHat").expect("coiffe").visible);
        assert!(!head.get_child("Hat").expect("chapeau").visible, "un casque sur la tete");
    }

    #[test]
    fn every_rule_cites_its_own_model_file() {
        for model in MODELS {
            for rule in model.marks {
                assert!(
                    rule.source.starts_with(model.class),
                    "{} : `{}` cite {}",
                    model.layer,
                    rule.part,
                    rule.source
                );
                assert!(rule.source.contains(".java:"));
                assert!(!rule.part.is_empty() && !rule.part.contains("//"));
            }
        }
    }

    #[test]
    fn no_mark_is_a_substring_of_another() {
        // `isWorking` est un `contains` : la table de `render::states` ne tient que
        // parce qu'aucune marque n'est une sous-chaine d'une autre.
        use crate::render::states::MARKS;
        for a in MARKS {
            for b in MARKS {
                if a.key != b.key {
                    assert!(!b.key.contains(a.key), "`{}` contient `{}`", b.key, a.key);
                }
            }
        }
    }
}
