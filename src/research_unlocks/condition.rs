//! La condition de butin `minecolonies:research_unlocked`, portée avec sa règle
//! d'arrêt.
//!
//! Java reference: `api/loot/ResearchUnlocked.java` (140 lignes) et, pour le genre
//! qu'elle déclare, `api/loot/ModLootConditions.java:23-26` et `:47-54`.
//!
//! # Ce qu'elle lit, et dans quel ordre
//!
//! `test(LootContext)` (`:80-86`) essaie **trois sources dans cet ordre** et s'arrête
//! à la première qui répond :
//!
//! | Rang | Paramètre vanilla | Java | Ce que ça donne ici |
//! | --- | --- | --- | --- |
//! | 1 | `KILLER_ENTITY` | `:82`, lu par `:88-93` | le tueur, s'il est un citoyen |
//! | 2 | `THIS_ENTITY` | `:83`, même méthode | l'entité qui meurt, si c'en est un |
//! | 3 | `ORIGIN` | `:84`, lu par `:95-100` | la colonie qui possède ce bloc |
//!
//! **Le chaînage est `Optional.or`, pas `||`** (`:82-85`), et c'est la règle que ce
//! module existe pour porter : `or` ne passe à la source suivante que si la
//! précédente a rendu *rien*. Une réponse **fausse** est une réponse — elle arrête
//! la chaîne. Un citoyen tueur dont la colonie n'a pas la recherche fait donc
//! échouer la condition même si le bloc est dans une colonie qui l'a. [`Decision`]
//! garde la trace de cet arrêt, parce que c'est la seule façon de le tester.
//!
//! **Un citoyen, pas une entité.** `:91` filtre par `instanceof AbstractEntityCitizen`
//! et jette tout le reste ; `VisitorCitizen extends AbstractEntityCitizen`
//! (`core/entity/visitor/VisitorCitizen.java:71`) en est un aussi, et son
//! `getColonyOrRegister` rend `null` tant qu'il n'est pas enregistré — un cas
//! « pas de colonie » que le test `a_citizen_with_no_colony_is_not_an_answer` pin.
//!
//! **`getColonyOrRegister` écrit.** `CitizenColonyHandler.java:184-193` enregistre
//! le citoyen auprès de sa colonie quand `colony == null` et qu'on n'est pas côté
//! client : une *condition de butin* peut donc provoquer une inscription. La lecture
//! sans effet de bord est `getColony()` (`:195-201`), que cette condition n'appelle
//! pas. Le port ne peut pas reproduire l'écriture (rien à enregistrer, cf.
//! `MANQUANT.md` §3) et le dit plutôt que de la simuler.
//!
//! **Pas de dimension, pas de position.** `:99` passe par `lootContext.getLevel()`,
//! que Java a toujours. Le SDK, non : `LootContext.place` est `None` dans les
//! tableaux que roule le moteur d'objets (`horizon-world/src/loot.rs:150-157`), donc
//! `ORIGIN` peut exister sans dimension. Le port refuse alors la source
//! ([`Step::NoDimension`]) au lieu de deviner un monde.
//!
//! # Les deux bornes, et le piège de `Double.MIN_VALUE`
//!
//! `:46` écrit `effect(id, Double.MIN_VALUE)`, `:57` `(…, MAX_VALUE)`, et `:106`
//! compare `s >= min && s < max`. `Double.MIN_VALUE` n'est **pas** le plus petit
//! double : c'est le plus petit double **strictement positif**, 4.9e-324
//! (`Double.java`, et [`MIN_DEFAULT`] le calcule au lieu de le retaper). Le
//! constructeur à un argument demande donc une force **strictement positive**, ce
//! qui est exactement « la recherche est déverrouillée » — et une force réellement
//! nulle (`fleeingspeedaddition` niveau 1 vaut 0.0, cf. `crate::research::Effects`)
//! échoue, comme un effet absent (`ResearchEffectManager.java:28`). `min` est
//! inclusif, `max` exclusif : une borne haute égale à la force ne passe pas.
//!
//! # Ce que la sérialisation ne dit pas
//!
//! `:116-127` n'écrit `minStrength` et `maxStrength` que s'ils diffèrent de leur
//! défaut, et écrit `id` **toujours**. `:134-136` relit avec les mêmes défauts, donc
//! l'aller-retour conserve la condition. Ce que Java accepte en plus et que ce port
//! refuse, nommément : un `id` absent ou vide (Java construit `minecraft:`, qui
//! n'égale aucun effet, et la condition ne peut plus jamais être vraie — la panne
//! silencieuse que [`Refusal::NoId`] rend visible), un `id` qui n'est pas une chaîne
//! (Gson le convertit en texte), et une borne non finie (`1e999` devient `Infinity`
//! chez Gson).

use mod_api::serde_json::{Map, Number, Value};

use super::colonies::Colonies;

/// L'identifiant du genre de condition, tel que les tableaux de butin l'écrivent :
/// `new ResourceLocation(MOD_ID, "research_unlocked")` (`ModLootConditions.java:26`).
pub const KIND: &str = "minecolonies:research_unlocked";

/// Le registre vanilla où le genre est déclaré :
/// `DeferredRegister.create(Registries.LOOT_CONDITION_TYPE, MOD_ID)`
/// (`ModLootConditions.java:23`).
pub const REGISTRY: &str = "minecraft:loot_condition_type";

/// Le premier argument du `DeferredRegister.create` de `:23`.
pub const OWNER: &str = "minecolonies";

