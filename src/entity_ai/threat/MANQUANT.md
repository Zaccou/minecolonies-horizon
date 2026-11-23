# MANQUANT — ce que la table de menace voudrait faire et que le SDK ne permet pas

Écrit pour `src/entity_ai/threat.rs`, porté de
`api/entity/ai/combat/threat/ThreatTable.java` (280 lignes) et
`ThreatTableEntry.java` (96).

**La bonne nouvelle d'abord, parce qu'elle est inhabituelle ici : sur ce module, le SDK
ne manque de rien côté lecture.** Les six lectures dont la table a besoin existent,
déclarées dans `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/` :

| Ce que Java lit | Ligne Java | Ce que le SDK offre |
| --- | --- | --- |
| `attacker instanceof FakePlayer` | `ThreatTable.java:64` | `fake_player(level, uuid, name)` (`host/players.rs:26`) |
| `owner.blockPosition()` | `:86` | `entity_position(EntityRef) -> Option<[f64;3]>` (`host/entities.rs:145`) |
| `attacker.getHealth() / getMaxHealth()` | `:87` | `living_health(LivingRef) -> Option<f32>`, `living_max_health(...)` (`host/living.rs:102`, `:117`) |
| `entity.distanceToSqr(owner)` | `:163` | `entity_distance_to_sqr(EntityRef, [f64;3]) -> Option<f64>` (`host/entities.rs:300`) |
| `entity.canBeSeenAsEnemy()` | `:183` | `living_alive` (`:123`) + `entity_spectator` (`host/entities.rs:416`) + `entity_permanently_invulnerable` (`:175`) |
| `entity.isAlive()` | `:243` | `living_alive(LivingRef) -> Option<bool>` (`host/living.rs:123`) |

Ce n'est donc pas un manque, c'est un **choix de frontière** : comme le reste de
`src/entity_ai`, ce module n'importe pas `mod_api`. L'appelant observe, la table décide.
La composition `canBeSeenAsEnemy` est faite par l'appelant et arrive déjà composée
(`Seen::seen_as_enemy`), avec `Seen::alive` à part parce que `markInvalidTarget` ne pose
que la seconde question (`:243`).

---

## 1. Personne ne peut tenir la table entre deux ticks

**Voulu.** Java garde la table sur l'entité elle-même : `private ThreatTable threatTable =
new ThreatTable<>(this)` dans `EntityCitizen` (`:224`) et dans
`AbstractEntityMinecoloniesMonster` (`:76`), et `hurt` la remplit (`EntityCitizen.java:1415`).
Elle survit au rechargement de chunk tant que l'entité est en mémoire.

**Ce que le SDK offre.** Un système de buts complet — `EntityPart::register_goals`
(`entity/goals.rs:18-60`, `Goal::can_use` / `start` / `tick` / `can_continue` avec
`GoalFlags::TARGET`) et un hook par entité, `entity_tick_pre`
(`hooks/entity_tick_pre.rs`). Donc la place pour *appeler* la table existe.

**Ce qui n'existe pas dans cette révision.** Aucun état sauvegardé pour une `EntityPart`.
Le côté bloc a `BlockEntityPartState` (`block/part_state.rs:40`,
`PartStateDeclaration`, `edit_part_state`, `read_state` dans `exports/part_state.rs`) ;
le côté entité n'a pas d'équivalent. Une `Goal` peut tenir la table **dans son propre
`struct`**, mais rien ne la persiste : une entité qui quitte les chunks chargés puis
revient repart avec une table vide.

**Fait à la place.** [`ThreatTable`] est une valeur pure : `Clone`, sans horloge, sans
monde, sans `Host`. L'appelant la possède et la passe. C'est ce qui rend les 30 tests
possibles sans partie en cours.

**Coût réel : aucun, et la phrase précédente de ce fichier était fausse.** Elle disait
qu'un garde qui traverse un chunk déchargé « oublie qui l'a frappé — Java, non ». Java
oublie aussi : la table **n'est jamais sérialisée**. `ThreatTable` n'a ni
`serializeNBT` ni `deserializeNBT` (les 280 lignes du fichier, aucune méthode de
sauvegarde), `ThreatTableEntry` non plus (96 lignes, idem), et les seuls endroits qui
touchent le champ sont `hurt` (`EntityCitizen.java:1415`,
`AbstractEntityMinecoloniesMonster.java:304`), `getThreatTable()` (`:1895`,
`:362`), `callForHelp` (`:1493-1494`) et les AIs de combat. Une entité rechargée
depuis le disque repart donc avec une table vide, exactement comme ici. Le seul écart
qui reste est celui du **moment** où la table est perdue (déchargement de chunk côté
Java, changement de propriétaire côté port), pas du fait qu'elle le soit.

---

## 2. La table ne peut pas tuer, donc `onTargetDied` reste dehors

**Voulu.** `TargetAI.java:56-60` appelle `onTargetDied(target)` : expérience
(`MeleeCombatAI.java:436`), statistiques du hut (`:440`), saturation (`:445`).

**Ce que le SDK offre.** Rien pour `hurt` ni pour `set_health` — c'est le §3 de
`src/entity_ai/MANQUANT.md`, et ce module n'y ajoute rien.

**Fait à la place.** `Target::alive` transporte le fait ; la décision de mort et ses
effets restent à `super::combat`, qui a déjà `Scene::died`.

**Coût.** Nul pour la table : elle ne fait que constater `living_alive`.

---

## 3. Ce qui n'est **pas** un manque

Trois choses qu'on pourrait croire absentes et qui ne le sont pas :

- **Un tirage aléatoire** : la table n'en fait aucun. `adaptTableToThreat` est
  déterministe (`:122-144`) ; l'ordre ne dépend que des valeurs. Aucun champ `*_roll`
  n'est donc nécessaire ici, contrairement au reste de `src/entity_ai`.
- **Le calcul de distance** : `entity_distance_to_sqr` rend un `f64`, exactement ce que
  `distanceToSqr` compare à `MELEE_RANGE` (`:163`). Le port ne le recalcule pas à partir
  des positions de blocs — ce serait jusqu'à deux blocs² faux au seuil.
- **Un tri complet** : Java ne trie pas, il fait remonter une entrée (`:124-143`). Le
  port reproduit la remontée, donc le coût reste celui d'un mob qui prend cinq coups par
  seconde.

---

## 4. Écarts assumés, écrits dans le code

Trois endroits où le port ne fait pas *exactement* ce que fait Java, chacun nommé dans
le module et couvert par un test :

1. **`ThreatTable::purge` n'existe pas en Java.** Java ne purge que l'entrée courante, et
   seulement quand on la lit (`:183-187`) : un cadavre en deuxième position y reste pour
   toujours. Le brief demande une purge ; elle est donc ajoutée **et signalée comme telle**.
2. **`add_to` sature au lieu de déborder.** Java laisse `threat + amount` déborder
   (`ThreatTableEntry.java:43`) ; un dépassement en `i32` enverrait un raider au bas de la
   table pour de bon. Le port borne.
3. **Les refus sont nommés là où Java renvoie `null` ou lève.** `getTarget` rend `null`
   (`:154`), `resetCurrentTargetThreat` lève `IndexOutOfBoundsException` sur une table vide
   (`:222`). Le port rend un `Result<_, Refusal>` ; c'est plus strict, jamais plus permissif.
