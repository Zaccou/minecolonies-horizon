# MANQUANT — `src/entity_other/`

Ce que les trois entités d'effet veulent faire et que le SDK ne permet pas, avec ce
qui a été fait à la place et ce que cela coûte. Mesuré le 23/11/2026 contre
`.horizon/sdk/api/crates/` (build `4dc6455d4a67`, celui de
`[package.metadata.horizon] sdk`).

Sept entrées. Aucune ne bloque les règles portées : chacune coûte une **lecture** que
l'appelant doit faire, ou une **écriture** qu'il doit composer de deux appels.

---

## M-1 — « cette entité est-elle affectable par une potion ? »

**Voulu.** `if (livingentity.isAffectedByPotions())` (`DruidPotionEntity.java:85`).

**Ce que le SDK offre — et le piège.** Rien sous ce nom, et une **homonyme
trompeuse** :

| Méthode | Ce qu'elle est vraiment | Où |
| --- | --- | --- |
| `living_potion_affected(living, effect)` | `LivingEntity.hasEffect(effect)` — « porte déjà **cet** effet » | `host/living.rs:44` |
| `living_alive(living)` | `LivingEntity.isAlive` | `host/living.rs:123` |
| `entity_is_valid(entity)` | `Entity.isValid` | `host/entities.rs:41` |
| `living_health(living)` | `LivingEntity.getHealth` | `host/living.rs:102` |

Un appelant qui prend `living_potion_affected` pour la question de Java filtre sur
l'effet au lieu de filtrer sur la mort : il ne soigne personne qui porte déjà
l'effet, et il soigne les cadavres. La confusion est silencieuse.

**Fait à la place.** [`Candidate::affected_by_potions`] est un **fait fourni par
l'appelant**, que `living_alive` et `entity_is_valid` composent sans ambiguïté.

**Coût.** Un appelant qui passe `true` sans lire fait éclabousser les cadavres.
`RAPPORT.md` §6 le dit comme la seule entrée qui peut changer le comportement si elle
est mal remplie.

---

## M-2 — `MobEffect.isInstantenous()`

**Voulu.** `if (effect.isInstantenous())` (`:100`) : la branche instantanée, où la
durée de l'instance n'est jamais lue.

**Ce que le SDK offre.** Aucune méthode `effect_*` de `host/` ne dit si un effet est
instantané. `EffectKey` porte `category` (`entity/effect_category.rs:15-21` :
bénéfique / néfaste / neutre), ce qui ne distingue **pas** un soin instantané d'une
régénération.

**Fait à la place.** [`EffectKind::is_instant`] répond à la main pour les six effets
du druide, et `Heal` est le seul vrai.

