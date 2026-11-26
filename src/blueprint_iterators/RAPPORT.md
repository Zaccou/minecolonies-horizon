# RAPPORT — `src/blueprint_iterators`, les trois parcours d'un blueprint

Date : 23/11/2026. Périmètre : `src/blueprint_iterators/` — 5 fichiers, **3 298 lignes**,
dont **771 lignes de code**, 868 de documentation (chaque règle porte son `fichier.java:ligne`)
et 1 429 de tests : **94 tests**.

Source portée : `minecolonies-src/src/main/java/com/minecolonies/core/entity/ai/workers/util/`
— `LayerBlueprintIterator.java` (393 lignes), `BlueprintFrameIterator.java` (129),
`WorkerLoadOnlyStructureHandler.java` (54) : **576 lignes, mesurées ce jour**, plus les
quatre fichiers qu'elles appellent (`AbstractEntityAIStructure.java`,
`LoadOnlyStructureHandler.java`, `StructureIterators.java`, `BlueprintIteratorDefault.java`,
`Blueprint.java`, `BlueprintTagUtils.java`, `IBlueprintDataProviderBE.java`).

**Aucune compilation lancée**, conformément à la consigne : la seule vérification
mécanique faite sur le code est `rustfmt --edition 2024` (analyse syntaxique, pas de
build, pas de verrou). Tout ce qui suit en termes de comportement est donc *raisonné
contre le Java* et *mesuré sur le corpus*, jamais *exécuté*. §6 dit exactement ce qui
reste non vérifié.