/// `Double.MIN_VALUE` (`ResearchUnlocked.java:46`, `:57`, `:135`) : le plus petit
/// double **positif**, 2⁻¹⁰⁷⁴ = 4.9e-324. Écrit par `from_bits(1)` et non retapé :
/// c'est la seule façon d'être sûr que ce n'est pas `-MAX` ni
/// `f64::MIN_POSITIVE`.
pub const MIN_DEFAULT: f64 = f64::from_bits(1);

/// `Double.MAX_VALUE` (`:57`, `:136`).
pub const MAX_DEFAULT: f64 = f64::MAX;

/// La clé du champ qui nomme l'effet (`:116`, `:134`).
pub const FIELD_ID: &str = "id";
/// La clé de la borne basse (`:120`, `:135`).
pub const FIELD_MIN: &str = "minStrength";
/// La clé de la borne haute (`:124`, `:136`).
pub const FIELD_MAX: &str = "maxStrength";

/// Une condition de butin : un effet, et l'intervalle de force qui la satisfait.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    /// L'identifiant **plein** de l'effet, `minecolonies:effects/<nom>`
    /// (`ResearchConstants.java:170` pour le seul que les données livrées nomment).
    pub id: String,
    /// La borne basse, **inclusive** (`:106`).
    pub min: f64,
    /// La borne haute, **exclusive** (`:106`).
    pub max: f64,
}

impl Condition {
    /// `effect(id)` (`:44-47`) : `min = Double.MIN_VALUE`, donc « strictement
    /// positive ».
    pub fn effect(id: impl Into<String>) -> Condition {
        Condition::at_least(id, MIN_DEFAULT)
    }

    /// `effect(id, strength)` (`:55-58`).
    pub fn at_least(id: impl Into<String>, strength: f64) -> Condition {
        Condition::between(id, strength, MAX_DEFAULT)
    }

    /// `effect(id, min, max)` (`:67-70`). Aucune validation : une plage vide
    /// (`min > max`) est légale et ne vaut jamais, comme en Java.
    pub fn between(id: impl Into<String>, min: f64, max: f64) -> Condition {
        Condition { id: id.into(), min, max }
    }

    /// `s >= this.minStrength && s < this.maxStrength` (`:106`). Une force `NaN` ne
    /// passe aucune des deux comparaisons, en Rust comme en Java.
    pub fn admits(&self, strength: f64) -> bool {
        strength >= self.min && strength < self.max
    }

    /// Le désérialiseur (`:129-138`), avec deux refus nommés que Java préfère
    /// silencieux : un `id` qu'aucun effet ne portera jamais, et une borne qui n'est
    /// pas un nombre fini.
    pub fn read(json: &Value) -> Result<Condition, Refusal> {
        if !json.is_object() {
            return Err(Refusal::NotAnObject);
        }
        let id = match json.get(FIELD_ID) {
            // `getAsString(json, "id", "")` (`:134`) : absent et vide sont le même
            // cas, et Java en fait `minecraft:`.
            None => return Err(Refusal::NoId),
            Some(Value::String(text)) => full_id(text)?,
            Some(other) => {
                return Err(Refusal::IdNotAString {
                    found: name_of(other),
                });
            }
        };
        Ok(Condition {
            id,
            min: bound(json, FIELD_MIN, MIN_DEFAULT)?,
            max: bound(json, FIELD_MAX, MAX_DEFAULT)?,
        })
    }

    /// Le sérialiseur (`:109-127`) : `id` toujours, les bornes seulement si elles
    /// diffèrent de leur défaut.
    pub fn json(&self) -> Value {
        let mut object = Map::new();
        object.insert(FIELD_ID.to_string(), Value::String(self.id.clone()));
        if self.min != MIN_DEFAULT {
            object.insert(FIELD_MIN.to_string(), number(self.min));
        }
        if self.max != MAX_DEFAULT {
            object.insert(FIELD_MAX.to_string(), number(self.max));
        }
        Value::Object(object)
    }

    /// `test(LootContext)` (`:80-86`) : les trois sources, dans l'ordre, et l'arrêt
    /// à la première qui répond.
    pub fn evaluate(&self, parameters: &Parameters<'_>, colonies: &dyn Colonies) -> Decision {
        let mut steps = [Step::NotConsulted; 3];
        for (index, branch) in Branch::ALL.into_iter().enumerate() {
            let step = self.ask(branch, parameters, colonies);
            steps[index] = step;
            if step.answered() {
                return Decision {
                    value: step == Step::Holds,
                    steps,
                };
            }
        }
        Decision { value: false, steps }
    }

    /// Une source, une réponse. Les trois branches de `:82-84`.
    fn ask(&self, branch: Branch, parameters: &Parameters<'_>, colonies: &dyn Colonies) -> Step {
        match branch {
            Branch::Killer => self.by_subject(parameters.killer, colonies),
            Branch::This => self.by_subject(parameters.this, colonies),
            Branch::Origin => self.by_origin(parameters, colonies),
        }
    }

    /// `:88-93` : `Optional.ofNullable(entity)`, `instanceof`, `getColonyOrRegister`,
    /// puis la force.
    fn by_subject(&self, subject: Option<Subject<'_>>, colonies: &dyn Colonies) -> Step {
        let Some(subject) = subject else {
            return Step::Absent;
        };
        if !subject.is_citizen() {
            return Step::NotACitizen;
        }
        // `getColonyOrRegister()` rend `null` pour un citoyen que sa colonie ne
        // connaît pas encore (`CitizenColonyHandler.java:186-192`), et le SDK ne
        // porte aucun id de colonie sur une entité : `None` couvre les deux.
        let Some(colony) = subject.colony else {
            return Step::NoColony;
        };
        match colonies.strength_of(colony, &self.id) {
            None => Step::NoColony,
            Some(strength) if self.admits(strength) => Step::Holds,
            Some(_) => Step::Fails,
        }
    }

