# MANQUANT — `entity_mobs_behaviour`

Ce que ce module ne peut pas faire, avec la signature qui fermerait le trou.
Aucun de ces manques n'est contourné par du code fictif : chaque règle concernée
rend une décision nommée et laisse l'appelant agir.

**Point de départ** : le module est une couche de **décision**, comme
`crate::entity_ai`. Il n'importe pas `mod_api` et n'a pas besoin de la moitié de
ces primitives pour être correct ; elles manquent pour aller jusqu'au monde.

---

## M-A — La durée de casse d'une porte est dans le vanilla, pas dans cet arbre

**Voulu.** `EntityAIBreakDoor.java:148` compare
`this.breakTime == this.getDoorBreakTime() - 1` pour ouvrir une clôture juste avant
la fin. `getDoorBreakTime()` vient de `BreakDoorGoal` (vanilla), et
`super.tick()` (`:157`) est ce qui incrémente `breakTime`.

**Ce qui est disponible.** Rien dans l'arbre : `minecolonies-src/` ne contient que
le mod, pas les sources de Minecraft. La valeur vanilla (240 tiques) n'est donc pas
citable par `fichier.java:ligne` dans ce dépôt, et le port ne l'écrit pas en dur.

**Fait à la place.** `door::gate_opens(break_time, door_break_time, is_gate)` reçoit
la durée en paramètre, et `door::can_continue(vanilla_can_continue, door_is_air)`
reçoit la réponse de `BreakDoorGoal.canContinueToUse`. Le comportement du mod est
complet ; seule la constante du moteur est externe.

**Coût.** Un test d'intégration devrait fournir 240 ; le module ne peut pas
l'affirmer.

---

## M-B — `setTempNextPatrolPoint` : décidé, pas appliqué

**Voulu.** `EntityAIBreakDoor.java:143` déplace le point de patrouille d'un garde :
`((AbstractBuildingGuards) guard.getCitizenData().getWorkBuilding()).setTempNextPatrolPoint(gotoPos)`.

**Ce qui est disponible.** Aucune primitive de `host/` n'écrit dans le bâtiment d'un
citoyen : le module `src/entity_ai/guard.rs` porte déjà la même décision comme un
fait (`Scene::sat_down`, les points de patrouille), et `src/building/` porte le
bâtiment côté données, mais rien ne relie les deux par un hook.

**Fait à la place.** `door::guards_to_alert` rend les positions des gardes retenus
(quatre au plus) et `door::patrol_point` la destination ; l'appelant écrit.

**Coût.** Un test ne peut pas prouver que le garde *bouge*, seulement qu'on le lui a
demandé.

---

## M-C — Écrire dans le monde : casser, poser, éteindre un campfire

**Voulu.** `mob.level.destroyBlockProgress(...)` (`:80`, `:153`),
`removeGate(...)` (`:153`), `setBlockAndUpdate(pos, CAMPFIRE|AIR)`
(`HordeRaidEvent.java:267`, `:283`), `world.addFreshEntity(merc)` (`:510`, `:518`).

**Ce qui est disponible.** `set_entity_pos`, `entity_pos`, `entity_remove` sont
exposés ; les écritures de bloc ne le sont que par les hooks de placement
(`hook_placed`), pas depuis une décision d'IA à l'exécution.

**Fait à la place.** `door::STOP` (`clear_progress`), `door::gate_opens`,
`invocation::Arrival` (`campfires`) et `mercenary::SpawnPlan` nomment l'écriture.

**Coût.** Le campfire n'existe pas visuellement : les raiders de ce port se
rassemblent autour d'une position, pas autour d'un feu.

---

## M-D — `walkToRandomPosWithin` / `walkToPos` : la marche elle-même

**Voulu.** `CampWalkAI.java:54`, `RaiderWalkAI.java:83`, `:88`, `:119`, `:144`.

**Ce qui est disponible.** Rien, et c'est **déjà nommé** par
`src/entity_ai/MANQUANT.md` §1 : aucune méthode de `host/` ne prend une entité et
une position. Ce module ne rouvre pas le dossier.

**Fait à la place.** [`Walk`](facts.rs) rend la destination, la portée d'arrivée,
le drapeau `safeDestination` et la vitesse. C'est exactement la signature des cinq
appels, donc un futur `walk_to_random_pos_within` n'aura qu'à les consommer.

**Coût propre à ce module** : `walkToRandomPosWithin` renvoie `true` quand le
chemin est terminé (`EntityNavigationUtils.java:248-255`), et c'est ce booléen qui
déclenche le tirage à 0.25 de `RaiderWalkAI.java:88-89`. Le port le reçoit donc en
fait (`RaiderFacts::arrived_in_building`) ; sans l'exécution, personne ne le
produit.

---

## M-E — `getRandomBuilding` : le tirage appartient à `manager_03`

**Voulu.** `RaiderWalkAI.java:78` appelle `colony.getRaiderManager().getRandomBuilding()`.

**Ce qui est disponible.** `src/manager_03/raid.rs` (1 863 lignes) porte le
`Manager` du raid, mais **pas** `getRandomBuilding` (`RaidManager.java:881-928`) :
c'est une méthode du même objet Java, dans un autre dossier du port. Ce module ne
peut pas l'écrire (règle 1).

**Fait à la place.** `walk::building_pick_due(usage, raider_amount)` porte la seule
règle de cadence (`max(6, raiderAmount / 3)`, `:884`), et `RaiderFacts::picked_building`
reçoit le candidat. Sans candidat, `Walk::NoBuildingPicked` refuse.

**Signature qui fermerait le trou**, dans `src/manager_03/raid.rs` :