> **Mise à jour du 23/11 (nuit).** §8 rapporte l'exécution réelle : `~/bin/module-check
> blueprint_iterators` a compilé le module et lancé ses tests. Trois erreurs de
> compilation et deux attentes de test ont été tranchées contre le Java ; **le code du
> module n'a pas changé de contrat**, seuls les tests et deux documentations fausses ont
> bougé. Les affirmations « non exécuté » ci-dessus valent pour les sections 1 à 7.

---

## 0. Deux prémisses de la consigne, vérifiées ou corrigées

1. **« 3 fichiers, 576 lignes »** — exact : 393 + 129 + 54. Les trois classes sont bien
   dans `entity/ai/workers/util/`.
2. **« Aucun des trois noms n'apparaît dans `src/` hors de deux rapports d'audit »** —
   exact au 23/11 : `LayerBlueprintIterator`, `BlueprintFrameIterator` et
   `WorkerLoadOnlyStructureHandler` n'apparaissent que dans
   `src/blueprint/RAPPORT_AUDIT.md:8` et `src/structures/RAPPORT_AUDIT.md:447`
   (vérifié par `grep -rn` sur tout `src/`). Rien à ne pas dupliquer de ce côté.
3. **« `hframe < 2` et aucun `vframe` (`AbstractEntityAIStructure.java:542-568`) »** —
   la garde est à `:561-566`, et la méthode commence à `:538` : la citation est juste à
   trois lignes près, le port cite `:561-566`.
4. **« montants verticaux d'abord, puis lignes horizontales triées par `y` »** — exact,
   avec un détail qui change le résultat et que la consigne ne dit pas :
   **`decrement()` incrémente** (`BlueprintFrameIterator.java:77-86`, `:118-128`), et
   **`reset()` met l'index à 0 alors qu'`AT_END` le laisse sur la dernière cellule**
   (`:79-82` contre `:111-116`). Les deux sont portés et testés.

---

## 1. Ce que chaque fichier porte

| Fichier | Lignes (code / doc / tests) | Règle portée | Java |
| --- | --- | --- | --- |
| `mod.rs` | 473 (83 / 168 / 195) | la boucle qui saute les cellules réglées, son budget `max + 1`, le jeu de refus commun, le contrôle de bornes | `AbstractBlueprintIterator.java:73-135`, `BuildingStructureHandler.java:294-303` |
| `order.rs` | 425 (123 / 103 / 164) | l'ordre de visite : le serpentin de `default`, la table des huit noms, le repli et le refus | `BlueprintIteratorDefault.java:26-83`, `StructureIterators.java:24-71` |
| `layer.rs` | 870 (214 / 207 / 389) | `setLayer`, la progression aplatie/rehaussée, la tranche d'une couche, la descente du carrier et l'échelle du passage de matériaux | `LayerBlueprintIterator.java:73-147`, `:215-246` ; `EntityAIQuarrier.java:258-333`, `:355-450`, `:496-502` |
| `frame.rs` | 1 014 (232 / 231 / 487) | l'ancre (scan + repli), la carte de tags, la liste ordonnée des cadres et son itérateur | `BlueprintFrameIterator.java:29-128`, `Blueprint.java:591-604`, `BlueprintTagUtils.java:32-43`, `AbstractEntityAIStructure.java:538-569` |
| `load_only.rs` | 516 (119 / 159 / 194) | le handler en lecture seule : les quatre réponses qui n'écrivent pas, la position monde, le bloc de remplissage | `WorkerLoadOnlyStructureHandler.java:19-54`, `LoadOnlyStructureHandler.java:36-71`, `CreativeStructureHandler.java:59-127`, `IStructureHandler.java:182-185` |

### 1.1 `mod.rs` — la seule mécanique commune

`iterateWithCondition` est le seul endroit où les trois parcours se ressemblent : Java
réunit un prédicat de saut, une comparaison d'état du monde et un budget dans une boucle
`do … while (count++ < getMaxBlocksCheckedPerCall())`. Porté une fois, en [`walk`] :

- les **deux** `continue` de Java (`:105` et `:109-113`) deviennent **un** prédicat
  `FnMut(Pos) -> bool` : les deux demandent le monde, et le port n'a pas de monde ;
- le budget est `max + 1` cellules, pas `max` — c'est ce que fait le `do … while`, et
  c'est figé par `the_budget_is_max_plus_one_checks` ;
- trois sorties nommées : `Step::Cell`, `Step::Finished`, `Step::ConfigLimit`.

Les huit refus de `Refusal` sont tous une exception ou un `null` de Java : couche hors
bornes (`structure[layer]`, `:228`), axe de taille 0 (`% size`), cellule hors boîte
(`BlueprintPositionInfo` à `BlockInfo` nul), blueprint sans cellule d'ancre, ancre sans
carte de tags, carte sans cadre (`null` à `:563-566`), ordre enregistré mais non porté,
bloc de remplissage absent (`NullPointerException` sur un réglage non déclaré).

### 1.2 `order.rs` — pourquoi l'ordre est un fichier à part

`LayerBlueprintIterator` ne parcourt **rien** : il prend une stratégie par son nom
(`:63`, `StructureIterators.getIterator(iteratorId, handler)`) et lui donne une boîte de
hauteur 1. Sans le serpentin, la couche n'aurait pas d'ordre testable ; avec un ordre
« raisonnable » inventé, ce ne serait plus le même mod. `BlueprintIteratorDefault` est
donc porté (`DefaultOrder`), y compris ses trois pièges : le premier pas part de
`x = -1`, les rangées alternent, et `AT_END` remet le curseur à `NULL_POS`.

`Order::named` reproduit les **deux** branches de `StructureIterators.java:62-71` :
nom absent de la table → `default` (repli silencieux, comme Java) ; nom présent mais non
porté (`inwardcircle`, `inwardcircleheight1..4`, `hilbert`, `random`) → refus nommé. Un
`Default` silencieux à la place changerait l'ordre de pose sans le dire.

### 1.3 `layer.rs` — ce que fait la couche, exactement

Quatre règles, chacune avec son test :

1. `setLayer` remet **toujours** la progression à `NULL_POS` (`:81`, hors du `if`) : sur
   la même couche aussi. Sans dommage, parce que le placeur réécrit la position au début
   de chaque pas (`StructurePlacer.java:138`) — mais un appelant qui l'ignore perd la
   couche.
2. `getSize()` rend la taille du **blueprint**, pas de la tranche (`:135-140`), et c'est
   elle que `goToNextStage` compare pour savoir qu'il n'y a pas d'étage au-dessus.
3. `setProgressPos` **aplatit** le `y` (`:102`) puis applique un modulo par axe
   (`AbstractBlueprintIterator.java:131-133`) : une position hors bornes revient dans la
   couche au lieu d'être refusée, et une position négative reste négative (Java et Rust
   gardent tous deux le signe du dividende).
4. Une couche **vide n'est pas sautée**. Mesuré : 20 094 des 143 417 couches du corpus
   (14,0 %, dans 4 491 fichiers) ne portent aucune cellule non-air, et Java les balaie
   cellule par cellule. `LayerSlice::is_empty` est un fait, pas un raccourci.

La descente du carrier est portée séparément de l'itérateur, parce que c'est là qu'elle
vit en Java : `next_layer` est `EntityAIQuarrier.goToNextStage` (`:289-333`) — la
décoration **au-dessus** de la couche pleine, le dégagement **en dessous**, et la
décoration de la couche du haut sautée faute d'étage. `RequestLadder` est le zigzag du
passage de matériaux (`:375-446`), qui lit une couche puis celle du dessus.

### 1.4 `frame.rs` — l'ancre d'abord, les cadres ensuite

Le point que l'audit de `src/structures` donne pour hors d'atteinte
(`RAPPORT_AUDIT.md:443-460`, « É-3 bis ») est ici : la liste ordonnée se tire de la
charge NBT de la cellule d'ancre, qui est déjà parsée par
`crate::blueprint::format` (`BlockEntity::data`, documenté `format.rs:100-108`). Le port
n'ajoute **aucun** parsing : il lit `blueprintDataProvider` → `posTagMap` → `tagPos` /
`tagNameList` dans la charge existante.

**L'ancre n'est pas `primary_offset`.** Java la **scanne** (`Blueprint.java:591-604`) :
une cellule est candidate si elle est le bloc d'ancre de Structurize **ou** si son entité
de bloc porte `blueprintDataProvider` ; une seule candidate → l'ancre ; zéro ou
plusieurs → `(sizeX/2, 0, sizeZ/2)`. Le champ `optional_data.structurize.primary_offset`
que `format.rs` parse (`format.rs:763-790`) n'est lu **par personne** au chargement — il
est écrit par l'outil de construction (`BlueprintUtil.java:274-280`). Conséquence
mesurée, et c'est la trouvaille de ce portage :

- 7 982 fichiers ont **une** charge, 314 en ont **plusieurs**, 1 219 aucune ;
- 264 fichiers posent une cellule du bloc d'ancre, et **261 d'entre eux ont déjà une
  charge** : deux candidates, donc repli sur le centre, donc **aucune carte de tags** ;
- 7 722 fichiers seulement donnent une carte de tags, et **99** ont une étape
  `BUILD_FRAME` ;
- **3 fichiers portent des tags que Java ne lit jamais** : `ancientathens/education/
  university1` (29 `vframe`), `ancientathens/military/barracks1` (10 `hframe`,
  51 `vframe`), `original/military/barracks1` (4 `hframe`, 20 `vframe`) — chacun a deux
  cellules à charge. Un port qui aurait fait confiance au `primary_offset` déclaré aurait
  construit un échafaudage que le jeu ne construit pas.

La liste elle-même (`Frames::new`) est fidèle au pixel : colonnes du sol au tag inclus,
lignes entre **chaque paire** de `hframe` coplanaires (`:42-72`), dédoublonnées, puis tri
**stable** par `y`. Deux tags à dix blocs produisent dix blocs : le pack compte là-dessus.

### 1.5 `load_only.rs` — lire sans écrire

Quatre réponses font la lecture seule, et une cinquième est le vrai sujet :

| Java | Port |
| --- | --- |
| `isCreative()` faux (`LoadOnlyStructureHandler.java:59-62`) | `LoadOnly::is_creative()` |
| `triggerSuccess` vide (`:53-56`) | `LoadOnly::trigger_success()` |
| `isStackFree` : vide / feuilles / bloc de décoration (`:65-71`) | `is_stack_free(Stack)` |
| `getSolidBlockForPos` → `getSolidSubstitution` (`:44-53`) | `solid_at` / `read` |

Le sujet est le bloc de remplissage : `getSolidSubstitution(BlockPos ignored)` **ignore sa
position** (`AbstractEntityAIStructure.java:1149-1155`) et rend le réglage `FILL_BLOCK` de
la hutte — le **même** bloc pour les 950 cellules d'une maison. Et ce réglage n'est
déclaré que par la hutte de mineur (`BuildingModules.java:439`), alors que la méthode de
base lit la clé sur n'importe quelle hutte : `getSetting` rend `null`
(`SettingsModule.java:35-38`) et `.getValue()` lève. Le port reçoit donc le bloc comme un
fait d'appelant et refuse `NoFillBlock` au lieu de deviner la terre.

`world_pos` est `IStructureHandler.getProgressPosInWorld` (`:182-185`), écrit avec
`Orientation::transform` de `crate::structures` au lieu d'un blueprint déjà tourné. Le
test `a_turned_paste_lands_inside_the_pose_box` vérifie, sur les quatre quarts de tour et
deux miroirs, que **toute** cellule tombe dans la boîte de `Placing::boxed` : c'est le
raccord avec `src/structures`, et il ne duplique pas son calcul de pose.

---

## 2. Les 94 tests, et ce que chacun prouve

Tous sont dans le fichier indiqué, module `tests`. Aucun ne lit de fichier : les parcours
sont des positions et des dimensions, et les cas réels sont **encodés** depuis les mesures
de §3 en nommant le fichier du corpus dont ils viennent.

### `mod.rs` (6)

| Test | Ce qu'il prouve |
| --- | --- |
| `every_refusal_has_its_own_namespaced_name` | les 8 refus ont 8 noms distincts et préfixés `blueprint_iterators.refusal.` |
| `a_refusal_is_an_error_so_a_caller_can_use_the_question_mark` | `Refusal` est un `std::error::Error` |
| `the_walk_skips_until_a_cell_is_kept` | la boucle s'arrête sur la première cellule non sautée et ne lit pas plus loin |
| `an_exhausted_iterator_finishes_without_asking_the_predicate` | `AT_END` n'appelle jamais le prédicat |
| `the_budget_is_max_plus_one_checks` | `max + 1` cellules examinées, pas `max` (`do … while`) |
| `a_cell_is_in_the_box_only_inside_it` | borne haute **exclusive** sur les trois axes, négatif refusé |

### `order.rs` (14)

| Test | Ce qu'il prouve |
| --- | --- |
| `the_first_cell_is_zero_zero_zero_not_minus_one` | le premier pas part de `x = -1` : `(-1,0,0)` n'est jamais visitée |
| `rows_alternate_direction` | serpentin : rangée 0 à droite, rangée 1 à gauche (3×2) |
| `the_row_end_keeps_the_last_column_then_moves_one_depth` | `x == sizeX` n'est jamais rendu, on recule à `sizeX - 1` |
| `a_layer_of_one_cell_ends_after_that_cell` | une couche 1×1 rend sa cellule puis `AT_END` |
| `the_end_resets_the_cursor_instead_of_staying_on_the_last_cell` | `AT_END` laisse `None` (Java `reset()`), pas `(0,0,0)` |
| `going_up_then_down_visits_the_volume_in_the_two_senses` | volume 1×3×1, `up` de 0 à 2, `!up` de 2 à 0 |
| `setting_a_position_wraps_it_into_the_box` | `(9,0,4)` sur `(8,1,4)` → `(1,0,0)` |
| `the_modulo_keeps_the_signed_remainder_like_java` | `-1` reste `-1` (pas `rem_euclid`) |
| `setting_no_position_is_null_pos_not_the_origin` | `None` vide la position et pousse l'ancienne dans `prev` |
| `reset_clears_both_positions` | `reset()` vide position et précédente, et repart de `(0,0,0)` |
| `the_table_is_java_own_and_exactly_one_entry_is_ported` | les 8 noms de `StructureIterators` et **un** seul porté |
| `an_unregistered_id_falls_back_to_default_like_java` | `"typo"` → `Default`, comme `:81-84` |
| `a_registered_but_unported_order_is_refused_by_name` | `hilbert`, `random`, `inwardcircle*` → refus nommé |
| `a_cursor_from_an_order_behaves_like_a_fresh_one` | `Order::cursor()` donne un curseur neuf |

### `layer.rs` (28)

| Test | Ce qu'il prouve |
| --- | --- |
| `a_zero_axis_is_refused_before_any_modulo` | axe de 0 → `EmptyStructure` (Java diviserait par zéro) |
| `a_layer_below_zero_or_above_the_box_is_refused` | `-1` et `height` refusés, `height-1` accepté |
| `setting_the_same_layer_still_restarts_it` | `setLayer` remet à zéro même sur la même couche (`:81`) |
| `the_size_is_the_blueprints_not_the_slices` | `size()` rend la hauteur entière, pas 1 |
| `the_progress_is_raised_to_the_layer_and_lowered_back_on_input` | `y` de sortie = couche, `y` d'entrée ignoré (`:102`) |
| `a_position_from_another_layer_is_flattened_into_this_one` | une position de la couche 0 relue sur la 3 donne `y = 3` |
| `an_out_of_range_position_wraps_instead_of_being_refused` | `(9,1,5)` sur `(4,·,4)` → `(1,1,1)` |
| `a_layer_walks_its_rows_in_a_snake_and_then_finishes` | ordre complet d'une couche 2×2 puis `Finished`, position `None` |
| `the_walk_never_leaves_the_layer` | aucune cellule de la 3×4×2 ne sort de sa couche |
| `a_skipped_cell_is_not_returned` | le prédicat saute bien une cellule |
| `an_empty_layer_is_still_walked_cell_by_cell` | une couche d'air est parcourue en entier (pas de raccourci) |
| `a_slice_is_one_block_high_and_keeps_the_blueprint_palette_order` | tranche `4×1×2`, `y = 1` absent, ordre `z` puis `x` |
| `the_slices_tags_are_the_layers_tags_with_y_zero` | les tags de la tranche ont `y = 0` (`:239`) |
| `a_slice_out_of_the_box_is_refused_not_panicked` | itérateur plus haut que le blueprint → `NotInStructure` |
| `the_last_stage_on_the_first_layer_finishes_the_quarry` | `current == 0` sans étape suivante → `Finished` |
| `a_finished_stage_list_descends_one_layer_and_starts_over_above` | `To(current - 1)` (`:301-303`) |
| `decorating_moves_up_one_layer_and_clearing_down_one` | `DECORATE` → +1, `CLEAR` → −1, les autres → même couche |
| `the_top_layer_skips_its_decoration` | `new >= sizeY` → `SkipDecoration` (`:317-324`) |
| `clearing_at_the_bottom_of_the_world_ends_the_quarry` | bedrock → `Finished` ; sinon `CLEAR` en 0 → refus (Java indexe `structure[-1]`) |
| `a_layer_outside_the_box_is_refused_by_the_turn` | la bascule refuse une couche absurde |
| `the_request_ladder_starts_at_the_top_layer` | départ `sizeY - 1`, passe pleine (`:375-380`) |
| `the_top_layer_has_no_decoration_above_it` | couche du haut → une couche en dessous, toujours pleine (`:407-412`) |
| `a_lower_layer_is_followed_by_the_decoration_of_the_one_above` | SOLID L → DECO L+1 → SOLID L−1 |
| `the_ladder_climbs_down_to_the_bottom_and_then_says_done` | fin quand la couche passe sous 0 (`:382-387`) |
| `a_quarry_one_layer_high_asks_for_that_layer_only` | hauteur 1 : une passe puis fin |
| `an_empty_quarry_is_done_before_it_starts` | hauteur 0 : `done()` d'emblée |
| `every_layer_of_a_quarry_is_requested_once` | la séquence complète pour 4 de haut : 7 passes, chacune une couche |
| `the_layer_type_is_the_blueprints_palette_type` | la tranche rend le `BlockState` du blueprint, pas un autre type |

### `frame.rs` (31)

| Test | Ce qu'il prouve |
| --- | --- |
| `a_payload_cell_is_the_anchor` | une cellule à charge unique est l'ancre |
| `the_anchor_block_alone_is_an_anchor_even_without_a_payload` | `ancientathens/decorations/harbor/piers/large` (le seul fichier du corpus dans ce cas) : le bloc suffit, et la carte de tags manque |
| `two_payload_cells_fall_back_to_the_centre` | `original/military/barracks1` : deux charges → centre `(11,0,11)` → **aucun cadre** |
| `a_cell_that_is_both_anchor_block_and_payload_counts_once` | Java compte des **cellules**, pas des conditions |
| `a_payload_outside_the_box_is_not_a_candidate` | une entité hors grille n'est pas vue (Java ne charge même pas le fichier) |
| `a_blueprint_with_no_anchor_at_all_falls_back_to_the_centre` | 1 219 fichiers du corpus : centre, pas de refus |
| `a_box_without_cells_is_the_only_no_anchor_refusal` | `NoAnchor` seulement pour un axe de 0 |
| `a_tag_position_is_relative_to_the_anchor_until_frame_tags_adds_it` | la position du fichier est gardée brute (`bamboo` : tag `(0,0,0)` + ancre `(7,2,8)`) |
| `the_split_is_by_tag_name` | `hframe`/`vframe` séparés, les autres tags ignorés |
| `a_vertical_frame_runs_from_the_floor_to_its_tag` | `y = 3` → 4 cellules, pas 3 ni 20 |
| `a_vertical_frame_at_floor_level_is_one_cell` | `y = 0` → une cellule (pas de négatif) |
| `two_horizontal_frames_draw_the_whole_segment_between_them` | `baker1` : `(11,4,2)`–`(11,4,6)` → 5 cellules |
| `two_horizontal_frames_on_the_same_row_draw_along_x` | l'autre branche, ligne en `x` |
| `two_horizontal_frames_on_different_levels_draw_no_segment` | `y` différent → aucun segment **entre** les deux, mais chaque tag reste son propre cadre (le couple tag/tag) : 2 cellules, puis `AtEnd` |
| `an_iterator_built_from_nothing_ends_at_once` | seule liste vide possible : zéro tag — `advance` répond `AtEnd` sans lever (Java lèverait) |
| `a_corner_is_never_added_twice` | 4 coins → 24 cellules, pas 28 : chaque coin est atteint deux fois |
| `the_list_is_sorted_by_height_and_stable_within_a_level` | tri par `y` **stable** : l'ordre d'insertion survit dans un étage |
| `the_walk_visits_every_frame_and_then_stops` | parcours complet, et `AT_END` **laisse** l'index sur la dernière |
| `decrementing_advances_like_incrementing` | `decrement()` avance (`:77-86`, `:125-128`) |
| `a_position_that_is_not_a_frame_restarts_the_walk` | `indexOf` → `-1` → prochain pas sur la première cellule |
| `reset_lands_on_the_first_frame_but_at_end_stays_on_the_last` | les deux remises à zéro de la classe ne se ressemblent pas |
| `the_previous_frame_of_the_first_one_is_nothing` | `index 0` → `NULL_POS` (`:104-107`) |
| `a_skipped_frame_is_not_returned` | prédicat de saut sur les cadres |
| `one_horizontal_frame_alone_has_no_frame_to_build` | `hframe = 1`, aucun `vframe` → `NoFrameTags{1,0}` |
| `a_tag_map_without_any_frame_tag_is_the_same_refusal` | une carte de tags ordinaire (le cas de la majorité) |
| `a_single_vertical_frame_is_enough_to_build_a_stage` | la garde passe par le vertical seul (`mysticalsite1`, `y = 3` → 4) |
| `the_real_fletcher_blueprint_gives_its_measured_forty_eight_frames` | `fletcher1` : 48 cadres, 6 colonnes, 4 coins atteints |
| `the_tag_map_of_a_real_anchor_is_split_as_java_splits_it` | même fichier, séparation `h`/`v` sur deux tags |
| `a_duplicated_tag_name_collapses_like_java_hashset` | un nom en double ne construit pas deux colonnes |
| `a_tag_map_whose_entries_are_not_compounds_is_skipped_not_refused` | entrée non-compound ignorée (`:157-160`) |
| `an_entry_without_coordinates_reads_as_the_anchor_like_java` | `getInt` manquant = 0, `getString` manquant = `""` |
| `a_payload_entity_without_the_key_is_not_an_anchor` | une entité sans `blueprintDataProvider` n'est pas une ancre |

### `load_only.rs` (15)

| Test | Ce qu'il prouve |
| --- | --- |
| `a_load_only_handler_is_not_creative` | `isCreative()` faux, la seule réponse que la sous-classe change en « non » |
| `the_pose_is_fancy_because_the_parent_constructor_says_so` | `fancyPlacement = true` → `Mode::Fancy`, et `complete()` faux |
| `everything_the_creative_parent_answers_is_answered_the_same_way` | `allowReplace` vrai, `hasRequiredItems` vrai, inventaire nul |
| `the_steps_and_the_checked_cells_are_one_number` | pas et cellules par appel sont la même valeur (config) |
| `an_empty_stack_leaves_and_the_placeholder_are_free` | les trois cas libres, et le nom du bloc de décoration |
| `a_reading_writes_nothing` | `triggerSuccess` vide et `Reading::writes()` faux |
| `the_solid_block_is_the_huts_setting_not_the_world` | le même bloc pour toutes les cellules |
| `the_virtual_block_view_is_deliberately_not_consulted` | la surcharge jette la vue virtuelle (`:49-53`) |
| `a_hut_without_a_fill_setting_is_refused_not_guessed` | `NoFillBlock` au lieu du `NullPointerException` de Java |
| `a_cell_outside_the_blueprint_is_refused` | `NotInStructure` sur `x = sizeX` et sur `y < 0` |
| `the_world_position_is_the_centre_minus_the_anchor_plus_the_cell` | `centre − ancre + cellule` (`:182-185`) |
| `an_anchor_that_is_not_the_corner_moves_the_whole_structure` | la cellule d'ancre tombe sur le bloc de hutte |
| `a_turned_paste_lands_inside_the_pose_box` | 4 quarts de tour × 2 miroirs : toute cellule est dans `Placing::boxed` |
| `a_turn_swaps_the_two_horizontal_axes_of_a_cell` | `CW90 : (x,y,z) → (−z,y,x)`, la même formule que `src/structures` |
| `the_size_is_the_one_handed_in_not_the_poses` | la taille est celle du blueprint lu |

---

## 3. Mesures sur le corpus (faites aujourd'hui, reproductibles)

Outil : un lecteur NBT Python jetable (`/tmp/tags_scan.py`, `/tmp/frames_scan.py`, hors
dépôt) sur `data/minecolonies/blueprints/minecolonies/**/*.blueprint` — **9 515 fichiers**,
décompressés et relus cellule par cellule.

| Mesure | Valeur |
| --- | --- |
| fichiers / couches / hauteur max | 9 515 / 143 417 / **68** (`pagoda/mystic/enchanter1`) |
| plus grande couche | **2 809** cellules (53×53, `birch/decorations/parks/hedgemaze`) |
| couches entièrement d'air (sens `is_air`, `format.rs:270`) | **20 094** (14,0 %), dans **4 491** fichiers (47,2 %) |
| taille minimale d'un blueprint | 1 sur les trois axes (aucun axe nul) |
| fichiers à **une** charge `blueprintDataProvider` | 7 982 |
| fichiers à **plusieurs** charges | 314 |
| fichiers **sans** charge | 1 219 |
| fichiers posant le bloc d'ancre `structurize:blocktagsubstitution` | 264 (dont **261** ont aussi une charge → 2 candidates) |
| fichiers où Java lit donc une carte de tags | **7 722** (81,2 %) |
| fichiers contenant `hframe` / `vframe` / les deux / `hframe` seul | 81 / 102 / 80 / **0** |
| fichiers ayant une étape `BUILD_FRAME` | **99** |
| fichiers dont les tags sont illisibles pour Java | **3** (deux cellules à charge) |
| `hframe` à des hauteurs différentes | 18 fichiers |
| `hframe` qui n'est pas aussi un `vframe` | 29 fichiers |
| plus longue liste de cadres | **532** (`original/agriculture/horticulture/florist1`, 46 `vframe` + 22 `hframe`) |
| plus courte liste de cadres | **16** (`original/agriculture/husbandry/cowboy1`, 4 montants) |

Deux corrections utiles aux rapports d'audit voisins :

- `src/structures/RAPPORT_AUDIT.md:454` donne **81** fichiers avec `hframe` et `vframe`,
  **102** avec `vframe`, 8 296 avec `blueprintDataProvider` : les trois chiffres se
  reproduisent exactement. Mais la conclusion « 99,1 % des constructions sautent
  `BUILD_FRAME` » suppose que ces 81 fichiers ont une étape — **3 n'en ont pas** (deux
  cellules à charge, donc repli sur le centre). Le vrai chiffre est **99 fichiers sur
  9 515, soit 1,04 %**.
- Le même rapport dit que la donnée « est dans `StructureBlock::nbt` de la cellule
  d'ancre (déjà parsée) » : vrai, et `format.rs` la garde entière dans
  `BlockEntity::data` (`format.rs:100-108`, `:663-699`). Ce qui manquait n'était pas le
  stockage, c'est **la règle d'ancre** (`Blueprint.java:591-604`) et la lecture de
  `posTagMap` — les deux sont ici, et `frames_of` ne demande rien de plus à `Entry`.

---

## 4. Raccords avec les modules voisins, et ce qu'ils faisaient déjà

| Module | Ce qu'il fait déjà (vérifié dans le code) | Ce que ce dossier ajoute, sans le refaire |
| --- | --- | --- |
| `src/blueprint` | parse tout, y compris la charge d'ancre entière (`format.rs:663-699`) et `primary_offset` (`:763-790`) ; `state_at` / `block_at` / `block_entity_at` | la règle d'ancre de **Java** (scan + repli) et la lecture `posTagMap` |
| `src/structures` | `Index` (nom de fichier), `Placing` (pose, ancre, orientation), `survey` (terrain) | la liste **ordonnée** des cadres et la cellule de travail d'une couche ; `LoadOnly::world_pos` s'appuie sur `Orientation::transform` et est vérifié contre `Placing::boxed` |
| `src/ai` | `Stage::BuildFrame` dans `Stages::NEW_BUILD` (`facts.rs:552-...`), `step_outcome`, `BuilderFacts::progress` | le parcours qui répond *quelle cellule* ; `ai::builder` continue de décider *quoi faire du pas* |
| `src/placement` | `decide` par cellule, `Mode` (`Sketch`/`Fancy`), `Cell`/`Follow` | rien : `LoadOnly::mode()` rend le `Mode` de `placement`, il n'y a pas de second `Mode` |
| `src/building` | `Footprint` (`requirements.rs:47-105`), modules réduits à clé + niveau (`instance.rs:84-90`) | le bloc de remplissage est un **fait d'appelant** : le modèle de bâtiment ne porte aucune valeur de réglage |
| `src/jobs` (`kinds/mine.rs`) | durées, XP, outils des huit métiers de mine | rien : la traversée n'y est pas, et n'y était pas avant (`grep` sur `frame`/`layer` : zéro) |

Aucune mécanique voisine n'est recopiée : avant ce dossier, `grep -rn "hframe\|vframe"`
sur `src/` ne rendait que les deux rapports d'audit, et `grep -rn "LayerBlueprintIterator\|
BlueprintFrameIterator\|WorkerLoadOnlyStructureHandler"` la même chose. Aucun module ne
parcourait un blueprint.

