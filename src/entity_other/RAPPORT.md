# RAPPORT — `src/entity_other/`

Les trois entités d'effet de MineColonies : la flèche personnalisée, la flèche
enflammée, la potion du druide. Trois classes Java, 404 lignes, et aucune ligne dans le
port avant ce module.

| Mesure | Valeur |
| --- | --- |
| Code (hors tests) | **1 681 lignes** — `mod.rs` 105, `arrow.rs` 580, `fire_arrow.rs` 166, `potion.rs` 830 |
| Tests | **1 082 lignes, 46 tests** |
| Java couvert | **404 lignes** — `CustomArrowEntity` 191, `DruidPotionEntity` 177, `FireArrowEntity` 36 |
| Densité | 4,16 lignes de port par ligne de Java (`combat_threat` : 5,2 ; `entity_ai/threat` : 3,6) |
| `unwrap()` / `expect()` / `panic!` hors tests | **aucun** |
| Compilation lancée par moi | **aucune** — voir §7 |
| Fichiers touchés hors de `src/entity_other/` | **aucun** |

> Le brief visait 600-900 lignes. Le module en fait 1 681, et c'est la traçabilité qui
> fait la différence : chaque règle porte sa ligne Java (règle 3), chaque refus porte
> son nom **et** sa source, et chaque constante est un `Tuned`/`TunedF` qui garde son
> `fichier.java:ligne` à côté de sa valeur. À 4,16 lignes de port par ligne de Java, le
> module est dans la fourchette des voisins. Les 46 tests font le reste.

---

## 1. Deux prémisses de la mission sont fausses, et le code le dit

### 1.1 « la flèche enflammée : la durée de feu, ce qu'elle allume, et le refus quand la cible est immunisée »

**Faux, et le fichier fait 36 lignes.** `FireArrowEntity` surcharge **deux** méthodes et
rien d'autre :

| Ligne | Ce qu'elle fait |
| --- | --- |
| `:27` | `setPos(shooter.getX(), shooter.getEyeY() - 0.1F, shooter.getZ())` |
| `:34` | `return new ItemStack(ModItems.firearrow, 1)` |

Il n'y a **aucun** `setSecondsOnFire`, **aucun** test d'immunité, **aucune** durée de
feu dans les 36 lignes. Le feu est posé par les **appelants** :
`arrowEntity.setSecondsOnFire(10)` (`RaiderRangedAI.java:116`, dans la branche « cible
volante », avec `setBaseDamage(10)` juste après, `:117`) et
`ItemPharaoScepter.java:142`. L'immunité est une propriété du **type** de l'entité, lue
par le moteur (`entity_fire_immune`, `host/entities.rs:496`), et l'écriture du feu
existe (`entity_set_remaining_fire_ticks`, `host/entities.rs:957`).

**Ce que le port en a fait.** [`fire_arrow`] porte les deux lignes qui existent, et
§6 ci-dessous dit que le feu et l'immunité ne sont pas de ce module. Fabriquer un refus
d'immunité ici aurait été une règle inventée : le Java n'en a pas.

### 1.2 « la flèche personnalisée : ce qu'elle emporte (effet, puissance, durée) »

**Faux : elle n'emporte aucun effet.** `CustomArrowEntity` porte une `baseDamage`, deux
drapeaux (`armorPiercePlayer` `:39`, `waterInertia` `:44`) et un rappel (`:49`). Un
effet sur une flèche est celui d'une flèche **trempée**, appliqué par vanilla dans son
propre `onHitEntity` — donc hors de cette classe. Les deux durées de `tick()` sont
celles de **la flèche** : 200 ticks de vol (`:29`) et 40 au sol (`:34`).

**Ce que le port en a fait.** [`arrow::Blow`] porte les dégâts et la source ; la durée
est [`arrow::Expiry`]. Aucun effet n'est inventé, et `MANQUANT.md` M-5 dit où vivrait
celui d'une pile.