```rust
impl Manager {
    /// `getRandomBuilding` (`RaidManager.java:881-928`) : garde le dernier bâtiment
    /// `max(6, raiderAmount / 3)` appels, puis en tire un et prévient ses gardes.
    pub fn random_building(&mut self, roll: usize) -> Option<[i32; 3]>;
}
```

**Coût.** Un raider de ce port ne descend vers un bâtiment que si l'appelant en
fournit un ; le comportement complet dépend de ce tirage.

---

## M-F — L'arc : créer la flèche, la tirer, l'enflammer

**Voulu.** `CombatUtils.createArrowForShooter` + `shootArrow(arrow, target, 10.0f)`
(`RaiderRangedAI.java:106`, `:126`), `setBaseDamage`, `setPierceLevel`,
`setSecondsOnFire`, `setPlayerArmorPierce` (`:112-123`), et
`playSound(...)` pour le son (`:136`).

**Ce qui est disponible.** Aucune primitive de projectile. `src/entity_ai/MANQUANT.md`
§3 le dit déjà pour la flèche du garde (`RangeCombatAI`).

**Fait à la place.** `fight` porte **tous les nombres** de la flèche en fonctions
pures et testées : portée, délai, percement, dégâts (`arrow_damage` /
`flying_arrow_damage`), durée du feu, vitesse initiale, et le pitch du son.

**Coût.** Aucun projectile n'existe ; les dégâts d'une flèche ne sont pas appliqués.

---

## M-G — Frapper, gifler, voler

**Voulu.** `target.hurt(...)` (`RaiderMeleeAI.java:45`, `EntityMercenaryAI.java:241`),
`handler.extractItem(...)` (`EntityMercenary.java:166`, `:422`), `hurt(..., SLAP, 1.0f)`
(`:414`), `entity.setSecondsOnFire(3)` (`EntityMercenaryAI.java:242`).

**Ce qui est disponible.** Aucune écriture sur une autre entité que la position
(voir `src/entity_ai/MANQUANT.md` §3). Pour l'inventaire, `src/inventory/` porte les
manipulations de pile, mais rien ne relie un mob à l'inventaire d'un bâtiment.

**Fait à la place.** `mercenary::blow()` rend `{damage: 15, fire_seconds: 3,
timer: 5}` ; `mercenary::theft()` rend `{amount: 5, simulate: false}` ;
`mercenary::slap()` rend la gifle complète. `fight::fill` écrit les dégâts d'arme
dans les faits de la machine de combat, qui décide **quand** frapper.

**Coût.** Un mercenaire de ce port décide de voler ; il ne vole pas.

---

## M-H — La menace, côté raider

**Voulu.** `RaiderMeleeAI` et `RaiderRangedAI` lisent `user.getThreatTable()`
(`IThreatTableEntity`), et `getSearchRange() = 0` fait que le raider ne cherche
jamais : il ne frappe que ce que sa table contient.

**Ce qui est disponible.** `src/entity_ai/threat.rs` porte la table (30 tests) et
`src/entity_mobs/damage.rs` décide **quand** y écrire. Le carrefour existe donc.

**Fait à la place.** `fight::melee_hooks` / `ranged_hooks` rendent
`search_range: 0`, et `fight::fill` écrit `attackable` et `within_persecution` dans
les `CombatFacts` que `entity_ai::combat::machine` lit déjà.

**Coût.** Aucun : c'est le raccordement voulu. Signalé ici pour qu'on ne cherche
pas une seconde table de menace.

---

## M-I — La `Component` du nom, pour le type de dégât

**Voulu.** `RaiderMeleeAI.java:43-46` dérive le type de dégât du nom :
`user.getName().getContents() instanceof TranslatableContents`, puis
`translatableContents.getKey().replace("entity.minecolonies.", "")`.

**Ce qui est disponible.** `src/entity_mobs/types.rs` porte déjà la conséquence
(`Kind::damage_registered`, `None` pour les trois camps noyés) et
`src/entity_mobs/damage.rs` l'applique. Rien n'expose le nom d'une entité côté SDK.

**Fait à la place.** Rien de neuf : le fait est **déjà** porté ailleurs, et ce
module s'y raccorde. Le noter évite qu'un relecteur le cherche ici.

**Coût.** Un raider renommé à la main (plaque de nom) perd son type de dégât dans
Java ; le port ne peut pas reproduire cette bascule.

---

## Ce qui n'est **pas** un manque (mesuré, pour ne pas le chercher)

- **`RaiderMobSpawner`, les classes `*Spawner`** : n'existent pas. Aucune classe de
  spawner dans les 4 377 fichiers Java. Les chiffres sont dans `Horde`,
  `HordeRaidEvent`, `AbstractShipRaidEvent` et `ColonyConstants`, et sont portés.
- **`setCanBeStuck`** : la règle est portée par `src/entity_pathfinding/stuck.rs`
  (module privé) ; `door::Start::can_be_stuck` et `door::STOP` la commandent.
- **`setTempEnvDamageImmunity`** : porté par `entity_mobs::life`
  (`Life::set_temp_env_immunity`) ; `walk` décide **quand** l'appeler.
- **`destroyBlockProgress` à -1** : c'est un compteur d'affichage ; `door::STOP`
  le nomme et il n'y a rien à décider.
- **`MECHANIC_ENHANCED_GATES`** : la recherche est lue par
  `ResearchEffects.getEffectStrength`, déjà dans `entity_ai::facts::Research`
  (`Tuned`). `door::faster_break` la reçoit en `f64`.
- **`TICKS_FOURTY_MIN`** : `20 × 60 × 40 = 48 000`, une constante de
  `api/util/constant/Constants.java:34`, portée ici et testée.