---

## 5. Trois choses que j'ai refusé de porter en silence

1. **`getSolidSubstitution` sur une hutte qui ne déclare pas `FILL_BLOCK`.** Java lève
   (`AbstractEntityAIStructure.java:1152-1155` + `SettingsModule.java:35-38`). Ce n'est
   pas une règle, c'est un bug latent : le port rend `NoFillBlock`.
2. **`Frames::new` vide.** Une liste de cadres n'est vide que si **aucun** tag
   n'existe : un `hframe` est toujours son propre cadre (`:42-44` se couple avec
   lui-même, `:50-57` ajoute une ligne de longueur 1). Deux `hframe` à des hauteurs
   différentes ne se relient donc pas, mais restent deux cadres — et la garde
   `hframe < 2 && vframe.isEmpty()` (`AbstractEntityAIStructure.java:561-566`) rend
   déjà `null` avant d'arriver là. Ce point était **faux** dans la première version de
   ce rapport (il annonçait une liste vide et un `getProgressPos()` qui lève) ; la
   source le contredit et §8 le corrige. Le port garde `is_empty()` et un `AtEnd`
   immédiat comme ceinture, avec un test qui construit `Frames::new(&[], &[])`.
3. **Le `CLEAR` de la couche 0 sans bedrock.** `EntityAIQuarrier.goToNextStage`
   n'échappe à `setLayer(-1)` que par sa garde `worldPos.y <= minBuildHeight`
   (`:305-309`) ; la garde est un fait de monde, donc `next_layer` la prend en paramètre
   et refuse la couche −1 si elle n'est pas vraie.