### 1.3 Ce que la mission dit de juste, et qui manquait vraiment

`DruidPotionEntity` **n'était nulle part** : `grep -rn "DruidPotion" src/` ne rendait
qu'une ligne de `src/entity_ai/MANQUANT.md:72`, qui le cite comme une primitive
manquante (« `DruidPotionEntity.throwPotionAt(...)` (`DruidCombatAI.java:162`) »). Les
deux flèches n'apparaissaient pas non plus. La mission est donc exacte sur le fond :
les trois fichiers étaient neufs.

---

## 2. Ce que le module ajoute, méthode par méthode

| Java | Lignes | Ici | Ce qui est décidé |
| --- | --- | --- | --- |
| `CustomArrowEntity.java:29`, `:34` | 2 | [`arrow::MAX_LIVE_TIME`], [`arrow::GROUND_LIVE_TIME`] | 200 ticks de vol, 40 au sol |
| `:145-160` | 16 | [`arrow::Arrow::should_fall`], [`arrow::Arrow::fall_aabb`] | la chute, et la boîte de 0,06 dans la forme de l'hôte |
| `:177-189` | 13 | [`arrow::expiry`], [`arrow::Arrow::tick`], [`arrow::Tick`] | l'ordre des deux tests, leur stricte, la remise à zéro du compteur de sol |
| `:88-95`, `:120` | 9 | [`arrow::compensated_base`], [`arrow::compensated_damage`], [`arrow::arrow_damage`] | la division qui annule la vitesse, et le `ceil(clamp(…))` de vanilla |
| `:97-115` | 19 | [`arrow::Arrow::on_hit_entity`] → [`arrow::Blow`], [`arrow::Pierce`], [`arrow::ArrowSource`] | le `hurt` perce-armure avant le coup vanilla, la base vidée puis restaurée |
| `:121-124`, `:132-143` | 8 | [`arrow::Arrow::set_on_hit_callback`], [`arrow::Arrow::answer_callback`], [`arrow::Callback`] | le rappel offert une fois, effacé seulement sur `true` |
| `:71-83` | 6 | [`arrow::Arrow::set_water_inertia`] | l'inertie, réglable, sans contrôle |
| `:163-172` | 10 | [`arrow::saves`], [`arrow::discards_on_load`] | jamais sauvegardée, jetée au chargement |
| `FireArrowEntity.java:23-28` | 6 | [`fire_arrow::place`], [`fire_arrow::Shooter`], [`fire_arrow::Refusal`] | la position de naissance, et le refus quand il n'y a pas de lanceur |
| `:30-35` | 6 | [`fire_arrow::pickup_item`] | la pile laissée, lue dans [`crate::items`] |
| `DruidPotionEntity.java:76-78` | 3 | [`potion::Owner`], [`potion::Refusal`] | les quatre cas du propriétaire, les trois refus nommés |
| `:79`, `:31`, `:36` | 3 | [`potion::splash_box`], [`potion::potion_box`], [`potion::overlaps`] | la boîte 4×2×4, son asymétrie en `y`, le contact de face exclu |
| `:85`, `:87-88`, `:90` | 5 | [`potion::resolve`], [`potion::falloff`], [`potion::distance_sq`] | la mort, la portée de quatre, l'atténuation linéaire |
| `:91-94` | 4 | [`potion::resolve`] | la touche directe à `1.0`, **à l'intérieur** du test de portée |
| `:95-114` | 20 | [`potion::Touch`], [`potion::Skip`] | les deux branches par effet, l'ordre entité-puis-effet, les trois refus |
| `:149-169` | 21 | [`potion::throw_at`] → [`potion::Shot`] | l'origine, la visée depuis les pieds, l'arc, le son |
| `:126-136` | 11 | [`potion::Owner`] | le `getOwner()` rétréci, avec ses deux sorties distinctes |
| `EntityInitializer.java:189`, `:196`, `:203` | 3 | [`FIRE_ARROW_TYPE`], [`NORMAL_ARROW_TYPE`], [`DRUID_POTION_TYPE`] | les trois ids, croisés avec [`crate::render::entities`] |

