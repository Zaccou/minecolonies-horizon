# EFFETS_PAYLOAD — ce que portent les ordres abandonnés par `JobAi::tick`

Base mesurée : `src/_audit/SORTIE_DU_TICK.md` (T-0296), §2 et §4, sur la base
`d5bbf7f9d91c`. Le §1 de cette page (les branches de `tick` et leurs plages) n'est pas
re-mesuré ici : il est cité comme base.

## Méthode des verdicts

- **`porte tout`** : chaque argument dynamique de l'action Java est soit un champ du
  variant, soit déductible sans ambiguïté d'un identifiant/position porté, augmenté du
  contexte implicite que tout exécuteur possède déjà (citoyen qui agit, hutte, travail,
  inventaire du citoyen). Aucun slot, aucune entité, aucune durée supplémentaire
  n'est à deviner.
- **`manque <champ>`** : l'action Java exige une donnée dynamique qui n'est ni dans le
  variant ni déductible du contexte implicite.
- **`api-absente`** : réservé au cas où la surface SDK ne donne aucun moyen d'exécuter,
  attesté dans `src/_audit/DEMANDES_API.md` ou dans la surface mesurée. Aucun des 47
  ordres ci-dessous n'entre dans ce cas sur la mesure disponible (voir « Non mesuré »).

Périmètre de comptage : les 12 variants nommés au ticket (éducation, services, cuisine,
étude, élève), **tous** les variants des trois enums-conteneurs cités génériquement
(`TradeAction`, `ConcreteAct`, `Act` du carrier), et les 5 drapeaux de scène de la
garde. Les autres variants des mêmes enums `Effect`/`PupilAsk`, qui voyagent dans les
mêmes outcomes abandonnés, ne sont pas comptés dans les 47 lignes.

## Tableau — une ligne par ordre abandonné