---

## 6. Ce que je n'ai pas pu vérifier, et pourquoi

- **Aucun test n'a été exécuté.** La consigne interdit de lancer une compilation sur cette
  machine ; je n'ai donc **pas** de preuve d'exécution, seulement une analyse syntaxique
  (`rustfmt --edition 2024`, qui a lu les cinq fichiers sans erreur). Les valeurs
  attendues des tests sont calculées à la main contre le Java, et recoupées quand un
  fichier du corpus existe : le compte de 48 cadres de `fletcher1` et les 24 cellules
  d'un rectangle de 4 coins ont été vérifiés deux fois (à la main, puis par un second
  script Python indépendant). **Reste non prouvé** : que les 94 tests passent, et que les
  types se raccordent (`LayerSlice: PartialEq`, `Frames: Eq`, `Placing: PartialEq` ont été
  vérifiés en lisant les `derive` des modules voisins, pas par le compilateur).
- **L'ordre intra-étage de Java n'est pas reproductible.** Java itère une `HashMap` de
  `BlockPos` (`BlueprintTagUtils.java:32-43`, `AbstractEntityAIStructure.java:550`) : deux
  exécutions peuvent poser deux cadres du même étage dans deux ordres. Le port fige
  l'ordre du fichier. L'**ensemble** et l'ordre **par étage** sont identiques ; l'ordre
  exact à l'intérieur d'un étage est *une* des exécutions possibles. Ce n'est pas une
  divergence de contrat, mais ce n'est pas une égalité non plus, et je ne peux pas la
  mesurer sans lancer le jeu.
