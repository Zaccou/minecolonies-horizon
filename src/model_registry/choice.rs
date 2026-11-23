//! Which of a model type's two models one frame wears, and where its texture comes
//! from.
//!
//! Java reference: `core/client/render/RenderBipedCitizen.java` — the choice at
//! `:80-98` and the texture at `:135-144` — plus the two data views it reads
//! (`core/colony/CitizenDataView.java:601-606`,
//! `core/colony/VisitorDataView.java:57-81`) and
//! `api/client/render/modeltype/CitizenModel.java:45-49`.
//!
//! **The renderer does not choose the model.** By the time a frame runs, the
//! citizen's model id is already on it (`AbstractEntityCitizen.modelId`, written by
//! `CitizenJobHandler.setModelDependingOnJob`, ported in
//! [`crate::citizen_handlers::job`]). What is left for the renderer is one ternary:
//! **female or male** (`:83`). That is the whole of "choosing a model from the
//! state" — age and job were read one handler earlier, and the profession never
//! reaches this file.
//!
//! **Three things this ternary carries that the doc does not say.**
//!
//! 1. **The null test does nothing.** `:84-88` reads
//!    `if (model == null) { model = <the same expression again>; }`. It cannot
//!    change `model`, and the `null` it was written for — `custom`'s female model
//!    (`ModModelTypeInitializer.java:26`) — therefore throws at `:95` rather than
//!    falling back, **unless** `:92` has already replaced it with the `custom` row's
//!    male model. So the crash is reachable exactly when a female's model id is
//!    `custom` and it has **no** custom skin; [`choose`] answers that case with
//!    [`Refusal::Texture`] carrying [`crate::render::models::Refusal::NoFemaleModel`],
//!    and draws the skinned case.
//! 2. **A custom skin ignores the sex.** `:92` always takes `getMaleModel()` of the
//!    `custom` row, so a female visitor with a custom skin is drawn with the male
//!    player model; only the texture differs (`:139-142`).
//! 3. **A citizen can never have a custom skin on the body.** `:90` and `:139` ask
//!    `getCustomTexture()`, and `CitizenDataView.getCustomTexture()` returns `null`
//!    **always** (`:601-606`). The citizen's custom skin is a *skull* drawn by
//!    `CitizenArmorLayer` on the head (`:88-124`) while the model's own head and hat
//!    are hidden (`CitizenModel.java:45-49`) — the body keeps its ordinary texture.
//!    `VisitorDataView.getCustomTexture()` (`:57-81`) is the only implementation
//!    that answers a location, which is why [`Source::Skin`] is reachable at all.
//!
//! **What this file does not do**: it does not resolve a skin. Turning a UUID into
//! a texture is `DefaultPlayerSkin.getDefaultSkin` (`VisitorDataView.java:65`) and
//! then a session-service fetch (`:68-78`), two calls a wasm mod has no door to —
//! `MANQUANT.md` §1. [`Chosen::source`] says *which* of the two the frame needs so
//! the caller knows whether it has to ask the host at all.

use crate::model_registry::registry::{Refusal, Registry};
use crate::render::models::ModelType;

/// `ModModelTypes.CUSTOM_ID`'s path (`ModModelTypes.java:43`): the row a custom
/// skin wears (`RenderBipedCitizen.java:92`).
pub const CUSTOM_PATH: &str = "custom";

/// Which data view an entity carries, because the two do not answer the same thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two views `RenderBipedCitizen` renders, per `render::entities`
pub enum Viewer {
    /// `CitizenDataView` — `getCustomTexture()` is `null`, always (`:601-606`).
    Citizen,
    /// `VisitorDataView` — `getCustomTexture()` derives a location from the UUID
    /// (`:57-81`).
    Visitor,
}

/// Where a frame's texture comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: `getTextureLocation`'s two branches (`:137-143`)
pub enum Source {
    /// `entity.getTexture()`: the model's own PNG, built by
    /// [`crate::render::models::ModelType::texture`] then
    /// [`crate::model_registry::texture`].
    Model,
    /// `getCustomTexture()`: a player skin, resolved outside this crate.
    Skin,
}