**Ce qui n'a pas été dupliqué, et où c'est :**

| Question | Module existant |
| --- | --- |
| la durée d'effet, l'imprécision et la portée du druide | [`crate::entity_ai::combat`] (`druid_effect_duration`, `druid_inaccuracy`, `druid_attack_distance`) |
| le prédicat de sélection du druide | [`crate::entity_ai::combat::guard_attackable_target`], alimenté par [`crate::combat_threat::gate::AttackSubject`] — passé en `wants`, jamais recomposé |
| le métier du propriétaire | [`crate::entity_ai::facts::JobKind`] (`Druid`) |
| l'état « citoyen non câblé » | [`crate::entity::data::Citizen::check`], qui l'autorise — c'est `potion::Owner::Unwired` |
| l'id de l'item `firearrow` | [`crate::items`] (`require`, `full_id`) |
| les trois ids d'entité | [`crate::render::entities`] (croisés par un test, pas réécrits) |
| le type de dégât d'une flèche | `minecraft:arrow`, seule valeur écrite à la main, dérivée et documentée |
| les constantes avec leur ligne | [`crate::entity_ai::facts::Tuned`] / [`TunedF`] |

**Les deux autres voisins ont été lus et n'ont rien prêté — et c'est une mesure, pas un
oubli.** `crate::entity_mobs` porte l'état d'un **raider** : [`crate::entity_mobs::life`]
tient `Life`, `Removal` et `Death`, dont les trois parlent d'inscription à une colonie et
d'un livre d'événements, ce qu'une flèche n'a pas. Son helper de boîte,
`life::aura_box` (`entity_mobs/life.rs:808`), fait `expandTowards` — la **seule** face
maximale grandit — alors que `:79` de la potion fait `inflate`, les six faces : les
confondre aurait fait chercher la potion sept blocs derrière elle. `crate::combat_threat`
ne prête que [`crate::combat_threat::gate::AttackSubject`], et c'est bien par là que passe
le prédicat du druide (ci-dessus), pas par une copie.

---

## 3. Les quatre défauts du Java, gardés et nommés

Un port qui « corrige » change le mod. Les quatre sont conservés, testés, et nommés.

### 3.1 `MAX_DISTANCE = 16.0` se compare à une distance **au carré**

`:41` déclare `16.0D`, `:88` écrit `distanceSq < MAX_DISTANCE`. La portée réelle est
donc **quatre blocs**, pas seize, et le nom ment. `FALLOFF_DIVISOR` (`:90`) vaut
également quatre, mais c'est un **littéral distinct** : changer l'un ne changerait pas
l'autre.

Test : `the_range_is_four_blocks_because_sixteen_is_squared` (3,9 pris, 4,0 refusé).

### 3.2 `MIN_DURATION = 20` n'est lu nulle part

`:46` déclare la constante, et `grep -rn "MIN_DURATION" src/main/java/` ne rend **que
la déclaration**. `(int)(d1 * durée)` (`:106`) peut donc rendre **zéro** tick, et
`living_add_effect` accepte une durée nulle (`host/living.rs:347-356` : « the duration
is -1 (infinite) or ticks »). Une cible prise au bord de la zone reçoit un effet de zéro
tick — c'est-à-dire rien, avec un paquet d'effet.

Test : `a_timed_effect_at_the_edge_of_the_splash_lasts_zero_ticks` (2,5 ‰ × 200 = 0,5
tronqué à 0).

### 3.3 Les dégâts perce-armure dépendent de la vitesse, exactement ce que la classe annule

`:94` divise `baseDamage` par la vitesse, `:112` lit `getBaseDamage()` **réduit** pour
le `hurt` du joueur, et `:120` ne restaure qu'après. Un joueur encaisse donc
`base / vitesse` — la valeur dépendante de la vitesse — tandis qu'un zombie encaisse
`ceil(base)` par le chemin vanilla. **Le drapeau « perce-armure » est le seul chemin qui
n'a pas la compensation.**