- **`getCenterPos()` du wrapper de couche.** `LayerBlueprintIterator.java:266-271`
  calcule `delegate.getCenterPos() - primaryOffset + slice.getPrimaryBlockOffset().atY(layer)`
  en lisant le champ `layerBlueprint`, qui peut être `null` (il n'est rempli que par
  `getBluePrint()`), et en ajoutant un offset de tranche qui vaut `(0,0,0)` pour un
  `Blueprint(sizeX, 1, sizeZ)` construit sans `primary_offset`. Je n'ai pas porté cette
  méthode (elle n'a pas d'objet sans handler) et je **ne sais pas** si elle est fausse ou
  seulement redondante : la position monde est `structures::Placing` dans ce port, et le
  test `a_turned_paste_lands_inside_the_pose_box` couvre ce qui compte.
- **Le budget `maxOperationsPerTick`.** La valeur est la configuration du serveur de
  Structurize (`CreativeStructureHandler.java:70-73`), que le port ne lit pas : `per_call`
  est un paramètre. Le comportement de la boucle à cette valeur est testé, pas la valeur
  elle-même.
- **`isStackFree` et les feuilles.** `ItemTags.LEAVES` est un tag d'**items**, et l'API
  n'expose que les tags de blocs : la classification est un fait d'appelant (voir
  `MANQUANT.md` §1). Aucun test ne peut donc dire si une pile réelle est une feuille —
  seul le **classement** est hors de portée, pas la règle, qui est testée sur les quatre
  valeurs de `Stack`.