/// The render-time appearance inputs — everything `:82-97` and `:139` read off the
/// entity, and nothing else.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: six inputs, each one Java line
pub struct Look<'a> {
    /// `citizen.getModelType()` (`:82`): the full id, as the sync data holds it.
    pub model_id: &'a str,
    /// `citizen.isFemale()` (`:83`).
    pub female: bool,
    /// Which view the entity has.
    pub viewer: Viewer,
    /// `citizen.getCitizenDataView().getCustomTextureUUID()` — the raw UUID. Not
    /// the texture: the view turns it into one, and only a visitor does.
    pub skin_uuid: Option<&'a str>,
    /// `citizen.isBaby()` (`:95`).
    pub baby: bool,
    /// `citizen.getVehicle() != null` (`:96`).
    pub riding: bool,
    /// `citizen.attackAnim` (`:97`).
    pub attack_time: f32,
}

impl<'a> Look<'a> {
    /// A citizen standing still, wearing `model_id`, in the model's own texture.
    pub const fn wearing(model_id: &'a str, female: bool) -> Look<'a> {
        Look {
            model_id,
            female,
            viewer: Viewer::Citizen,
            skin_uuid: None,
            baby: false,
            riding: false,
            attack_time: 0.0,
        }
    }

    /// [`Look::wearing`] for a visitor, with the UUID its data view may carry.
    pub const fn visiting(model_id: &'a str, female: bool, skin_uuid: Option<&'a str>) -> Look<'a> {
        Look {
            model_id,
            female,
            viewer: Viewer::Visitor,
            skin_uuid,
            baby: false,
            riding: false,
            attack_time: 0.0,
        }
    }
}

/// What one frame asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the six values `setupMainModelFrom` writes
pub struct Chosen {
    /// The row whose models the frame bakes.
    pub model: &'static ModelType,
    /// `model.layer(female)`: the `ModelLayerLocation`'s **location** half. For
    /// [`Source::Skin`] it is the `custom` row's male layer, vanilla's player.
    pub layer: &'static str,
    /// Which texture branch `:139-142` takes.
    pub source: Source,
    /// `model.young = citizen.isBaby()` (`:95`).
    pub young: bool,
    /// `model.riding` (`:96`).
    pub riding: bool,
    /// `model.attackTime` (`:97`).
    pub attack_time: f32,
}

/// `getCustomTexture() != null` (`:90`, `:139`), for both view types.
///
/// The two implementations do not agree and that is the point: a citizen's answer
/// is `null` even with a UUID on its data (`CitizenDataView.java:601-606`), a
/// visitor's is the UUID when it has one (`VisitorDataView.java:59-62`).
pub fn custom_skin(viewer: Viewer, skin_uuid: Option<&str>) -> Option<&str> {
    match (viewer, skin_uuid) {
        (Viewer::Visitor, Some(uuid)) => Some(uuid),
        _ => None,
    }
}