Test : `the_pierce_damage_is_the_speed_scaled_value_and_that_is_java_s_defect`
(20 à la vitesse 4 donne 5 au joueur et 20 au zombie).

### 3.4 `setOwner(@Nullable)` déréférence son argument

`FireArrowEntity.java:24` annote le paramètre `@Nullable`, `:27` écrit
`shooter.getX()` sans test. Remettre l'owner à `null` — ce que le moteur fait quand un
lanceur disparaît — lève un `NullPointerException`. Le port refuse par
[`fire_arrow::Refusal::NoShooter`] et **ne déplace pas** la flèche.

Test : `a_fire_arrow_without_a_shooter_refuses_instead_of_throwing_null`.

### 3.5 Deux détails de géométrie qui ne sont écrits nulle part

- La potion naît à `thrower.getY() + 1` (`:155`) mais la visée se calcule depuis
  `thrower.getY()` (`:162-164`) : **le vecteur ne part pas du point de naissance**. La
  potion vole un bloc plus haut que la ligne visée.
- La boîte de l'éclaboussure va de `y - 2` à `y + 2.25` : la boîte de l'entité
  (0,25 de haut, `EntityInitializer.java:207`) n'est pas centrée en `y`, donc
  `inflate(4, 2, 4)` n'est pas symétrique.

Tests : `the_aim_starts_from_the_feet_while_the_potion_starts_one_block_higher`,
`the_splash_box_is_four_by_two_by_four_and_reaches_further_up`.

---

## 4. L'inventaire, classe par classe

| Classe / méthode du Java | Entrée | Où |
| --- | --- | --- |
| `CustomArrowEntity` (champs `:29-49`) | **oui** | [`arrow::Arrow`], 8 tests |
| `doPostHurtEffects` (`:56-61`) | **non — rien à porter** | un `super` + un `TODO` de Java : la méthode ne fait que déléguer |
| `onHitBlock` (`:—`) | **non — absent de Java** | la classe ne surcharge pas le toucher de bloc : ce qu'une flèche laisse sur un bloc n'est pas une règle du mod |
| `getAddEntityPacket` (`:63-68`) | **non — réseau** | paquet d'apparition, sans règle |
| `getWaterInertia` / `setWaterInertia` (`:70-83`) | **oui** | [`arrow::Arrow::water_inertia`], `set_water_inertia` |
| `onHitEntity` (`:85-125`) | **oui** | [`arrow::Arrow::on_hit_entity`] → [`arrow::Blow`], 6 tests |
| `setOnHitCallback` (`:127-135`) | **oui** | `set_on_hit_callback`, `answer_callback` |
| `setPlayerArmorPierce` (`:137-143`) | **oui** | `set_player_armor_pierce` (sans argument, comme Java) |
| `shouldFall` (`:145-160`) | **oui** | `should_fall` + `fall_aabb` |
| `save` / `load` (`:162-172`) | **oui** | [`arrow::saves`], [`arrow::discards_on_load`] |
| `tick` (`:174-190`) | **oui** | [`arrow::expiry`], [`arrow::Tick`], 4 tests |
| `FireArrowEntity.setOwner` (`:23-28`) | **oui** | [`fire_arrow::place`] |
| `FireArrowEntity.getPickupItem` (`:30-35`) | **oui** | [`fire_arrow::pickup_item`] |
| `DruidPotionEntity.SPLASH_SIZE/HEIGTH/MAX_DISTANCE/MIN_DURATION` (`:31-46`) | **oui** | 4 constantes `Tuned`/`TunedF`, `MIN_DURATION` déclarée morte |
| `setEntitySelectionPredicate` (`:64-71`) | **oui** | le paramètre `wants` de [`potion::resolve`] |
| `applySplash` (`:73-120`) | **oui** | [`potion::resolve`] → [`potion::Answer`], 9 tests |
| `getOwner` (`:122-136`) | **oui** | [`potion::Owner`] (4 cas), [`potion::Refusal`] (3 noms) |
| `throwPotionAt` (`:138-169`) | **oui** | [`potion::throw_at`] → [`potion::Shot`], 5 tests |
| `getAddEntityPacket` (`:171-176`) | **non — réseau** | comme la flèche |
| `ThrownPotion.applySplash` de **vanilla** | **remplacé** | c'est le point : la surcharge supprime l'éclaboussure vanilla, cf. §3.2 |
| `ModEntities.DRUID_POTION`, `FIREARROW`, `MC_NORMAL_ARROW` | **oui** | 3 constantes d'id, croisées avec `render::entities` |
| `DruidCombatAI.doAttack` (dé, tables) | **non — `entity_ai`** | `MANQUANT` n'en parle pas : les tables sont recopiées ici parce que la potion est leur seul consommateur, le dé reste à l'IA |
| l'utilisation des flèches par les gardes | **non — `entity_ai`** | `RangeCombatAI.calculateDamage` n'est pas porté ; mon [`arrow::Callback`] lui donne ce qu'il lira |