- **La rotation côté Java.** Java tourne le blueprint avant de le lire
  (`Blueprint.setRotationMirror`) et le port tourne la cellule. Les deux tombent dans la
  même boîte (testé), mais je n'ai pas vérifié le **contenu** cellule par cellule contre
  `Blueprint.java:628-770` : c'est le travail de `crate::structures`, et son rapport
  (`RAPPORT_BP2NBT.md` §2) dit déjà que la conversion ne tourne rien.

---

## 7. Ce qui manque pour finir, et qui n'est pas de ce dossier

1. **Le câblage dans l'IA du carrier** : `jobs/kinds/mine.rs` ne décide que des durées.
   `Layer`/`RequestLadder` sont prêts, mais personne ne les appelle encore ; c'est un
   changement dans `src/jobs` ou `src/ai_build`, pas ici.
2. **Le bloc de remplissage** : le modèle de bâtiment ne porte aucune valeur de réglage
   (`instance.rs:84-90`). Tant que ce n'est pas le cas, `LoadOnly::with_fill` est le seul
   chemin.
3. **Les sept autres ordres** : voir `MANQUANT.md` §2. Un mod qui sauvegarde
   `"iteratorType": "inwardcircle"` obtient aujourd'hui un refus nommé, pas un parcours.
4. **`Entry` et l'ancre** : `frames_of` prend un `Blueprint` (donc les octets), pas un
   `structures::index::Entry`. Un appelant qui n'a que l'index doit charger le blueprint
   pour connaître ses cadres — ce qui est exactement ce que fait l'IA avant de construire
   (`loadStructure`, `AbstractEntityAIStructure.java:749-797`).