/// `setupMainModelFrom` (`:80-98`) as a value.
///
/// **The order is Java's outcome, not Java's statement order.** `:83` reads the sex,
/// `:90-93` then replaces the model with `custom` when a skin is present — so the
/// override wins over the sex, and it also rescues the one `null` `:83` can produce.
/// Reproducing the outcome therefore means testing the override first: checking the
/// sex first would refuse a frame Java draws.
pub fn choose(registry: &Registry, look: &Look<'_>) -> Result<Chosen, Refusal> {
    let row = registry.get(look.model_id)?;
    match custom_skin(look.viewer, look.skin_uuid) {
        // `:90-93` replaces the model *after* `:83`, so it also replaces the `null`
        // a female on the `custom` row got: this branch never crashes.
        Some(_) => {
            let custom = registry.by_path(CUSTOM_PATH).ok_or_else(|| Refusal::Unknown {
                id: format!("{}:{CUSTOM_PATH}", crate::render::models::NAMESPACE),
            })?;
            Ok(Chosen {
                model: custom,
                // `:92` takes `getMaleModel()`, so the female half is not consulted.
                layer: custom.male_layer,
                source: Source::Skin,
                young: look.baby,
                riding: look.riding,
                attack_time: look.attack_time,
            })
        }
        // `:83` assigns `null` for the one row without a female model, `:84-88`
        // retries the same expression and changes nothing, so the next line
        // (`model.young = …`) throws. Named here, at the line that produces it.
        None => {
            let layer = if look.female {
                row.female_layer
                    .ok_or(Refusal::Texture(
                        crate::render::models::Refusal::NoFemaleModel { model: row.path },
                    ))?
            } else {
                row.male_layer
            };
            Ok(Chosen {
                model: row,
                layer,
                source: Source::Model,
                young: look.baby,
                riding: look.riding,
                attack_time: look.attack_time,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::models::MODEL_TYPES;

    fn registry() -> Registry {
        crate::model_registry::registry::load().registry
    }

    #[test]
    fn a_female_farmer_wears_the_female_layer_and_a_male_the_male_one() {
        let reg = registry();
        let girl = choose(&reg, &Look::wearing("minecolonies:farmer", true)).expect("a row");
        assert_eq!(girl.layer, "minecolonies:female_farmer");
        assert_eq!(girl.model.path, "farmer");
        let boy = choose(&reg, &Look::wearing("minecolonies:farmer", false)).expect("a row");
        assert_eq!(boy.layer, "minecolonies:male_farmer");
        // And the texture branch is the model's own for both (`:143`).
        assert_eq!(girl.source, Source::Model);
        assert_eq!(boy.source, Source::Model);
    }

    #[test]
    fn an_unknown_model_id_is_named_and_not_a_null_dereference() {
        // `:82` has no null test at all; `:83` would throw.
        let reg = registry();
        let err = choose(&reg, &Look::wearing("minecolonies:nonesuch", false))
            .expect_err("no such row");
        assert_eq!(
            err,
            Refusal::Unknown {
                id: "minecolonies:nonesuch".to_owned()
            }
        );
        // And an id with the wrong namespace is refused as such, not as a miss.
        let other = choose(&reg, &Look::wearing("village:baker", false)).expect_err("wrong ns");
        assert!(matches!(other, Refusal::ForeignNamespace { .. }), "{other:?}");
    }

    #[test]
    fn a_female_on_custom_is_the_one_row_that_cannot_be_drawn() {
        // `ModModelTypeInitializer.java:26` passes `null`; `:84-88` retries the same
        // expression, so Java dies here rather than falling back to the male model.
        let reg = registry();
        let err = choose(&reg, &Look::wearing("minecolonies:custom", true)).expect_err("no female");
        assert_eq!(
            err,
            Refusal::Texture(crate::render::models::Refusal::NoFemaleModel { model: "custom" })
        );
        // The male one is the vanilla player, and that works (`:26`).
        let boy = choose(&reg, &Look::wearing("minecolonies:custom", false)).expect("player");
        assert_eq!(boy.layer, "minecraft:player#main");
        assert_eq!(boy.model.path, "custom");
    }

    #[test]
    fn a_female_on_custom_whose_skin_replaces_the_model_is_drawn() {
        // The subtlety of the order: `:83` leaves `null`, `:84-88` changes nothing,
        // and `:92` then assigns the `custom` row's **male** model — so this exact
        // case survives Java, and only the unskinned one throws.
        let reg = registry();
        let chosen = choose(
            &reg,
            &Look::visiting("minecolonies:custom", true, Some("0e4a1a0c")),
        )
        .expect("a skin replaces the missing model");
        assert_eq!(chosen.layer, "minecraft:player#main");
        assert_eq!(chosen.source, Source::Skin);
    }

    #[test]
    fn exactly_one_of_the_forty_two_rows_refuses_a_female() {
        let reg = registry();
        let refused: Vec<&str> = MODEL_TYPES
            .iter()
            .filter(|row| {
                choose(&reg, &Look::wearing(&row.id(), true)).is_err()
            })
            .map(|row| row.path)
            .collect();
        assert_eq!(refused, vec!["custom"]);
        assert_eq!(MODEL_TYPES.len(), 42);
    }

    #[test]
    fn a_visitor_with_a_custom_skin_wears_the_player_model_in_both_sexes() {
        // `:92` takes `getMaleModel()` unconditionally, so the female *model* is not
        // used even for a female visitor — the skin replaces it.
        let reg = registry();
        let girl = choose(
            &reg,
            &Look::visiting("minecolonies:farmer", true, Some("0e4a1a0c-0000-0000-0000-000000000000")),
        )
        .expect("a row");
        assert_eq!(girl.model.path, "custom");
        assert_eq!(girl.layer, "minecraft:player#main");
        assert_eq!(girl.source, Source::Skin);
        let boy = choose(
            &reg,
            &Look::visiting("minecolonies:farmer", false, Some("0e4a1a0c-0000-0000-0000-000000000000")),
        )
        .expect("a row");
        assert_eq!(boy.layer, "minecraft:player#main");
        assert_eq!(boy.source, Source::Skin);
    }

    #[test]
    fn a_citizen_never_has_a_custom_skin_on_its_body() {
        // `CitizenDataView.getCustomTexture()` is `null` (`:601-606`), so the UUID a
        // citizen does carry never reaches `:90` or `:139`.
        let reg = registry();
        let mut look = Look::wearing("minecolonies:baker", false);
        look.skin_uuid = Some("0e4a1a0c-0000-0000-0000-000000000000");
        assert_eq!(custom_skin(look.viewer, look.skin_uuid), None);
        let chosen = choose(&reg, &look).expect("the model's own texture");
        assert_eq!(chosen.source, Source::Model);
        assert_eq!(chosen.model.path, "baker");
        assert_eq!(chosen.layer, "minecolonies:male_baker");
    }

    #[test]
    fn a_visitor_without_a_uuid_keeps_the_model_texture() {
        // `VisitorDataView.java:59-62`: no UUID, `null`.
        assert_eq!(custom_skin(Viewer::Visitor, None), None);
        let reg = registry();
        let chosen = choose(&reg, &Look::visiting("minecolonies:cook", false, None)).expect("row");
        assert_eq!(chosen.source, Source::Model);
        assert_eq!(chosen.layer, "minecolonies:male_cook");
    }

    #[test]
    fn the_three_poses_are_copied_as_java_writes_them() {
        // `:95-97`: young, riding, attackTime — copied, never computed here.
        let reg = registry();
        let mut look = Look::wearing("minecolonies:miner", false);
        look.baby = true;
        look.riding = true;
        look.attack_time = 0.5;
        let chosen = choose(&reg, &look).expect("a row");
        assert!(chosen.young);
        assert!(chosen.riding);
        assert!((chosen.attack_time - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn a_baby_wears_the_child_model_because_the_id_says_so_not_the_pose() {
        // `isBaby` only sets `young` (`:95`); the mesh comes from the model id, which
        // `CitizenJobHandler.java:50-56` wrote as `child`.
        let reg = registry();
        let mut look = Look::wearing("minecolonies:child", false);
        look.baby = true;
        let chosen = choose(&reg, &look).expect("a row");
        assert_eq!(chosen.model.path, "child");
        assert!(chosen.young);
        // A baby still wearing its job's id keeps that id: `young` does not swap a
        // mesh, and Java has no such rule.
        let mut employed = Look::wearing("minecolonies:baker", true);
        employed.baby = true;
        assert_eq!(
            choose(&reg, &employed).expect("a row").model.path,
            "baker"
        );
    }

    #[test]
    fn the_texture_branch_is_the_one_get_texture_location_takes() {
        // `:137-143`: a custom texture wins over the model's, and only then.
        let reg = registry();
        let plain = choose(&reg, &Look::wearing("minecolonies:teacher", true)).expect("a row");
        assert_eq!(plain.source, Source::Model);
        let skinned = choose(
            &reg,
            &Look::visiting("minecolonies:teacher", true, Some("id")),
        )
        .expect("a row");
        assert_eq!(skinned.source, Source::Skin);
        assert_ne!(skinned.model.path, plain.model.path);
    }

    #[test]
    fn every_job_of_the_port_chooses_a_model_for_both_sexes() {
        // The join that matters: `citizen_handlers::job` writes the id, this reads it.
        // `custom` is never written by a job, so no job can hit the female refusal.
        let reg = registry();
        for job in crate::jobs::Job::ALL {
            let id = crate::citizen_handlers::job::job_model(*job);
            for female in [false, true] {
                let chosen = choose(&reg, &Look::wearing(id, female))
                    .unwrap_or_else(|err| panic!("{} ({female}): {}", job.path(), err.reason()));
                assert!(chosen.layer.starts_with("minecolonies:"), "{}", chosen.layer);
            }
        }
    }

    #[test]
    fn every_home_level_of_an_unemployed_citizen_chooses() {
        let reg = registry();
        for level in [None, Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(9)] {
            let id = crate::citizen_handlers::job::model(false, None, level);
            let chosen = choose(&reg, &Look::wearing(id, false)).expect("a row");
            assert_eq!(chosen.source, Source::Model);
        }
    }
}