    /// `:95-100` : `Vec3` → `BlockPos::containing` → `getIColony(level, pos)`.
    fn by_origin(&self, parameters: &Parameters<'_>, colonies: &dyn Colonies) -> Step {
        let Some(origin) = parameters.origin else {
            return Step::Absent;
        };
        let Some(dimension) = parameters.dimension else {
            return Step::NoDimension;
        };
        match colonies.strength_at(dimension, block_of(origin), &self.id) {
            None => Step::NoColony,
            Some(strength) if self.admits(strength) => Step::Holds,
            Some(_) => Step::Fails,
        }
    }
}

/// Les trois paramètres de `LootContext` que la condition lit, et rien d'autre.
///
/// `dimension` est le `getLevel()` de Java, que `LootContextParams.ORIGIN` n'emporte
/// pas : le SDK le porte à côté (`LootPlace.level.dimension`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parameters<'a> {
    /// Le monde du roulé, quand le contexte le nomme.
    pub dimension: Option<&'a str>,
    /// `KILLER_ENTITY`.
    pub killer: Option<Subject<'a>>,
    /// `THIS_ENTITY`.
    pub this: Option<Subject<'a>>,
    /// `ORIGIN`, en coordonnées de monde.
    pub origin: Option<[f64; 3]>,
}

impl<'a> Parameters<'a> {
    /// Ce qu'un contexte de butin du SDK apporte — et ce qu'il **n'apporte pas**.
    ///
    /// Les trois paramètres se lisent sans ambiguïté :
    /// `ctx.damage.source` est `damageSource.getEntity()`, c'est-à-dire
    /// `KILLER_ENTITY` (`horizon-world/src/loot.rs:402-404` : « `getEntity`: the
    /// attacker »), `ctx.entity` est `THIS_ENTITY` (`:143-145`), et
    /// `ctx.place.origin` est `ORIGIN` (`:171-173`). `ctx.player` n'est **pas**
    /// `KILLER_ENTITY` mais `LAST_DAMAGE_PLAYER` (`:415-419`), que cette condition
    /// ne lit jamais.
    ///
    /// Ce qu'il n'apporte pas : **aucun id de colonie**. `LootEntity` est un
    /// instantané de faits (`world/snapshots.rs:145-173` : genre, vivant, en feu,
    /// équipement) et ne porte pas la donnée que lit `:92`, donc [`Subject::colony`]
    /// reste `None` et la branche citoyen d'un tueur ne peut pas répondre par ce
    /// chemin. [`Parameters::with_colony`] est l'entrée qui rétablit la règle le jour
    /// où un id de colonie existe ; `MANQUANT.md` §2 dit ce que ça coûte aujourd'hui.
    pub fn of(ctx: &'a mod_api::LootContext) -> Parameters<'a> {
        Parameters::with_colony(ctx, &|_| None)
    }

    /// La même chose, avec la question que Java pose à l'entité vivante
    /// (`getColonyOrRegister`, `:92`) fournie par l'appelant.
    pub fn with_colony(
        ctx: &'a mod_api::LootContext,
        colony_of: &dyn Fn(&mod_api::LootEntity) -> Option<i32>,
    ) -> Parameters<'a> {
        Parameters {
            dimension: ctx
                .place
                .as_ref()
                .and_then(|place| place.level.as_ref())
                .map(|level| level.dimension.as_str()),
            killer: ctx
                .damage
                .as_ref()
                .and_then(|damage| damage.source.as_ref())
                .map(|entity| Subject::of_snapshot(entity, colony_of)),
            this: ctx
                .entity
                .as_ref()
                .map(|entity| Subject::of_snapshot(entity, colony_of)),
            origin: ctx.place.as_ref().and_then(|place| place.origin),
        }
    }
}

/// Une entité réduite aux deux faits que la condition lui demande : son genre, et
/// la colonie que `getColonyOrRegister()` aurait rendue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subject<'a> {
    /// L'identifiant du genre d'entité, `minecolonies:citizen` par exemple.
    pub kind: &'a str,
    /// L'id de la colonie du citoyen, `None` pour Java's `null` — que ce soit
    /// « pas de colonie », « pas encore enregistré » ou « cet instantané ne le
    /// porte pas ».
    pub colony: Option<i32>,
}

impl<'a> Subject<'a> {
    /// `new AbstractEntityCitizen` est le genre `minecolonies:citizen`
    /// (`EntityInitializer.java:72`) et `minecolonies:visitor`
    /// (`:87`, `VisitorCitizen extends AbstractEntityCitizen`,
    /// `VisitorCitizen.java:71`).
    pub const CITIZENS: [&'static str; 2] = ["minecolonies:citizen", "minecolonies:visitor"];

    /// Les deux faits que Java demanderait à l'objet vivant.
    pub fn of(kind: &'a str, colony: Option<i32>) -> Subject<'a> {
        Subject { kind, colony }
    }

    /// Le même, depuis l'instantané du SDK : le genre en vient, la colonie de la
    /// question de l'appelant.
    fn of_snapshot(
        entity: &'a mod_api::LootEntity,
        colony_of: &dyn Fn(&mod_api::LootEntity) -> Option<i32>,
    ) -> Subject<'a> {
        Subject::of(entity.kind.as_str(), colony_of(entity))
    }

    /// `e instanceof AbstractEntityCitizen` (`:91`).
    pub fn is_citizen(&self) -> bool {
        Subject::CITIZENS
            .iter()
            .any(|citizen| *citizen == self.kind)
    }
}

/// Quelle des trois sources de `:82-84`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three parameters Java tries, in its order
pub enum Branch {
    /// `LootContextParams.KILLER_ENTITY` (`:82`).
    Killer,
    /// `LootContextParams.THIS_ENTITY` (`:83`).
    This,
    /// `LootContextParams.ORIGIN` (`:84`).
    Origin,
}

impl Branch {
    /// Java's order.
    pub const ALL: [Branch; 3] = [Branch::Killer, Branch::This, Branch::Origin];