| Variant | Déclaration | Construit où (production) | Java | Ce que l'exécuteur doit avoir | Ce que le variant / drapeau porte | Verdict | Propriétaire / tenue |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `Effect::Taught` | `src/ai_work_06/mod.rs:390` | `src/ai_work_06/teacher.rs:219` | `EntityAIWorkTeacher.java:167-171` | l'élève, l'XP d'intelligence de l'élève, l'XP du professeur, le compteur d'actions du travail | `pupil: u32`, `pupil_xp: f64`, `teacher_xp: f64` | porte tout | `ai_work_06/mod.rs` + `teacher.rs` — T-0264 blocked |
| `Effect::Studied` | `src/ai_work_06/mod.rs:354` | `src/ai_work_06/researcher.rs:174` | `EntityAIWorkResearcher.java:88-94`, `:100` | le chercheur (implicite), l'XP de passage, la recherche avancée et si elle conclut | `xp: f64`, `research: Option<ResearchAdvance { id: String, concludes: bool }>` | porte tout | `ai_work_06/mod.rs` — T-0264 blocked ; construction `researcher.rs` hors liste tenue |
| `Effect::Drained` | `src/ai_work_12/mod.rs:407` | `src/ai_work_12/enchanter.rs:312` (aussi `:320`) | `EntityAIWorkEnchanter.java:425-427` | l'enchanteur (implicite), le livre à dépenser (premier slot `BOOK`, `:425`), +1 mana, l'XP | `xp: f64`, `mana_gain: i32`, `book_spent: bool` | porte tout | `ai_work_12/mod.rs` — aucun tenant indiqué |
| `Effect::Treated` | `src/ai_work_12/mod.rs:462` | `src/ai_work_12/healer.rs:315` (aussi `:366`, `:402`) | `EntityAIWorkHealer.java:378-379` (branche `:432-433`) | le patient, l'XP du guérisseur, les statistiques du traitement (déductibles de la maladie du patient, `recordTreatmentStats` `:543`) | `patient: u32`, `xp: f64` | porte tout | `ai_work_12/mod.rs` — aucun tenant indiqué |
| `Effect::HealedPlayer` | `src/ai_work_12/mod.rs:477` | `src/ai_work_12/healer.rs:437` | `EntityAIWorkHealer.java:463-464` | le joueur, les points de vie à rendre, l'XP du guérisseur | `player: u32`, `amount: f64`, `xp: f64` | porte tout | `ai_work_12/mod.rs` — aucun tenant indiqué |
| `Effect::HealedRemote` | `src/ai_work_12/mod.rs:487` | `src/ai_work_12/healer.rs:468` | `EntityAIWorkHealer.java:499-501` | le citoyen, les points de vie à rendre, l'XP du guérisseur | `citizen: u32`, `amount: f64`, `xp: f64` | porte tout | `ai_work_12/mod.rs` — aucun tenant indiqué |
| `Effect::Dug` | `src/ai_work_12/mod.rs:510` | `src/ai_work_12/undertaker.rs:251` | `EntityAIWorkUndertaker.java:270` | la tombe cassée, l'XP de la compétence principale | `at: Pos`, `xp: f64` | porte tout | `ai_work_12/mod.rs` — aucun tenant indiqué |
| `Effect::FeedInPlace` | `src/ai_work_11/mod.rs:248` | `src/ai_work_11/cook.rs:611` | `EntityAIWorkCook.java:194-198` | le citoyen, **le slot de nourriture de chaque itération** (recalculé à `:194`), la valeur de saturation de chaque pile extraite (`:198`) | `citizen: u32`, `items: u32` | manque slots de nourriture | `ai_work_11/mod.rs` — aucun tenant indiqué |
| `Effect::ServePortion` | `src/ai_work_11/mod.rs:256` | `src/ai_work_11/cook.rs:636` | `EntityAIWorkCook.java:240`, `:244` | le citoyen, le slot du cuisinier, la quantité transférée, l'XP après transfert réussi | `citizen: u32`, `slot: u32`, `qty: u32`, `xp: f64` | porte tout | `ai_work_11/mod.rs` — aucun tenant indiqué |
| `Effect::ServePlayer` | `src/ai_work_11/mod.rs:269` | `src/ai_work_11/cook.rs:699` | `EntityAIWorkCook.java:288`, `:301` | le joueur, le nombre d'items à transférer jusqu'à saturation, l'XP après transfert | `player: u32`, `items: u32`, `xp: f64` | porte tout | `ai_work_11/mod.rs` — aucun tenant indiqué |
| `Effect::Study` | `src/ai_study/mod.rs:240` | `src/ai_study/mod.rs:450`, `:460` | `EntityAIStudy.java:161`, `:171-173` | l'étudiant (implicite), la chance du jet, si un niveau compte pour la statistique `INT_LEVELED` | `chance: f64`, `counts_level: bool` | porte tout | `ai_study/mod.rs` — aucun tenant indiqué |
| `PupilAsk::PayLesson` | `src/ai_work_05/pupil.rs:143` | `src/ai_work_05/pupil.rs:459` | `EntityAIWorkPupil.java:188` | l'élève (implicite, c'est lui qui apprend), le montant d'XP d'intelligence ; le gain de niveau est calculé par le porteur de compétences | `xp: f64` | porte tout | `ai_work_05/pupil.rs` — aucun tenant indiqué |
| `TradeAction::WalkToFurnace` | `src/ai_work_03/state.rs:240` | `src/ai_work_03/smelter.rs:324` (aussi `:391`, `:485`, `:558`) | `AbstractEntityAIRequestSmelter.java:198` | le citoyen (implicite), la position du four cible | `(Pos)` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions `smelter.rs` et porteur `facts.rs` T-0262 blocked |
| `TradeAction::ExtractProduct` | `src/ai_work_03/state.rs:244` | `src/ai_work_03/smelter.rs:335` | `AbstractEntityAIRequestSmelter.java:248`, XP au `:622` | le four, le slot de sortie (fixe), la clé et la quantité extraites, l'XP de l'extraction | `at: Pos`, `key: NeedKey`, `count: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::ExtractUnrelated` | `src/ai_work_03/state.rs:254` | `src/ai_work_03/smelter.rs:397` | `AbstractEntityAIRequestSmelter.java:309`, sortie secondaire `:314` | le four, le slot d'entrée (fixe), la clé et la quantité de l'entrée étrangère | `at: Pos`, `key: NeedKey`, `count: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::TransferFuel` | `src/ai_work_03/state.rs:264` | `src/ai_work_03/smelter.rs:562` | `AbstractEntityAIRequestSmelter.java:210-212` | le four, la quantité, le premier slot carburant du citoyen (implicite), le slot carburant du four (fixe) | `at: Pos`, `count: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::TransferSmeltable` | `src/ai_work_03/state.rs:272` | `src/ai_work_03/smelter.rs:498` | `AbstractEntityAIRequestSmelter.java:413-418` | le four, la quantité à transférer dans le slot d'entrée (fixe) | `at: Pos`, `count: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::RequestFuel` | `src/ai_work_03/state.rs:280` | `src/ai_work_03/smelter.rs:93` | `AbstractEntityAIRequestSmelter.java:111` | la liste des carburants possibles, la taille totale, le minimum de la requête | `fuels: Vec<NeedKey>`, `size: u32`, `min: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::RequestSmeltable` | `src/ai_work_03/state.rs:291` | `src/ai_work_03/smelter.rs:458` (aussi `:532`) | `AbstractEntityAIRequestSmelter.java:355-357` | la clé de l'entrée de recette, la quantité visée | `key: NeedKey`, `count: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::AccelerateFurnaces` | `src/ai_work_03/state.rs:301` | `src/ai_work_03/smelter.rs:126` | `AbstractEntityAIRequestSmelter.java:120`, boucle `:124-140` | la liste des fours chargés et allumés de la hutte, le nombre de ticks de four par four | `furnaces: Vec<Pos>`, `ticks: u32` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::ForgetFurnace` | `src/ai_work_03/state.rs:310` | `src/ai_work_03/smelter.rs:166` | `AbstractEntityAIRequestSmelter.java:597` | la position à retirer de la liste des fours de la hutte | `(Pos)` | porte tout | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `TradeAction::HitFurnace` | `src/ai_work_03/state.rs:312` | **aucun en production** ; tests seulement : `src/ai_work_03/state.rs:555`, `src/ai_work_03/facts.rs:698` | `AbstractEntityAIRequestSmelter.java:412` (code mort : `furnacePos` nul à `:381`) | le citoyen (implicite), la position du four, l'outil en main (implicite) | `(Pos)` | porte tout (payload complet, jamais construit en production) | `ai_work_03` — déclaration `state.rs` non tenue ; constructions T-0262 blocked |
| `ConcreteAct::PlacedPowder` | `src/ai_work_13/facts.rs:207` | `src/ai_work_13/concrete_mixer.rs:233` | `EntityAIConcreteMixer.java:93` | la position à écrire, le bloc à poser, l'emplacement d'inventaire à décrémenter | `pos: Pos`, `slot: u32`, `block: BlockKind` | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::ResetActionsDone` | `src/ai_work_13/facts.rs:216` | `src/ai_work_13/concrete_mixer.rs:247` | `EntityAIConcreteMixer.java:109` | le travail/la hutte (implicite) ; aucun autre argument en Java | aucun champ | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::MinedBlock` | `src/ai_work_13/facts.rs:218` | `src/ai_work_13/concrete_mixer.rs:267` | `EntityAIConcreteMixer.java:119` | la position minée à casser | `pos: Pos` | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::CountedCrafted` | `src/ai_work_13/facts.rs:223` | `src/ai_work_13/concrete_mixer.rs:269` | `EntityAIConcreteMixer.java:121` | la hutte (implicite), le nom de statistique déduit du bloc | `block: BlockKind` | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::Delivered` | `src/ai_work_13/facts.rs:228` | `src/ai_work_13/concrete_mixer.rs:275` | `EntityAIConcreteMixer.java:125` | la requête courante (implicite), le bloc livré, la quantité 1 (fixe en Java) | `block: BlockKind` | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::CraftCounterIncremented` | `src/ai_work_13/facts.rs:233` | `src/ai_work_13/concrete_mixer.rs:277` | `EntityAIConcreteMixer.java:126` | le travail (implicite), la valeur du compteur après incrément | `to: u32` | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::Finalized` | `src/ai_work_13/facts.rs:239` | `src/ai_work_13/concrete_mixer.rs:281` | `EntityAIConcreteMixer.java:129` | le travail et la hutte (implicites) ; aucun autre argument en Java | aucun champ | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `ConcreteAct::NeedsPowder` | `src/ai_work_13/facts.rs:242` | `src/ai_work_13/concrete_mixer.rs:215` | `EntityAIConcreteMixer.java:77` | la poudre de béton (fixe), la quantité `STACKSIZE` | `count: u32` | porte tout | `ai_work_13/facts.rs` — aucun tenant indiqué |
| `Act::AddShaftWorkOrder` | `src/quarrier/facts.rs:238` | `src/quarrier/mod.rs:502` | `EntityAIQuarrier.java:141-142` | le pack de structure, le chemin du blueprint, le nom, la rotation, la position d'ancrage, la hutte qui réclame | `structure_pack: String`, `path: String`, `name: String`, `rotation: i32`, `location: Pos`, `claimed_by: Pos` | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::ResetNeededResources` | `src/quarrier/facts.rs:253` | `src/quarrier/mod.rs:545` | `EntityAIQuarrier.java:371` | le citoyen-travailleur de la hutte (implicite) ; aucun autre argument | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::SetIteratorType` | `src/quarrier/facts.rs:255` | `src/quarrier/mod.rs:546` | `EntityAIQuarrier.java:363` | le work order courant de la hutte (implicite) ; le type `"default"` est fixe en Java | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::RequestMaterials` | `src/quarrier/facts.rs:258` | `src/quarrier/mod.rs:569` | `EntityAIQuarrier.java:390-446` | la couche et l'étape de la passe de demande dans l'itérateur de la hutte (contexte implicite) | `layer: i32`, `stage: RequestStage` | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::MarkRequested` | `src/quarrier/facts.rs:266` | `src/quarrier/mod.rs:563` | `AbstractEntityAIStructureWithWorkOrder.java:214-215` | le work order courant de la hutte (implicite) ; aucun autre argument | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::FillFluid` | `src/quarrier/facts.rs:269` | `src/quarrier/mod.rs:650` | `EntityAIQuarrier.java:558-566` | la position du fluide, le bloc de remplissage principal (implicite côté inventaire) | `pos: Pos`, `block: BlockKind` | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::Swing` | `src/quarrier/facts.rs:276` | `src/quarrier/mod.rs:668` | `EntityAIQuarrier.java:582` | le citoyen (implicite), la main principale (fixe en Java) | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::Mined` | `src/quarrier/facts.rs:279` | `src/quarrier/mod.rs:674` | `EntityAIQuarrier.java:580` | la position minée, si le bloc est un minerai pour la statistique | `pos: Pos`, `ore: bool` | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::RemoveWorkOrder` | `src/quarrier/facts.rs:286` | `src/quarrier/mod.rs:435` (aussi `:518`) | `EntityAIQuarrier.java:484` | le work order courant de la hutte (implicite) ; aucun autre argument | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::ClearProgressPos` | `src/quarrier/facts.rs:288` | `src/quarrier/mod.rs:438` | `EntityAIQuarrier.java:488` | la hutte (implicite) ; aucun autre argument | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::MarkQuarryFinished` | `src/quarrier/facts.rs:290` | `src/quarrier/mod.rs:697` | `EntityAIQuarrier.java:646` | le module carrière de la hutte (implicite) ; aucun autre argument | aucun champ | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| `Act::IncrementStat` | `src/quarrier/facts.rs:292` | `src/quarrier/mod.rs:680` (aussi `:685` ; `facts.rs:306`) | `EntityAIQuarrier.java:694-701` | la clé de statistique, le montant, le jour courant (implicite) | `key: String`, `amount: u32` | porte tout | `quarrier/facts.rs` — aucun tenant indiqué |
| drapeau `walked_to` | `src/entity_ai/guard.rs:151` | `src/entity_ai/guard.rs:467` (aussi `:399`, `:409`, `:428`, `:431`, `:482`, `:510`) | `AbstractEntityAIGuard.java:446` | le garde (implicite), la destination, la portée de marche | `Option<(Pos, i32)>` | porte tout | `entity_ai/guard.rs` — aucun tenant indiqué |
| drapeau `regenerating` | `src/entity_ai/guard.rs:153` | `src/entity_ai/guard.rs:357` | `AbstractEntityAIGuard.java:379` | le garde (implicite) ; la durée 200 ticks est fixe dans l'appel Java | `bool` | porte tout | `entity_ai/guard.rs` — aucun tenant indiqué |
| drapeau `speed_effect` | `src/entity_ai/guard.rs:155` | `src/entity_ai/guard.rs:369` (fuite), `:480` (rassemblement) | `AbstractEntityAIGuard.java:399` (200 ticks), `:475` (100 ticks) | le garde (implicite), l'amplificateur, **la durée** (200 en fuite, 100 au rassemblement : non déductible du seul amplificateur) | `Option<i32>` (amplificateur seul) | manque durée | `entity_ai/guard.rs` — aucun tenant indiqué |
| drapeau `glowing` | `src/entity_ai/guard.rs:157` | `src/entity_ai/guard.rs:566` | `AbstractEntityAIGuard.java:700` | le garde (implicite) ; l'effet `GLOW` est fixe dans l'appel Java | `bool` | porte tout | `entity_ai/guard.rs` — aucun tenant indiqué |
| drapeau `helping` | `src/entity_ai/guard.rs:159` | `src/entity_ai/guard.rs:646` | `AbstractEntityAIGuard.java:628-632` | le garde (implicite), **l'attaquant** (cible de `addThreat(attacker, 20)`), la menace 20 (fixe) | `bool` | manque attaquant | `entity_ai/guard.rs` — aucun tenant indiqué |

## Exemples par famille (une déclaration par famille)

### Éducation — `ai_work_06`

```rust
Studied {
    xp: f64,
    research: Option<ResearchAdvance>,
},
// [...]
Taught {
    pupil: u32,
    pupil_xp: f64,
    teacher_xp: f64,
},
```

### Services — `ai_work_12`

```rust
Treated {
    patient: u32,
    xp: f64,
},
```

### Cuisine — `ai_work_11`

```rust
FeedInPlace {
    citizen: u32,
    items: u32,
},
```

### Étude — `ai_study`

```rust
Study {
    chance: f64,
    counts_level: bool,
},
```

### Four du fondeur — `ai_work_03`

```rust
ExtractProduct {
    at: Pos,
    key: NeedKey,
    count: u32,
},
```

### Béton — `ai_work_13`

```rust
PlacedPowder {
    pos: Pos,
    slot: u32,
    block: BlockKind,
},
```

### Carrière — `quarrier`

```rust
AddShaftWorkOrder {
    structure_pack: String,
    path: String,
    name: String,
    rotation: i32,
    location: Pos,
    claimed_by: Pos,
},
```

### Élève — `ai_work_05`

```rust
PayLesson {
    xp: f64,
},
```

### Garde — `entity_ai`

```rust
pub walked_to: Option<(Pos, i32)>,
pub regenerating: bool,
pub speed_effect: Option<i32>,
pub glowing: bool,
pub helping: bool,
```

## Décompte

Sur les 47 lignes du tableau (42 variants + 5 drapeaux de scène) :

- **`porte tout` : 44**
- **`manque un champ` : 3** — `Effect::FeedInPlace` (slots de nourriture),
  drapeau `speed_effect` (durée), drapeau `helping` (attaquant)
- **`api-absente` : 0**

`TradeAction::HitFurnace` est compté dans les `porte tout` (son payload est complet)
mais il n'est construit qu'en test : en production, son émission est nulle, comme le
note `src/ai_work_03/smelter.rs:497-498` — le `hitBlockWithToolInHand` de Java
(`:412`) y est du code mort, `furnacePos` étant nul à `:381`.

Routage : les deux lignes `ai_work_06`/`ai_work_03` dépendent de tickets tenus
(`ai_work_06/mod.rs` et `teacher.rs` à T-0264 blocked ; `ai_work_03/smelter.rs` et le
porteur `facts.rs` à T-0262 blocked). Aucune des trois lignes `manque` n'est dans ces
fichiers tenus : `FeedInPlace` est dans `ai_work_11/mod.rs`, les deux drapeaux dans
`entity_ai/guard.rs`. Une ligne `api-absente` serait une demande d'API
(`DEMANDES_API.md`) ; il n'y en a aucune dans ce périmètre.

## Non mesuré

- Le lien `.horizon` est cassé dans le conteneur
  (`/home/zaccou/opencode-server/workspace/port-minecolonies/.horizon` introuvable).
  La surface SDK a donc été mesurée dans `/data/surface.json` (même source que
  `DEMANDES_API.md`) : jetons `set_block` (43), `destroy_block` (29), `move_to` (16),
  `add_effect` (3, handle `LivingRef::add_effect`), `heal` (133), `swing` (116)
  présents ; `entity_inventory` (0) et `extract_item` (0) absents comme jetons, et
  `DEMANDES_API.md` #30 classe la lecture d'inventaire d'entité « partielle ». Aucun
  verdict `api-absente` n'est prononcé sur cette base : les lignes de transfert
  (`ServePortion`, `ServePlayer`, `TransferFuel`, `TransferSmeltable`,
  `ExtractProduct`, `ExtractUnrelated`) restent à revalider contre le SDK quand le
  lien `.horizon` sera lisible.
- `TradeAction::HitFurnace` n'a aucune construction en dehors de `#[cfg(test)]`
  (`src/ai_work_03/state.rs:555`, `src/ai_work_03/facts.rs:698`) : c'est le seul
  variant du tableau sans construction de production.
- Mesure statique uniquement : aucune exécution des handlers n'a été faite ; les
  verdicts comparent les champs déclarés aux arguments des appels Java cités.