---

## 5. Les 46 tests, par groupe

### La flèche personnalisée — 18

| Test | Ce qu'il prouve |
| --- | --- |
| `the_two_lifetimes_are_ten_and_two_seconds_with_their_lines` | les deux `Tuned` valent 200 et 40 et portent `:29`, `:34` |
| `an_arrow_in_flight_dies_on_its_two_hundred_and_second_tick` | 201 ticks vivants, 202ᵉ appel refusé (`:177`, `>` strict, test avant incrément) |
| `an_arrow_in_the_ground_dies_after_forty_ticks_of_ground_time` | 41 ticks au sol vivants, puis `Stuck` (`:183`) |
| `the_flight_lifetime_is_checked_before_the_ground_one` | une flèche qui a dépassé les deux est « trop vieille », pas « plantée » |
| `the_ground_counter_restarts_at_zero_when_the_arrow_leaves_the_ground` | 10 ticks au sol puis 1 en l'air : compteur à 0 |
| `the_compensation_gives_back_the_damage_the_ai_set` | 10 à la vitesse 4 vaut 40 en vanilla et 10 ici ; trois vitesses, trois fois 7 |
| `a_motionless_arrow_deals_nothing_at_all` | `if (f != 0)` sauté ⇒ `ceil(0 × base) = 0` : une flèche plantée ne frappe pas |
| `a_speed_under_the_float_floor_is_no_speed` | `(float) 1e-50` vaut 0 : la branche « pas de division » est prise |
| `an_armour_piercing_arrow_hurts_a_player_before_the_vanilla_blow` | l'ordre `hurt` → base à 0 → `super` → restauration |
| `an_armour_piercing_arrow_leaves_other_targets_to_vanilla` | `instanceof Player` : un zombie prend le coup vanilla, une fois |
| `the_pierce_damage_is_the_speed_scaled_value_and_that_is_java_s_defect` | 20/vitesse au joueur, 20 au zombie : le défaut de §3.3 |
| `the_pierce_source_names_the_shooter_or_the_arrow_itself` | les deux branches de `:104-111`, et les trois arguments d'`entity_hurt` |
| `the_hit_callback_fires_once_and_only_when_it_answers_true` | `false` le garde, `true` l'efface, le toucher suivant n'en offre plus |
| `the_callback_sees_the_base_damage_the_ai_set_not_the_reduced_one` | `:120` avant `:121` : le rappel lit 20, pas 5 |
| `a_custom_arrow_is_never_written_and_is_discarded_when_read` | `save` faux, `load` jette |
| `an_arrow_falls_only_from_a_box_that_holds_no_collision` | les trois cas de `shouldFall` + la boîte dans la forme de `level_has_collisions` |
| `the_water_inertia_starts_at_vanilla_s_value_and_the_setter_is_the_only_way` | 0,6 → 0,99, et un drapeau perce-armure sans éteignoir |
| `a_blow_that_neither_pierces_nor_damages_lands_nothing` | `lands()` : une flèche à l'arrêt ne touche pas |