    pub fn name(self) -> &'static str {
        match self {
            Branch::Killer => "killer",
            Branch::This => "this",
            Branch::Origin => "origin",
        }
    }

    /// `LootContextParams`'s field name, for a log line.
    pub fn parameter(self) -> &'static str {
        match self {
            Branch::Killer => "KILLER_ENTITY",
            Branch::This => "THIS_ENTITY",
            Branch::Origin => "ORIGIN",
        }
    }
}

/// Ce qu'une source a répondu, ou pourquoi elle n'a rien répondu.
///
/// Java n'a que `Optional<Boolean>` : `Holds` et `Fails` sont « présent », les
/// cinq autres sont « vide ». Le port garde lesquels, parce que « vide » a cinq
/// causes différentes et qu'une seule est un défaut des données.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the seven outcomes one source can have
pub enum Step {
    /// La chaîne s'est arrêtée avant cette source (`Optional.or` n'évalue pas).
    NotConsulted,
    /// Le paramètre n'était pas dans le contexte (`ofNullable(null)`).
    Absent,
    /// Le paramètre est une entité, mais pas un citoyen (`:91`).
    NotACitizen,
    /// Pas de colonie à interroger : citoyen non enregistré, position hors de
    /// toute claim, ou id de colonie inconnu (`:92`, `:99`).
    NoColony,
    /// L'origine est là mais le monde ne l'est pas — le cas du SDK, pas de Java.
    NoDimension,
    /// La force satisfait l'intervalle (`:106`).
    Holds,
    /// La force existe et ne le satisfait pas : **une réponse**, qui arrête la
    /// chaîne.
    Fails,
}

impl Step {
    /// `Holds` et `Fails` sont les deux seules réponses ; le reste est du silence.
    pub fn answered(self) -> bool {
        matches!(self, Step::Holds | Step::Fails)
    }

    pub fn name(self) -> &'static str {
        match self {
            Step::NotConsulted => "minecolonies:research-unlocks/not-consulted",
            Step::Absent => "minecolonies:research-unlocks/absent",
            Step::NotACitizen => "minecolonies:research-unlocks/not-a-citizen",
            Step::NoColony => "minecolonies:research-unlocks/no-colony",
            Step::NoDimension => "minecolonies:research-unlocks/no-dimension",
            Step::Holds => "minecolonies:research-unlocks/holds",
            Step::Fails => "minecolonies:research-unlocks/fails",
        }
    }
}

/// Le résultat d'une évaluation : le booléen que Java rend, et la trace de la
/// chaîne qui l'a produit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    /// `test(LootContext)`'s `boolean` (`:80-86`).
    value: bool,
    steps: [Step; 3],
}

impl Decision {
    pub fn value(&self) -> bool {
        self.value
    }

    /// La source qui a répondu, s'il y en a une.
    pub fn by(&self) -> Option<Branch> {
        Branch::ALL
            .into_iter()
            .find(|branch| self.steps[index_of(*branch)].answered())
    }

    /// Ce qu'une source a répondu.
    pub fn step(&self, branch: Branch) -> Step {
        self.steps[index_of(branch)]
    }

    /// Les trois sources et leur réponse, dans l'ordre de Java.
    pub fn trail(&self) -> impl Iterator<Item = (Branch, Step)> + '_ {
        Branch::ALL
            .into_iter()
            .map(move |branch| (branch, self.steps[index_of(branch)]))
    }
}

fn index_of(branch: Branch) -> usize {
    match branch {
        Branch::Killer => 0,
        Branch::This => 1,
        Branch::Origin => 2,
    }
}

/// Pourquoi une condition n'a pas pu être lue.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// Pas un objet JSON : la forme de la condition elle-même.
    NotAnObject,
    /// Pas de champ `id`, ou un `id` vide. Java les réduit tous deux à
    /// `minecraft:` (`:134`), qui n'égale aucun effet : la condition serait
    /// toujours fausse, sans un mot.
    NoId,
    /// `id` n'est pas une chaîne : Java le convertit par `getAsString` (`:134`).
    IdNotAString { found: &'static str },
    /// `id` n'est pas un `ns:path` : pas de chemin, ou un second `:`.
    NotAResourceLocation { text: String },
    /// Une borne qui n'est pas un nombre JSON (`getAsDouble`, `:135-136`, lève).
    BoundNotANumber { field: &'static str },
    /// Une borne infinie ou `NaN`. Java accepte `1e999` (Gson en fait `Infinity`) ;
    /// le port refuse, parce qu'une borne non finie est une donnée fausse et pas une
    /// intention.
    BoundNotFinite { field: &'static str, found: f64 },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NotAnObject => "minecolonies:research-unlocks/not-an-object",
            Refusal::NoId => "minecolonies:research-unlocks/no-id",
            Refusal::IdNotAString { .. } => "minecolonies:research-unlocks/id-not-a-string",
            Refusal::NotAResourceLocation { .. } => {
                "minecolonies:research-unlocks/not-a-resource-location"
            }
            Refusal::BoundNotANumber { .. } => "minecolonies:research-unlocks/bound-not-a-number",
            Refusal::BoundNotFinite { .. } => "minecolonies:research-unlocks/bound-not-finite",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NotAnObject => formatter.write_str(self.name()),
            Refusal::NoId => formatter.write_str(self.name()),
            Refusal::IdNotAString { found } => {
                write!(formatter, "{}: {found}", self.name())
            }
            Refusal::NotAResourceLocation { text } => {
                write!(formatter, "{}: {text}", self.name())
            }
            Refusal::BoundNotANumber { field } => {
                write!(formatter, "{}: {field}", self.name())
            }
            Refusal::BoundNotFinite { field, found } => {
                write!(formatter, "{}: {field} = {found}", self.name())
            }
        }
    }
}