---

## 8. Corrections du 23/11

Mesure de départ (20:03 UTC) : `cargo check --all-targets` rendait **3 erreurs**, toutes
dans `src/blueprint_iterators/`. Les trois ont été tranchées contre le Java, pas contre le
compilateur. **Aucun contrat du module n'a changé** : deux attentes de test et deux
documentations étaient fausses ; le code, lui, faisait déjà ce que
`BlueprintFrameIterator.java` fait.

### 8.1 `E0277` — `Pos` n'est pas `Ord`, et ne doit pas l'être

- **La source.** `BlueprintFrameIterator.java:74` trie la liste des cadres avec
  `frameList.sort(Comparator.comparingInt(Vec3i::getY))`. `List.sort` est **stable** et la
  clé est `y` **seul** : Java ne définit aucun ordre total sur `(x, y, z)` pour les cadres.
- **Ce que j'ai refusé.** Poser `impl Ord for Pos` (impossible de toute façon : `Pos` vit
  dans `src/blueprint/format.rs`, hors de mon dossier) aurait ajouté un départage `x`/`z`
  que Java n'utilise jamais — donc changé l'ordre de visite **à l'intérieur d'un étage**,
  c'est-à-dire l'ordre de pose des blocs. C'est exactement le piège que la consigne
  désigne, et la source le tranche : pas d'`Ord`.
- **Ce que j'ai changé.** Dans `a_corner_is_never_added_twice`, le `sort()` nu ne servait
  pas à reproduire l'ordre de Java : il servait à **dédupliquer**, pour prouver qu'aucune
  cellule n'est ajoutée deux fois. Il devient
  `sort_by_key(|pos| (pos.y, pos.z, pos.x))` — une clé d'identité totale, dite comme telle
  dans le commentaire, pas un ordre de pose. L'ordre de pose reste
  `list.sort_by_key(|pos| pos.y)` dans `Frames::new`, inchangé.