**Coût.** `EffectKind` est **fermé** : une potion qui porte un autre effet ne peut pas
entrer. Un appelant qui veut lancer `HARM` (instantané aussi, absent des deux tables
du druide) n'a pas de variante. Ouvrir l'ensemble demande deux choses que le SDK n'a
pas : une classification lisible côté hôte, et une clé de registre constructible
(`EffectKey` est un créneau rendu par l'hôte, `content/registry_keys.rs:323-339`).

---

## M-3 — `applyInstantenousEffect(...)`

**Voulu.** `effect.applyInstantenousEffect(this, this.getOwner(), livingentity,
effectinstance.getAmplifier(), d1)` (`:102`).

**Ce que le SDK offre.** Les deux moitiés, mais pas l'appel :

| Besoin | Primitive | Où |
| --- | --- | --- |
| soigner | `living_heal(living, amount)` | `host/living.rs:452` |
| blesser | `entity_hurt(entity, damage_type, amount, direct, causing)` | `host/entities.rs:693` |
| ajouter un effet | `living_add_effect(living, &ActiveEffect)` | `host/living.rs:357` |

**Fait à la place.** [`Touch::Instant`] nomme la cible, l'effet, l'amplificateur et
l'atténuation `d1` — les quatre arguments de Java — et **ne calcule pas le montant**.

**Coût.** Le montant (`4 << amplifier` pour un soin, `6 << amplifier` pour une
blessure, fois `d1`) appartient à `HealEffect` / `HarmEffect` de vanilla, qui ne sont
pas dans cet arbre : le calculer ici serait une valeur sans ligne au-dessus. L'appelant
le fait, ou l'oublie — et une potion instantanée qui ne fait rien ne se distingue pas
d'un refus.

---

## M-4 — `leftOwner`, donc « pas de dégâts au lanceur »

**Voulu.** Qu'une flèche ne touche pas celui qui l'a lancée. **Ce n'est écrit nulle
part dans les 191 lignes** de `CustomArrowEntity` : c'est `AbstractArrow.findHitEntity`
qui écarte le propriétaire tant que `leftOwner` est faux, et `Projectile.canHitEntity`
qui s'en sert.

**Ce que le SDK offre.** Rien pour ce champ. `projectile_set_owner`
(`host/projectiles.rs:96-105`) le dit explicitement : « Does not touch `leftOwner` ».
Aucune méthode `projectile_left_owner` n'existe, et `ProjectileRef` n'a aucun read de
ce genre.

**Fait à la place.** Rien. [`arrow::Arrow::on_hit_entity`] prend la cible **déjà
résolue** par le moteur : si le moteur livre le lanceur, la flèche le frappe.

**Coût.** **C'est un écart de comportement réel, pas une frontière.** Le port ne peut
pas garantir « pas de dégâts au lanceur » et ne fait pas semblant : la règle n'est ni
dans les trois fichiers, ni exécutable avec le SDK. Il faudrait soit un read de
`leftOwner`, soit que l'appelant tienne lui-même le drapeau et écarte la cible.

---

## M-5 — les effets portés par la pile

**Voulu.** `applySplash(List<MobEffectInstance> effects, …)`, où la liste vient de la
pile : `PotionUtils.setCustomEffects(stack, …)` (`DruidCombatAI.java:161`), lue
par `ThrownPotion.getItem()`.

**Ce que le SDK offre.** `ItemStack` est opaque côté effets : `item_resource_*`
(`host/items.rs:172-210`) lit les composants d'une pile ressource, pas les effets
personnalisés d'une potion. `PotionUtils` n'a pas d'équivalent.

**Fait à la place.** [`Carried`] est **donné en argument** : effet, durée,
amplificateur et les deux drapeaux visuels. Le module ne décompose aucune pile.

**Coût.** Le port ne sait pas lire une potion. L'appelant qui construit le
`ItemStack` connaît déjà ses effets (c'est `DruidCombatAI.doAttack` qui vient de les
poser) : il les passe. Une potion trouvée dans un coffre, elle, ne peut pas être
lancée par ce module sans que quelqu'un décompose la pile.

---

## M-6 — `shoot(x, y, z, velocity, inaccuracy)`

**Voulu.** La direction du jet est **calculée** (`:162-167`), pas déduite d'une
rotation : `shoot` normalise `(x, y + 0.2·distance, z)`, la multiplie par `velocity` et
ajoute un bruit d'`inaccuracy`.

**Ce que le SDK offre.**

| Primitive | Ce qu'elle fait | Ce qui manque |
| --- | --- | --- |
| `spawn_projectile_from_rotation(owner, type, stack, offset, power, inaccuracy)` (`host/projectiles.rs:33-40`) | crée le projectile **à partir de la rotation du lanceur** | la direction calculée ; elle n'est lue que sur l'owner |
| `entity_set_velocity(entity, velocity)` (`host/entities.rs:706`) | écrit la vitesse | le bruit d'`inaccuracy` (un tirage du projectile) |

La doc de `spawn_projectile_from_rotation` accepte bien « potion … or a registered mod
thrown type » — donc `minecolonies:druidpotion` est dans la liste — mais la direction
reste celle du regard.

**Fait à la place.** [`Shot`] rend `spawn`, `aim`, `power` et `inaccuracy` séparément :
l'appelant peut créer le projectile puis écrire `aim / |aim| × power` par
`entity_set_velocity`.

**Coût.** L'`inaccuracy` n'a pas de primitive : sans elle le jet est **trop précis**.
Le bruit de vanilla (`shoot` tire trois gaussiiennes, une par axe) n'est pas porté ici
parce qu'il demande trois tirages que le port ne possède pas — le jour où l'appelant
les fournit, la formule est de trois lignes dans ce module.

---

## M-7 — `addEffect` répond « rien n'a changé »

**Voulu.** Savoir qu'une potion a **agi**.

**Ce que le SDK offre.** `living_add_effect` rend `false` « when the active instance
did not change, as in vanilla's `addEffect` » (`host/living.rs:347-356`) — et une durée
de `0` tick, que [`Touch::Timed`] peut produire, est justement un cas où rien ne
change durablement.

**Fait à la place.** [`Touch`] est une **intention** : le module dit qui reçoit quoi.
Le succès est du côté de l'appelant.

**Coût.** Un journal qui compte les `Touch::Timed` compte des tentatives, pas des
effets posés. C'est le seul endroit du module où « appliqué » n'est pas synonyme de
« appliqué ».

---

## Ce qui n'est **pas** manquant, et qui a été vérifié

Trois choses qu'on aurait pu croire absentes et qui existent, pour qu'aucun d'entre
nous ne les redemande :

- **la question de `shouldFall`** — `level_has_collisions(level, [min_x, min_y, min_z,
  max_x, max_y, max_z])` (`host/levels.rs:698`) est exactement « la moitié bloquante de
  `noCollision` », et [`arrow::Arrow::fall_aabb`] rend la boîte dans sa forme ;
- **le son du jet** — `level_play_sound(level, sound, at, source, volume, pitch)`
  (`host/levels.rs:1253`), avec `WITCH_THROW_SOUND`, `sound_at`, `sound_volume` et
  `pitch` dans [`Shot`] ;
- **les dégâts et le feu** — `entity_hurt` (`host/entities.rs:693`) et
  `entity_set_remaining_fire_ticks` (`:957`) : la flèche enflammée n'a donc pas besoin
  d'un refus d'immunité (voir `RAPPORT.md` §1.1), le feu est une écriture qui existe.