### La flèche enflammée — 4

| Test | Ce qu'il prouve |
| --- | --- |
| `a_fire_arrow_is_born_at_the_shooter_s_eyes_minus_a_tenth` | `:27`, et que `(double) 0.1F` n'est pas `0.1` |
| `a_fire_arrow_without_a_shooter_refuses_instead_of_throwing_null` | le refus nommé du défaut §3.4 |
| `a_fire_arrow_leaves_exactly_one_of_the_mods_firearrows` | `:34`, et l'id vient de [`crate::items`], pas d'une chaîne recopiée |
| `a_fire_arrow_obeys_the_custom_arrow_s_lifetimes` | l'héritage de `:16` : mêmes 201 ticks, même `TooOld` |

### La potion : la zone — 4

| Test | Ce qu'il prouve |
| --- | --- |
| `the_splash_box_is_four_by_two_by_four_and_reaches_further_up` | quatre, deux, quatre — et 2,0 en dessous contre 2,25 au-dessus |
| `the_entity_box_is_centred_horizontally_and_sits_on_its_position` | la boîte vanilla de 0,25 : centrée en x/z, assise en y |
| `a_target_whose_box_only_touches_the_splash_box_is_not_in_it` | le contact de face n'intersecte pas (comparaisons strictes) |
| `the_height_of_the_splash_is_two_below_and_two_and_a_quarter_above` | trois cas de hauteur, dont une tête à 62,5 encore dedans |

### La potion : qui est touché — 10

| Test | Ce qu'il prouve |
| --- | --- |
| `the_three_non_druid_owners_get_no_splash_at_all` | les trois sorties de `:76-78`, nommées ; aucune éclaboussure vanilla |
| `a_dead_target_is_skipped_before_the_range_is_even_read` | `:85` passe avant `:88` : morte **et** hors portée ⇒ « morte » |
| `the_range_is_four_blocks_because_sixteen_is_squared` | 3,9 pris, 4,0 refusé ; et `MAX_DISTANCE = FALLOFF_DIVISOR²` |
| `the_falloff_is_one_at_the_potion_and_half_at_two_blocks` | `1 - sqrt(d²)/4`, et reste positif jusqu'au bord |
| `a_timed_effect_at_the_edge_of_the_splash_lasts_zero_ticks` | §3.2 : la troncature à zéro, et `MIN_DURATION` inutilisée |
| `an_instant_effect_ignores_its_duration_and_takes_the_factor` | `:100-103` : 200 ticks d'instance ⇒ une application instantanée |
| `a_direct_hit_takes_the_full_strength_but_never_outside_the_range` | `d1 = 1,0` sur la touche directe, **dans** le test de portée |
| `the_effects_fall_entity_by_entity_then_effect_by_effect` | l'ordre `(A,e1),(A,e2),(B,e1),(B,e2)` — l'entité est la boucle extérieure |
| `the_predicate_can_refuse_one_effect_and_let_the_other_through` | `:98` reçoit l'effet : le tri est par couple (entité, effet) |
| `a_timed_effect_keeps_the_flags_of_its_instance_and_the_icon_follows_visibility` | `:107-111` : `ambient`, `visible`, et `show_icon = visible` |

### La potion : le jet — 5