/// `new ResourceLocation(text)` (`:134`), réduit aux valeurs qu'un effet peut
/// porter : le namespace vanilla par défaut, et un chemin non vide.
fn full_id(text: &str) -> Result<String, Refusal> {
    if text.is_empty() {
        return Err(Refusal::NoId);
    }
    let (namespace, path) = match text.split_once(':') {
        Some((namespace, path)) => (namespace, path),
        None => ("minecraft", text),
    };
    if namespace.is_empty() || path.is_empty() || path.contains(':') {
        return Err(Refusal::NotAResourceLocation {
            text: text.to_string(),
        });
    }
    Ok(format!("{namespace}:{path}"))
}

/// `GsonHelper.getAsDouble(json, field, fallback)` (`:135-136`).
fn bound(json: &Value, field: &'static str, fallback: f64) -> Result<f64, Refusal> {
    let Some(value) = json.get(field) else {
        return Ok(fallback);
    };
    let Some(number) = value.as_f64() else {
        return Err(Refusal::BoundNotANumber { field });
    };
    if !number.is_finite() {
        return Err(Refusal::BoundNotFinite { field, found: number });
    }
    Ok(number)
}

/// `BlockPos::containing(double, double, double)` (`:98`) : `Mth.floor` par
/// coordonnée, qui sature à `Integer.MAX_VALUE` / `MIN_VALUE` comme un transtypage
/// Java (JLS 5.1.3) — et comme `as i32` en Rust.
pub fn block_of(origin: [f64; 3]) -> [i32; 3] {
    [origin[0].floor() as i32, origin[1].floor() as i32, origin[2].floor() as i32]
}

fn number(value: f64) -> Value {
    match Number::from_f64(value) {
        Some(number) => Value::Number(number),
        // Inatteignable : toute `Condition` est construite sur des bornes finies,
        // `read` refusant les autres et les trois constructeurs prenant des `f64`
        // que l'appelant contrôle.
        None => Value::Null,
    }
}