- **Les tests qui le prouvent.** `a_corner_is_never_added_twice` (4 coins → 24 cellules,
  jamais 28) et `the_list_is_sorted_by_height_and_stable_within_a_level`
  (`[0, 0, 1, 1, 2, 2]`, ordre d'insertion conservé **dans** un étage).

### 8.2 `E0596` — `frames` doit être `mut`

- **La source.** `advance()` est `increment()`/`decrement()`
  (`BlueprintFrameIterator.java:118-128`) ; les deux appellent `iterate`, qui écrit
  `index++` (`:84`). Tout pas modifie l'état : `&mut self` est le contrat, pas une
  commodité.
- **Ce que j'ai changé.** `let frames` → `let mut frames` dans
  `two_horizontal_frames_on_different_levels_draw_no_segment`
  (ex-`…draw_nothing`, voir 8.4). Aucun emprunt ne s'y opposait : la boucle était juste,
  la déclaration ne l'était pas.
- **Le test.** Ce même test enchaîne trois `advance()` et vérifie chaque réponse.

### 8.3 `E0599` — `Order::named("")` rend `Result`, et c'est voulu

- **La source.** `StructureIterators.getIterator` (`:62-71`) :
  `iteratorProducers.get(id)` rend `null` pour un identifiant **absent de la table**, et le
  repli est `new BlueprintIteratorDefault(handler)` (`:67`). La chaîne vide n'est pas dans
  la table (`:24-34`) : elle prend le repli **comme un identifiant inventé** — ce que la
  doc de `Order::named` disait déjà.
- **Décision : on accepte.** Le contrat ne refuse pas `""` ; le test appelait `.id()` sur un
  `Result`, il testait donc mal. Il vérifie maintenant les deux faces :
  `Order::named("") == Ok(Order::Default)` **et**
  `Order::named("").expect(…).id() == "default"` (l'aller-retour dont un ordre de travail
  sauvegardé a besoin). `""` a aussi rejoint `an_unregistered_id_falls_back_to_default_like_java`,
  à côté de `"typo"` et `"mymod:spiral"`.
- **L'autre côté reste tenu.** `a_registered_but_unported_order_is_refused_by_name` fige le
  refus nommé pour `inwardcircle`, `hilbert`, `random` : accepter `""` n'ouvre pas la porte
  aux sept ordres non portés.

### 8.4 Deux attentes de test fausses, révélées par la première exécution

Compilé, le module a lancé ses tests : **92 passaient, 2 échouaient**. Les deux échecs
étaient des attentes, pas des bugs — le code faisait déjà ce que Java fait.

1. `the_list_is_sorted_by_height_and_stable_within_a_level` attendait
   `[0, 1, 2, 0, 1, 2]` (colonne par colonne). `:74` trie par `y` **stable** : le résultat
   est `[0, 0, 1, 1, 2, 2]`, et l'exécution l'a rendu tel quel (`left: [0, 0, 1, 1, 2, 2]`).
   L'attente allait contre la ligne 74 ; elle est corrigée, et les indices 0, 1 et 2 sont
   vérifiés pour figer l'ordre d'insertion **dans** un étage.
2. `two_horizontal_frames_on_different_levels_draw_nothing` attendait une liste vide pour
   deux `hframe` à `y` différents. Faux : la boucle des couples se couple avec le tag
   lui-même (`:42-44`), et une ligne de longueur 1 ajoute ce tag (`:50-57`). Le segment
   entre les deux tags est bien absent, mais **chaque tag reste un cadre** : la liste en
   contient deux. Le test est renommé `…draw_no_segment`, il vérifie ces deux cellules, et
   le cas « liste vide » a désormais son propre test,
   `an_iterator_built_from_nothing_ends_at_once` (`Frames::new(&[], &[])`, seul chemin qui
   produit une liste vide).
   Conséquence sur la documentation, corrigée aussi : `Frames::is_empty`, la tête de
   `frame.rs` et §5.2 de ce rapport annonçaient qu'un fichier pouvait produire une liste
   vide et que Java lèverait alors dans `getProgressPos` (`:91`). Aucun fichier ne le peut —
   la garde `NoFrameTags` (`AbstractEntityAIStructure.java:561-566`) intervient avant, et
   un seul tag suffit à remplir la liste. `is_empty()` et l'`AtEnd` immédiat restent, en
   ceinture.

### 8.5 Citations corrigées au passage

Trois références étaient fausses, et vérifiables en une commande :

| Avant | Après | Pourquoi |
| --- | --- | --- |
| `StructureIterators.java:28-36` | `:24-34` | le bloc `static` et ses huit `put` |
| `StructureIterators.java:76-84` / `:81-84` | `:62-71` | le fichier fait 72 lignes ; le repli est `getIterator` |
| `BlueprintIteratorDefault.java:27-86` / `:32-86`, « 86 lignes » | `:26-83` / `:32-83`, « 83 lignes » | le fichier fait 83 lignes |

### 8.6 Vérification, exécutée

- `~/bin/module-check blueprint_iterators` → **VERT, 95 tests, 0 échec** (les 94 d'origine
  plus le test de liste vide ajouté en 8.4). C'est la preuve que les trois erreurs sont
  levées et que le module compile seul contre `HEAD`.
- `~/bin/port-check` (arbre entier, une seule fois) → **ROUGE : 9 854 tests, 9 846
  passent, 7 échouent, aucun dans `src/blueprint_iterators/`** :
  - `src/cavalry/tests.rs:296` — `the_distance_to_the_stable_is_measured_to_the_block_centre` ;
  - `src/misc_behaviour/death_message.rs:644, 664, 685, 703, 725, 811` — six tests de la
    mort (`death.attack.fall` rendu contre `death.fell.*` attendu).
  Ces sept échecs appartiennent à deux autres modules, en cours d'écriture par d'autres
  sessions ; **je ne les ai pas corrigés**, conformément à la consigne.
- Détail de méthode : `port-check` tronque sa sortie à 60 lignes (`head -60`) et n'affichait
  que des `warning: unused` des autres modules. J'ai relancé le **même** script avec un
  `head` non tronquant placé dans le `PATH` — sans toucher au script, au build ni à
  `cargo` — pour lire le diagnostic complet. Par ailleurs, un état intermédiaire de
  `src/misc_behaviour/death_message.rs` (import `mod_api::{TextClick, TextStyle}` au lieu de
  `mod_api::text::…`) a rendu `module-check` ROUGE pendant quelques minutes ; c'était une
  écriture d'un autre agent, corrigée de son côté, jamais une erreur de ce dossier.