| Test | Ce qu'il prouve |
| --- | --- |
| `the_potion_is_born_one_block_above_the_thrower_s_feet` | `:155`, `power`, `inaccuracy`, et le son aux pieds (`:157`) |
| `the_aim_starts_from_the_feet_while_the_potion_starts_one_block_higher` | §3.5 : le vecteur ne part pas du point de naissance |
| `the_arc_grows_with_the_horizontal_distance_only` | `0,2 ×` une distance **horizontale** ; une cible haute ne change que `y` |
| `a_vertical_target_movement_is_ignored_while_a_horizontal_one_moves_the_aim` | `:159-164` : mouvement dans `x`/`z`, jamais dans `y` |
| `the_throw_pitch_runs_from_point_eight_to_one_point_two` | `0,8 + roll × 0,4`, `nextFloat()` dans [0, 1) |

### Le module — 5

| Test | Ce qu'il prouve |
| --- | --- |
| `the_three_entity_types_are_the_ones_java_registers` | les trois ids **et** le fait que `render::entities` les connaît |
| `every_name_the_module_can_produce_is_namespaced_and_unique` | 13 noms, tous `entity_other.*`, aucun doublon |
| `every_refusal_can_name_the_java_line_that_decides_it` | 8 refus, 8 lignes |
| `the_druid_tables_are_four_support_and_two_adverse_effects` | les 6 effets, leurs constantes Java, et `Heal` seul instantané |
| `the_splash_lists_each_target_once_even_with_three_effects` | trois effets sur une cible = une cible ; la morte n'en est pas une ; et `Owner::is_druid` |

**Total : 18 + 4 + 4 + 10 + 5 + 5 = 46.** Le compte exact est
`grep -c "#\[test\]" tests.rs` : **46**. Chaque attente cite la ligne Java qui la
tranche ; aucun test n'a été écrit pour faire passer le code.

---

## 6. Ce que je n'ai **pas** pu vérifier, en le disant

### 6.1 Cinq règles vanilla dont le module dépend, et qui ne sont pas dans cet arbre

Ces règles sont nécessaires pour que les lignes de `minecolonies-src` veuillent dire
quelque chose, mais le code de Minecraft n'est pas sur cette machine : je les nomme par
classe et méthode, **jamais par ligne**, et elles sont signalées là où elles servent.

| Règle | Où elle est utilisée | Ce que le port en fait |
| --- | --- | --- |
| `AbstractArrow.onHitEntity` : `ceil(clamp(f × base, 0, i32::MAX))` | [`arrow::arrow_damage`] | le plafond est `i32::MAX as f64`, nommé (`DAMAGE_CAP`) |
| `AbstractArrow.tick` : `inGroundTime = 0` hors du sol | [`arrow::Arrow::tick`] | la remise à zéro est portée, citée par méthode |
| `AbstractArrow.findHitEntity` / `leftOwner` : le lanceur n'est pas une cible | **rien** | `MANQUANT` M-4 : le SDK n'a ni read ni write de `leftOwner` |
| `LivingEntity.isAffectedByPotions` : l'inverse d'un cadavre | [`potion::Candidate`] | un **fait** fourni ; `MANQUANT` M-1, avec le piège de l'homonyme |
| `MobEffect.isInstantenous` / `InstantenousMobEffect` | [`potion::EffectKind::is_instant`] | à la main pour six effets ; `MANQUANT` M-2 |
| `MobEffectInstance(5 args)` : `showIcon = visible` | [`potion::Touch::Timed::show_icon`] | recopié, cité par constructeur |

**Conséquence assumée** : si l'une de ces six lectures est fausse, le test qui la
vérifie est faux **de la même façon** — il épingle la lecture, pas le jeu. Les trois
premières se rattrapent en lisant le SDK (`entity_hurt`, `projectile_set_owner` citent
`leftOwner` et le plafond des dégâts) ; les trois suivantes ne se rattrapent qu'en jeu.

### 6.2 Aucune compilation

Voir §7. Le module n'est **pas** vérifié à la compilation. Ce que j'ai fait à la place :
relecture ligne à ligne contre les signatures réelles de `Tuned`/`TunedF`
(`entity_ai/facts.rs:41-86`), `EntityId` (`entity_ai/threat.rs:110`), `JobKind`
(`entity_ai/facts.rs:106-143`), `items::{get, require, full_id, Refusal}`
(`items/mod.rs:740-770`, `:285-305`), `render::entities::renderer_for`
(`render/entities.rs:513`).