fn name_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::Effects;
    use std::collections::BTreeMap;

    const TREASURE: &str = "minecolonies:effects/fishingtreasure";

    /// A stand-in for [`Colonies`]: one effect strength per colony, and one colony
    /// per chunk.
    struct World {
        effects: BTreeMap<i32, Effects>,
        owner: BTreeMap<(String, [i32; 3]), i32>,
    }

    impl World {
        fn new() -> World {
            World {
                effects: BTreeMap::new(),
                owner: BTreeMap::new(),
            }
        }

        fn holds(mut self, colony: i32, effect: &str, strength: f64) -> World {
            self.effects.entry(colony).or_default().apply(effect, strength);
            self
        }

        fn owns(mut self, dimension: &str, at: [i32; 3], colony: i32) -> World {
            self.owner.insert((dimension.to_string(), at), colony);
            self
        }
    }

    impl Colonies for World {
        fn strength_at(&self, dimension: &str, at: [i32; 3], effect: &str) -> Option<f64> {
            let colony = self
                .owner
                .get(&(dimension.to_string(), at))
                .copied()?;
            let key = effect.strip_prefix("minecolonies:effects/").unwrap_or(effect);
            Some(self.effects.get(&colony).map(|e| e.strength(key)).unwrap_or(0.0))
        }

        fn strength_of(&self, colony: i32, effect: &str) -> Option<f64> {
            let key = effect.strip_prefix("minecolonies:effects/").unwrap_or(effect);
            Some(self.effects.get(&colony).map(|e| e.strength(key)).unwrap_or(0.0))
        }
    }

    fn json(text: &str) -> Value {
        mod_api::serde_json::from_str(text).expect("a literal in a test is valid JSON")
    }

    const NOWHERE: &str = "minecraft:overworld";

    /// `Double.MIN_VALUE` est le plus petit double **positif**, pas le plus petit :
    /// 4.9e-324, sous `f64::MIN_POSITIVE` (2.2e-308) de trois cents ordres de
    /// grandeur.
    #[test]
    fn the_java_minimum_is_the_smallest_positive_double() {
        assert!(MIN_DEFAULT > 0.0);
        assert_eq!(MIN_DEFAULT, 4.9e-324);
        assert!(MIN_DEFAULT < f64::MIN_POSITIVE);
        assert_ne!(MIN_DEFAULT, f64::MIN_POSITIVE, "not the one with the similar name");
        assert_eq!(MIN_DEFAULT.to_bits(), 1);
        assert_eq!(MAX_DEFAULT, f64::MAX);
    }

    /// Le constructeur à un argument demande une force **strictement positive** :
    /// 0.0 et le négatif échouent, 1.0 passe.
    #[test]
    fn the_default_condition_needs_a_positive_strength() {
        let condition = Condition::effect(TREASURE);
        assert!(!condition.admits(0.0), "an unlocked-true effect is 1.0, not 0");
        assert!(!condition.admits(-1.0));
        assert!(condition.admits(1.0));
        assert!(condition.admits(MIN_DEFAULT), "the bound itself is inclusive");
    }

    /// `min` inclusif, `max` exclusif (`:106`) : 2.0 satisfait `[2, 3)`, 3.0 non.
    #[test]
    fn min_is_inclusive_and_max_is_exclusive() {
        let condition = Condition::between(TREASURE, 2.0, 3.0);
        assert!(!condition.admits(1.999));
        assert!(condition.admits(2.0));
        assert!(condition.admits(2.999));
        assert!(!condition.admits(3.0));
    }

    /// Une plage vide est légale et ne vaut jamais — Java ne valide pas non plus.
    #[test]
    fn an_empty_range_never_holds() {
        let condition = Condition::between(TREASURE, 3.0, 2.0);
        assert!(!condition.admits(2.5));
        assert!(!condition.admits(3.0));
    }

    /// `NaN` ne satisfait aucune comparaison, des deux côtés de la frontière.
    #[test]
    fn a_nan_strength_holds_nothing() {
        assert!(!Condition::effect(TREASURE).admits(f64::NAN));
        assert!(!Condition::between(TREASURE, 0.0, 1.0).admits(f64::NAN));
    }

    /// Les trois constructeurs sont les trois surcharges de `:44-70`.
    #[test]
    fn the_builders_are_the_three_java_overloads() {
        assert_eq!(Condition::effect(TREASURE).max, MAX_DEFAULT);
        assert_eq!(Condition::effect(TREASURE).min, MIN_DEFAULT);
        assert_eq!(Condition::at_least(TREASURE, 2.5).min, 2.5);
        assert_eq!(Condition::at_least(TREASURE, 2.5).max, MAX_DEFAULT);
        let between = Condition::between(TREASURE, 1.0, 2.0);
        assert_eq!((between.min, between.max), (1.0, 2.0));
    }

    /// Un `id` seul suffit : les deux bornes prennent leur défaut (`:135-136`).
    #[test]
    fn reading_takes_the_three_fields_with_their_defaults() {
        let read = Condition::read(&json(r#"{"id": "minecolonies:effects/fishingtreasure"}"#))
            .expect("an id alone is a whole condition");
        assert_eq!(read, Condition::effect(TREASURE));
        let full = Condition::read(&json(
            r#"{"id": "minecolonies:effects/air", "minStrength": 2.0, "maxStrength": 4.0}"#,
        ))
        .expect("three fields read");
        assert_eq!(full, Condition::between("minecolonies:effects/air", 2.0, 4.0));
    }

    /// Un `id` absent et un `id` vide sont le même refus, parce que Java en fait le
    /// même `minecraft:` (`:134`) — une condition qui ne peut plus être vraie.
    #[test]
    fn a_missing_or_empty_id_is_refused() {
        assert_eq!(Condition::read(&json("{}")), Err(Refusal::NoId));
        assert_eq!(
            Condition::read(&json(r#"{"id": ""}"#)),
            Err(Refusal::NoId)
        );
        assert_eq!(Refusal::NoId.name(), "minecolonies:research-unlocks/no-id");
    }

    /// Un `id` numérique est refusé ; Java le convertirait en texte (`:134`).
    #[test]
    fn a_non_string_id_is_refused() {
        assert_eq!(
            Condition::read(&json(r#"{"id": 5}"#)),
            Err(Refusal::IdNotAString { found: "number" })
        );
        assert_eq!(
            Condition::read(&json(r#"{"id": true}"#)),
            Err(Refusal::IdNotAString { found: "boolean" })
        );
    }

    /// Un identifiant mal formé est refusé avec son texte, pas réduit en silence.
    #[test]
    fn a_bad_resource_location_is_refused() {
        assert_eq!(
            Condition::read(&json(r#"{"id": "a:b:c"}"#)),
            Err(Refusal::NotAResourceLocation { text: "a:b:c".into() })
        );
        assert_eq!(
            Condition::read(&json(r#"{"id": ":x"}"#)),
            Err(Refusal::NotAResourceLocation { text: ":x".into() })
        );
    }

    /// Un nom nu prend le namespace vanilla, comme `new ResourceLocation(text)`.
    #[test]
    fn a_bare_name_takes_the_vanilla_namespace() {
        let read = Condition::read(&json(r#"{"id": "global"}"#)).expect("a bare name is legal");
        assert_eq!(read.id, "minecraft:global");
    }

    /// Une borne qui n'est pas un nombre JSON est refusée, comme `getAsDouble`.
    #[test]
    fn a_bound_that_is_not_a_number_is_refused() {
        assert_eq!(
            Condition::read(&json(r#"{"id": "a:b", "minStrength": "1"}"#)),
            Err(Refusal::BoundNotANumber { field: FIELD_MIN })
        );
        assert_eq!(
            Condition::read(&json(r#"{"id": "a:b", "maxStrength": true}"#)),
            Err(Refusal::BoundNotANumber { field: FIELD_MAX })
        );
    }

    /// Une condition qui n'est pas un objet n'est pas une condition.
    #[test]
    fn a_condition_that_is_not_an_object_is_refused() {
        assert_eq!(Condition::read(&json("[]")), Err(Refusal::NotAnObject));
        assert_eq!(Condition::read(&json("true")), Err(Refusal::NotAnObject));
    }

    /// Le sérialiseur n'écrit que ce qui diffère du défaut, et l'aller-retour rend
    /// la même condition (`:116-137`).
    #[test]
    fn the_serializer_omits_defaults_and_round_trips() {
        let plain = Condition::effect(TREASURE);
        let written = plain.json();
        assert_eq!(written.get(FIELD_ID).and_then(Value::as_str), Some(TREASURE));
        assert!(written.get(FIELD_MIN).is_none(), "the default is not written");
        assert!(written.get(FIELD_MAX).is_none());
        assert_eq!(Condition::read(&written), Ok(plain.clone()));

        let ranged = Condition::between(TREASURE, 1.0, 2.0);
        let written = ranged.json();
        assert_eq!(written.get(FIELD_MIN).and_then(Value::as_f64), Some(1.0));
        assert_eq!(written.get(FIELD_MAX).and_then(Value::as_f64), Some(2.0));
        assert_eq!(Condition::read(&written), Ok(ranged));
    }

    /// `BlockPos::containing` tronque vers le bas, et sature aux bornes de `i32`
    /// comme un transtypage Java.
    #[test]
    fn the_origin_becomes_a_block_position() {
        assert_eq!(block_of([8.9, 70.0, -0.1]), [8, 70, -1]);
        assert_eq!(block_of([1e300, -1e300, 0.0]), [i32::MAX, i32::MIN, 0]);
    }

    /// Sans aucune source, la condition est fausse — `orElse(false)` (`:85`).
    #[test]
    fn nothing_to_ask_is_false() {
        let world = World::new();
        let decision = Condition::effect(TREASURE).evaluate(&Parameters::default(), &world);
        assert!(!decision.value());
        assert_eq!(decision.by(), None);
        assert_eq!(decision.step(Branch::Killer), Step::Absent);
        assert_eq!(decision.step(Branch::This), Step::Absent);
        assert_eq!(decision.step(Branch::Origin), Step::Absent);
    }

    /// **La règle centrale** : une réponse fausse au premier rang arrête la chaîne.
    /// La colonie du tueur n'a pas la recherche, l'origine l'a — la condition est
    /// fausse, et `ORIGIN` n'est jamais consultée.
    #[test]
    fn a_false_answer_stops_the_chain() {
        let world = World::new().holds(2, "fishingtreasure", 1.0).owns(NOWHERE, [8, 70, 8], 2);
        let parameters = Parameters {
            dimension: Some(NOWHERE),
            killer: Some(Subject { kind: "minecolonies:citizen", colony: Some(1) }),
            this: None,
            origin: Some([8.5, 70.0, 8.5]),
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(!decision.value(), "Java's Optional.or: a false answer is an answer");
        assert_eq!(decision.by(), Some(Branch::Killer));
        assert_eq!(decision.step(Branch::Killer), Step::Fails);
        assert_eq!(decision.step(Branch::Origin), Step::NotConsulted);
    }

    /// Le même décor, mais la colonie du tueur a la recherche : vraie, et toujours
    /// sans consulter l'origine.
    #[test]
    fn the_killer_answers_when_it_can() {
        let world = World::new()
            .holds(1, "fishingtreasure", 1.0)
            .holds(2, "air", 1.0)
            .owns(NOWHERE, [8, 70, 8], 2);
        let parameters = Parameters {
            dimension: Some(NOWHERE),
            killer: Some(Subject { kind: "minecolonies:citizen", colony: Some(1) }),
            this: None,
            origin: Some([8.5, 70.0, 8.5]),
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(decision.value());
        assert_eq!(decision.by(), Some(Branch::Killer));
        assert_eq!(decision.step(Branch::Origin), Step::NotConsulted);
    }

    /// Un tueur qui n'est pas un citoyen ne répond rien et la chaîne continue
    /// jusqu'à l'origine (`:91`).
    #[test]
    fn a_non_citizen_is_not_an_answer() {
        let world = World::new().holds(2, "fishingtreasure", 1.0).owns(NOWHERE, [8, 70, 8], 2);
        let parameters = Parameters {
            dimension: Some(NOWHERE),
            killer: Some(Subject { kind: "minecraft:zombie", colony: Some(1) }),
            this: None,
            origin: Some([8.0, 70.0, 8.0]),
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(decision.value());
        assert_eq!(decision.step(Branch::Killer), Step::NotACitizen);
        assert_eq!(decision.by(), Some(Branch::Origin));
    }

    /// Un citoyen dont la colonie est `null` — un visiteur non enregistré, un
    /// instantané sans id — ne répond rien : la chaîne continue.
    #[test]
    fn a_citizen_with_no_colony_is_not_an_answer() {
        let world = World::new().holds(2, "fishingtreasure", 1.0).owns(NOWHERE, [8, 70, 8], 2);
        let parameters = Parameters {
            dimension: Some(NOWHERE),
            killer: Some(Subject { kind: "minecolonies:visitor", colony: None }),
            this: None,
            origin: Some([8.0, 70.0, 8.0]),
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(decision.value());
        assert_eq!(decision.step(Branch::Killer), Step::NoColony);
        assert_eq!(decision.by(), Some(Branch::Origin));
    }

    /// `THIS_ENTITY` est consultée en deuxième, après un tueur absent.
    #[test]
    fn this_entity_is_asked_after_the_killer() {
        let world = World::new().holds(3, "fishingtreasure", 1.0);
        let parameters = Parameters {
            dimension: None,
            killer: None,
            this: Some(Subject { kind: "minecolonies:citizen", colony: Some(3) }),
            origin: Some([8.0, 70.0, 8.0]),
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(decision.value());
        assert_eq!(decision.step(Branch::Killer), Step::Absent);
        assert_eq!(decision.by(), Some(Branch::This));
        assert_eq!(decision.step(Branch::Origin), Step::NotConsulted);
    }

    /// Une origine sans monde est un refus nommé, pas une supposition : le cas du
    /// SDK, absent de Java.
    #[test]
    fn an_origin_without_a_dimension_is_named() {
        let world = World::new().holds(2, "fishingtreasure", 1.0).owns(NOWHERE, [8, 70, 8], 2);
        let parameters = Parameters {
            dimension: None,
            killer: None,
            this: None,
            origin: Some([8.0, 70.0, 8.0]),
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(!decision.value());
        assert_eq!(decision.step(Branch::Origin), Step::NoDimension);
        assert_eq!(
            decision.step(Branch::Origin).name(),
            "minecolonies:research-unlocks/no-dimension"
        );
    }

    /// Une origine sur de la terre que personne ne possède est `null` en Java, et la
    /// condition est fausse.
    #[test]
    fn an_unclaimed_origin_is_false() {
        let world = World::new();
        let parameters = Parameters {
            dimension: Some(NOWHERE),
            origin: Some([8.0, 70.0, 8.0]),
            ..Parameters::default()
        };
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &world);
        assert!(!decision.value());
        assert_eq!(decision.step(Branch::Origin), Step::NoColony);
    }

    /// Le pas de porte d'une force insuffisante : la colonie existe et n'a
    /// qu'un niveau inférieur à la borne demandée.
    #[test]
    fn a_strength_below_the_bound_fails() {
        let world = World::new().holds(2, "fishingtreasure", 1.0).owns(NOWHERE, [8, 70, 8], 2);
        let parameters = Parameters {
            dimension: Some(NOWHERE),
            origin: Some([8.0, 70.0, 8.0]),
            ..Parameters::default()
        };
        let decision = Condition::at_least(TREASURE, 2.0).evaluate(&parameters, &world);
        assert!(!decision.value());
        assert_eq!(decision.step(Branch::Origin), Step::Fails, "not silence: an answer");
    }

    /// La trace nomme les trois sources dans l'ordre de Java, et chaque pas porte un
    /// nom namespacé.
    #[test]
    fn the_trail_names_the_three_branches_in_java_order() {
        let world = World::new();
        let decision = Condition::effect(TREASURE).evaluate(&Parameters::default(), &world);
        let trail: Vec<(Branch, Step)> = decision.trail().collect();
        assert_eq!(
            trail.iter().map(|(branch, _)| *branch).collect::<Vec<_>>(),
            vec![Branch::Killer, Branch::This, Branch::Origin]
        );
        assert_eq!(Branch::Killer.parameter(), "KILLER_ENTITY");
        assert_eq!(Branch::This.parameter(), "THIS_ENTITY");
        assert_eq!(Branch::Origin.parameter(), "ORIGIN");
        for (_, step) in trail {
            assert!(step.name().starts_with("minecolonies:research-unlocks/"));
        }
    }

    /// Un contexte de butin du SDK se traduit sans ambiguïté — et sans id de colonie,
    /// ce que le test nomme pour que la limite reste visible. Un contexte vide est le
    /// seul que ce côté puisse construire : `LootEntity`, `LootDamage` et `LootPlace`
    /// sont `#[non_exhaustive]` (`world/snapshots.rs:143`, `:174`, `:187`), donc les
    /// cas « entité » et « origine » ne se fabriquent pas ici — `RAPPORT.md` le dit
    /// plutôt que de le simuler.
    #[test]
    fn an_empty_sdk_context_answers_nothing() {
        let ctx = mod_api::LootContext::new(7);
        let parameters = Parameters::of(&ctx);
        assert_eq!(parameters, Parameters::default());
        assert_eq!(parameters.dimension, None, "no place, no level");
        assert_eq!(parameters.killer, None);
        assert_eq!(parameters.this, None);
        assert_eq!(parameters.origin, None);
        let decision = Condition::effect(TREASURE).evaluate(&parameters, &World::new());
        assert!(!decision.value());
        assert_eq!(decision.step(Branch::Origin), Step::Absent);
    }

    /// Un `Subject` se construit de ses deux faits, sans passer par le SDK : c'est ce
    /// qui rend la règle testable là où le contexte ne l'est pas.
    #[test]
    fn a_subject_is_two_facts() {
        let citizen = Subject::of("minecolonies:citizen", Some(4));
        assert_eq!((citizen.kind, citizen.colony), ("minecolonies:citizen", Some(4)));
        assert!(citizen.is_citizen());
        assert!(
            Subject::of("minecolonies:citizen", None).is_citizen(),
            "the kind decides, not the colony"
        );
    }

    /// Un mercenaire, un villageois : pas des citoyens. Le genre se compare, il ne
    /// s'hérite pas.
    #[test]
    fn only_the_two_citizen_kinds_are_citizens() {
        assert!(Subject { kind: "minecolonies:citizen", colony: None }.is_citizen());
        assert!(Subject { kind: "minecolonies:visitor", colony: None }.is_citizen());
        assert!(!Subject { kind: "minecolonies:mercenary", colony: None }.is_citizen());
        assert!(!Subject { kind: "minecraft:villager", colony: Some(1) }.is_citizen());
    }

    /// Le genre déclaré et le registre qui le porte, tels que
    /// `ModLootConditions.java:23-26` les écrit.
    #[test]
    fn the_kind_and_its_registry_are_named() {
        assert_eq!(KIND, "minecolonies:research_unlocked");
        assert_eq!(REGISTRY, "minecraft:loot_condition_type");
        assert_eq!(OWNER, "minecolonies");
        assert!(KIND.starts_with("minecolonies:"));
    }

    /// Chaque refus s'annonce, et `Display` commence par son nom.
    #[test]
    fn every_refusal_names_itself() {
        let cases = [
            Refusal::NotAnObject,
            Refusal::NoId,
            Refusal::IdNotAString { found: "number" },
            Refusal::NotAResourceLocation { text: "a:b:c".into() },
            Refusal::BoundNotANumber { field: FIELD_MIN },
            Refusal::BoundNotFinite { field: FIELD_MIN, found: f64::INFINITY },
        ];
        for refusal in cases {
            let name = refusal.name();
            assert!(
                name.starts_with("minecolonies:research-unlocks/"),
                "{name} is not namespaced"
            );
            assert!(refusal.to_string().starts_with(name));
        }
    }
}