Les points que je soupçonne le plus, s'il y a du rouge, dans l'ordre :

1. `fire_arrow.rs:47-50` — `TunedF::new(EYE_DROP as f64, …)` : un `as` `f32`→`f64`
   dans un initialiseur `const`. C'est stable, mais c'est le seul endroit du module où
   une conversion se fait à la compilation ;
2. `tests.rs` — `SUPPORT_EFFECTS.map(EffectKind::java)` : `map` sur un tableau avec une
   méthode `const fn` en argument. Si ça râle, `[EffectKind::java(SUPPORT_EFFECTS[0]),
   …]` marche toujours ;
3. `potion.rs` — `Skip::target` et `Touch::target`/`effect`/`name`/`source` sont
   **non-`const`** exprès (leurs porteurs contiennent un `f64`) ; si l'un d'eux est
   resté `const`, c'est là ;
4. `mod.rs:88-96` — les `pub use` avec deux `Refusal` renommés
   (`FireArrowRefusal`, `PotionRefusal`) : un oubli de renommage serait une collision ;
5. `tests.rs` — les `assert_eq!` sur des `[f64; 3]` (`falling.aim == still.aim`) : les
   deux valeurs viennent du même calcul, donc l'égalité exacte tient ; les comparaisons
   de constantes (`MAX_DISTANCE == FALLOFF_DIVISOR²`) sont exactes aussi (16,0).

### 6.3 Ce que le module ne peut pas garantir, et qui n'est pas un oubli

- **« pas de dégâts au lanceur »** n'est pas décidé (`MANQUANT` M-4) : la règle est
  vanilla, et le SDK n'expose pas `leftOwner`.
- **le montant d'un effet instantané** n'est pas calculé (`MANQUANT` M-3) : la formule
  appartient à `HealEffect`/`HarmEffect`.
- **`applySplash` est une intention** : `living_add_effect` peut répondre « rien n'a
  changé » (`MANQUANT` M-7).
- **le feu et l'immunité au feu** ne sont pas dans ce module (§1.1) : ni dans le Java,
  ni inventés ici.
- **la boîte est la requête de l'appelant** : `resolve` reçoit la liste que le moteur a
  rendue et ne refait pas le filtre de `:80`. Une entité passée à tort est traitée si
  elle est à moins de quatre blocs, **même trois blocs au-dessus** de la potion — ce
  que la boîte interdit. `splash_box` et `overlaps` donnent de quoi remplir la requête
  correctement, et c'est le seul endroit où la justesse dépend de l'appelant sans que
  le module puisse la vérifier.

---

## 7. Je n'ai pas compilé — conflit d'instructions, tranché pour la sécurité

**Ma consigne de mission dit** : « Tu ne lances AUCUNE compilation. L'orchestrateur
compile et te renverra les erreurs exactes. Un build lancé par toi met la machine en
famine E/S : elle a déjà gelé deux fois comme ça. »

**`AGENTS.md` du dépôt dit** : « Tu peux et tu DOIS vérifier ton travail toi-même —
`ssh deb '/home/zaccou/bin/port-check <ton_module>'` … Tu n'as pas fini tant que ce
n'est pas vert. »

J'ai suivi la consigne de mission : la famine E/S a déjà gelé l'hôte deux fois
(mémoire, 13/11/2026), et le risque est concret. **Conséquence : le module n'est pas
vérifié à la compilation.** Les cinq points de §6.2 sont mes doutes, classés par
probabilité.

**À lancer par l'orchestrateur** : `port-check entity_other`, puis
`cargo test -j 2 entity_other` — 46 tests attendus, aucun ne demande d'hôte ni de
monde : `entity_other` est, avec `entity_ai` et `combat_threat`, un des rares modules
entièrement testables sans partie.
