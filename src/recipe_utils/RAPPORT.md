# RAPPORT — `src/recipe_utils`

Les recettes génériques, l'usine de requête, et la chaîne qui a besoin du joueur.
Mesure du 23/11/2026 : **2 058 lignes de Rust** (dont 1 512 hors commentaires et
lignes vides), **74 tests**, **zéro ligne écrite hors de `src/recipe_utils/`**.

> **Aucune compilation n'a été lancée.** La mission l'interdit explicitement
> (« Tu ne lances AUCUNE compilation. L'orchestrateur compile et te renverra les
> erreurs exactes »). C'est en **contradiction** avec `AGENTS.md` de ce dépôt, qui
> demande de boucler sur `ssh deb 'port-check recipe_utils'` jusqu'au vert ; j'ai
> suivi la mission, pas le fichier. **Conséquence à assumer : les 74 tests sont
> écrits, pas exécutés.** Les verdicts ci-dessous portent sur la lecture du Java et
> sur la vérification des signatures dans `src/`, pas sur un résultat mesuré.

---

## §1 — Ce qui est porté

| Fichier | Lignes | Règle portée | Source Java |
| --- | ---: | --- | --- |
| `mod.rs` | 205 | le refus nommé commun, et son message Java exact quand Java en a un | `IRequestFactory.java:34-60` |
| `restriction.rs` | 424 | une recette custom → ses lignes de restriction, dans l'ordre, et un id de recherche → un nom | `GenericRecipeUtils.java:32-59`, `:129-151` ; `TranslationConstants.java:746` ; `BuildingConstants.java:11` |
| `generic.rs` | 560 | une recette résolue → une recette générique ; le filtrage des intrants ; la détection Domum | `GenericRecipeUtils.java:61-127` ; `GenericRecipe.java:81-87`, `:294-309`, `:393-398` |
| `factory.rs` | 334 | ce qu'une usine de requête valide (arité 2 ou 3, token, requester, état), ce qu'elle refuse, ce qu'elle rend | `IRequestFactory.java:19-91` |
| `chain.rs` | 275 | une chaîne de requêtes a-t-elle besoin du joueur | `RequestUtils.java:30-55` |
| `delivery.rs` | 254 | ce qu'une livraison ajoute à la liste : sommation puis découpage en piles pleines | `AbstractRequest.java:402-414` ; `InventoryUtils.java:2810-2863` |
| `MANQUANT.md` | — | sept pièces absentes, avec ce que je voulais faire | — |

### Les trois pièces, en une phrase chacune

1. **`GenericRecipeUtils`** — la restriction de niveau est **un seul cas** : `min
   == max` → « seulement au niveau N » ; sinon une plage **seulement si** `min > 1`
   **ou** `max < 5` ; puis une ligne par recherche requise, puis une par recherche
   exclue. Le défaut d'un fichier est `min = 0, max = 5` (`crafting/crafter.rs:264-265`),
   qui n'imprime **rien** — c'est le cas de 154 recettes livrées.
2. **`IRequestFactory`** — c'est une garde sur un tableau d'arguments **non typé** :
   arité d'abord, puis `[0]` token, puis `[1]` requester, puis le chemin court à
   deux entrées (`CREATED`), puis `[2]` état. Quatre refus, dont trois avec le
   message de Java mot pour mot.
3. **`requestChainNeedsPlayer`** — un nœud **avec** enfants ne répond que par ses
   enfants, même s'il est `IN_PROGRESS` et tenu par le résolveur joueur ; une
   feuille répond `true` si `IN_PROGRESS` **et** résolveur joueur **ou** réessayeur ;
   un token inconnu répond `false`.

---

## §1bis — Ce qui existait déjà, et n'est donc pas recopié

C'est le point de départ vérifié, et il a changé deux fois ma conception.

| Ce que je croyais manquant | Réalité mesurée | Ce que j'ai fait |
| --- | --- | --- |
| `requestChainNeedsPlayer` | absent — `colony_requests/RAPPORT_AUDIT.md:189` le cite, et `interaction_registry/MANQUANT.md:49` aussi ; **aucune** occurrence dans `src/` (grep, 23/11) | porté (`chain.rs`) |
| `AbstractRequest.addDelivery` | absent — même audit, `:189-190` ; `requests::Request` n'a qu'un `delivered: u32` (`requests/request.rs:130-140`) | porté (`delivery.rs`) |
| `IRequestFactory` | absent — `rs_factory/factory.rs:11` porte `IFactory`, pas la sous-interface ; `rs_factory/init.rs:31-96` ne fait que **nommer** les 59 usines | porté comme contrat (`factory.rs`) |
| `IGenericRecipe` / `GenericRecipe` | **portés** : `crafting_api/recipes.rs:561` et `:584` (`from_storage` est exactement `builder(IRecipeStorage)`) | réutilisés, pas redéfinis |
| `IRecipeStorage` | **porté** : `crafting_api/recipes.rs:57` + `Builder` `:365-490` | réutilisé |
| `ItemStorage` | **porté** : `crafting_api/storage.rs:59` (avec `ignore_nbt` **et** `ignore_damage`) | réutilisé |
| `ItemStack`-liste → piles pleines | absent — `inventory::Stack::merge` (`inventory/stack.rs:126`) fusionne **deux** piles, pas une liste | porté par-dessus `SlotLimits` (`inventory/stack.rs:151`) |
| `PARTIAL_JEI_INFO`, `MAX_BUILDING_LEVEL` | **portés** : `compatibility/recipes.rs:72`, `:79` | réutilisés ; un test vérifie que mon plafond de niveau s'accorde encore avec le leur |
| `JobRecipe.restrictions`, `.level_sort` | **portés** : `compatibility/recipes.rs:472-500` | le type de carte existe ; il ne peut pas porter d'argument (`MANQUANT` §7) |

**Ce que cette vérification a corrigé.** Ma première version définissait son propre
`Storage` et son propre `GenericRecipe` (~140 lignes). `crafting_api/` les avait
déjà, avec le même contenu et les mêmes sources. Ils ont été **supprimés** et
`create` s'appuie maintenant sur `GenericRecipe::from_storage` ; `CUSTOM_RECIPE_GRID`
et `DEFAULT_LEVEL_SORT` ont disparu avec eux, parce que `Builder` et `from_storage`
les portent déjà (`crafting_api/recipes.rs:386`, `:604`).

---

## §2 — Ce que chaque test prouve

74 tests, tous sur la cible hôte, sans jeu et sans wasm : chaque trait est une
table que le test remplit.

### `restriction.rs` — 13

| Test | Ce qu'il prouve |
| --- | --- |
| `an_exact_level_prints_one_line_and_no_range` | `min == max` → **une** ligne, jamais deux (`:36-40`) |
| `a_minimum_above_one_prints_the_range` | `2..5` → plage (`min > 1`) |
| `a_maximum_below_five_prints_the_range` | `1..4` → plage (`max < 5`) |
| `one_to_five_prints_nothing_at_all` | `1..5` → **rien** |
| `zero_to_five_prints_nothing_either_which_is_the_files_default` | `0..5`, le défaut d'un fichier, → rien |
| `required_researches_come_after_the_level_line_in_file_order` | l'ordre : niveau, puis requises dans l'ordre du fichier |
| `excluded_researches_come_last` | les exclues passent après tout le reste |
| `an_effect_id_resolves_to_the_first_of_its_researches` | un id d'**effet** se résout par la première recherche de sa liste |
| `a_research_id_wins_over_an_effect_of_the_same_name` | `getResearch` est essayé **avant** `getResearchForEffect` |
| `an_effect_with_no_research_and_no_id_is_the_literal_question_marks` | effet vide → `???` |
| `every_key_carries_the_jei_prefix` | les 4 clés commencent par `PARTIAL_JEI_INFO` et sont les 4 constantes |
| `the_arguments_of_a_restriction_are_the_numbers_the_key_formats` | `Arguments` rend le niveau, la plage ou le nom |
| `the_level_ceiling_still_agrees_with_the_jei_column_constant` | `BuildingConstants.java:11` et `Constants.java:20` valent toujours 5 tous les deux |

### `generic.rs` — 21

| Test | Ce qu'il prouve |
| --- | --- |
| `create_puts_every_cleaned_input_in_its_own_slot` | un emplacement d'**un** élément par entrée nettoyée (`:295-298`) |
| `create_keeps_the_primary_output_first_and_the_alternate_after` | `main_outputs` = principale puis alternatives |
| `create_sorts_the_card_at_the_custom_recipes_minimum_level` | `from_storage` laisse `-1` ; `create` met `min_level` (`:66`) |
| `create_attaches_the_restriction_lines_of_the_custom_recipe` | `4..5` → exactement une `LevelRange` |
| `create_attaches_nothing_when_the_levels_say_nothing` | `0..5` → liste vide |
| `create_carries_the_storages_grid_size_and_source` | grille 2 et id de source conservés |
| `an_id_with_an_empty_path_is_dropped_by_create` | `withRecipeId` (`:81-87`) : path vide → pas d'id, alors que `from_storage` le garde |
| `a_recipe_with_no_output_is_not_domum` | pas de sortie → `false` avant la table de blocs |
| `an_empty_primary_output_is_no_output_at_all` | une sortie de compte 0 est vide (`:120`) |
| `a_textured_output_is_domum_and_a_plain_one_is_not` | la table tranche, et elle seule |
| `filtering_nothing_reports_unchanged` | rien rejeté → `Unchanged` (l'objet rendu par Java, `:109-112`) |
| `a_rejected_alternative_leaves_its_slot` | un `Some(false)` retire l'alternative et rien d'autre |
| `a_silent_predicate_keeps_the_alternative_on_an_ordinary_recipe` | `None` + recette ordinaire → gardé |
| `a_silent_predicate_drops_the_alternative_on_a_domum_recipe` | `None` + recette Domum → **retiré** (l'inversion de `:87`) |
| `a_slot_that_would_be_emptied_keeps_its_inputs_and_does_not_count_as_modified` | la garde `:97-103` remet l'emplacement et ne compte pas comme modification |
| `a_domum_slot_that_would_be_emptied_still_keeps_its_inputs` | même garde quand **tout** échoue : rien ne disparaît |
| `a_rebuild_keeps_the_id_the_grid_the_level_and_the_outputs` | la reconstruction ne perd aucun autre champ (`:62-74`) |
| `an_empty_slot_stays_empty_and_is_not_a_modification` | `0 != 0` est faux à `:104` |
| `filtering_a_restricted_recipe_keeps_its_lines` | `Restricted::filter_inputs` garde les restrictions |
| `filtering_a_restricted_recipe_that_does_not_change_keeps_the_same_recipe` | et ne touche pas aux intrants quand rien ne bouge |
| `a_named_research_reaches_the_line_and_not_just_its_id` | le nom vient de l'arbre, pas d'un `format!` local |

### `factory.rs` — 12

| Test | Ce qu'il prouve |
| --- | --- |
| `an_arity_that_is_neither_two_nor_three_is_refused_before_anything_is_read` | 0, 1, 4 et 5 entrées sont refusées, quel que soit leur contenu (`:34-37`) |
| `a_context_of_one_string_says_too_many_parameters_exactly_like_java` | Java dit « Too many parameters » **aussi** quand il en manque (`:36`) |
| `a_first_entry_that_is_not_a_token_is_refused_by_its_name` | refus nommé, avec le type trouvé (`:39-42`) |
| `a_second_entry_that_is_not_a_requester_is_refused_by_its_name` | idem (`:44-47`) |
| `a_third_entry_that_is_not_a_state_is_refused_by_its_name` | idem (`:57-60`) |
| `the_token_is_reported_before_the_state_in_a_three_entry_context` | l'ordre des contrôles est celui de Java, pas le mien |
| `two_entries_mean_the_request_starts_created` | le chemin court donne `CREATED` (`:49-55`) |
| `three_entries_carry_the_saved_state_and_not_created` | l'état sauvegardé n'est pas écrasé |
| `a_fresh_request_reaches_the_factory_with_created` | la surcharge à deux arguments arrive bien à l'usine |
| `a_checked_context_reaches_the_factory_with_its_own_state` | le contexte arrive déballé et intact |
| `a_refused_context_never_reaches_the_factory` | un contexte refusé n'appelle **jamais** l'usine (vérifié par une cellule) |
| `the_number_of_properties_is_javas_two` | `NUMBER_OF_PROPERTIES = 2` (`:19`), et la forme longue en accepte trois |

### `chain.rs` — 13

| Test | Ce qu'il prouve |
| --- | --- |
| `an_unknown_token_needs_nobody` | token inconnu → `false` (`:33-36`) |
| `an_unknown_token_needs_nobody_even_when_a_resolver_exists_for_it` | et ce, même si un résolveur joueur existe pour ce token : `:32` sort avant `:50` |
| `a_leaf_in_progress_held_by_the_player_needs_the_player` | le cas nominal de `:51` |
| `a_leaf_in_progress_held_by_the_retrying_resolver_needs_the_player_too` | le second `instanceof` de `:51` |
| `a_leaf_in_progress_held_by_anyone_else_needs_nobody` | un autre résolveur ne compte pas |
| `a_leaf_the_player_holds_but_has_not_started_needs_nobody` | l'état doit être `IN_PROGRESS` : les quatre autres non |
| `a_parent_answers_through_a_child_that_needs_the_player` | `true` si un enfant répond `true` |
| `a_parent_that_the_player_holds_needs_nobody_while_its_children_do_not` | le `else` de `:38-47` : le résolveur du parent n'est **pas** consulté |
| `the_answer_comes_from_three_levels_down` | la récursion descend |
| `a_child_the_manager_does_not_know_is_skipped_and_the_others_still_count` | un enfant fantôme ne masque pas un vrai |
| `a_cycle_terminates_without_needing_the_player` | **divergence** : un cycle s'arrête au lieu de déborder la pile |
| `a_self_cycle_terminates_too` | idem sur soi-même |
| `a_leaf_reached_twice_through_a_cycle_still_answers_yes` | la terminaison ne perd pas la réponse : une feuille valide atteinte après un cycle répond `true` |

### `delivery.rs` — 13

| Test | Ce qu'il prouve |
| --- | --- |
| `one_delivery_into_an_empty_list_is_one_stack` | le cas de base |
| `two_deliveries_of_one_item_are_summed` | 5 + 7 = 12, une pile |
| `a_total_past_the_limit_splits_into_full_stacks_and_a_remainder` | 40 + 40 avec limite 64 → 64 + 16 (`:2842-2859`) |
| `a_total_that_is_an_exact_multiple_leaves_no_remainder` | 128 → deux piles de 64, pas de reste |
| `several_items_keep_the_order_they_first_appeared_in` | **décision** : ordre de première apparition (Java : ordre de `HashMap`, non défini) |
| `one_list_of_deliveries_merges_in_one_pass` | `addDelivery(List)` fusionne une fois pour tout (`:412-413`) |
| `an_empty_list_of_deliveries_changes_nothing` | liste vide → rien ne bouge |
| `a_limit_of_one_gives_one_stack_per_item` | limite 1 (les outils) → une pile par item |
| `an_item_the_registry_does_not_know_is_refused_by_name` | pas de limite → refus nommé, pas de `64` inventé |
| `a_refused_delivery_leaves_the_list_untouched` | **divergence** : refus atomique, la liste reste intacte |
| `a_limit_of_zero_is_refused_instead_of_dividing_by_it` | une limite 0 diviserait par zéro à `:2842` |
| `a_total_past_a_u32_saturates_instead_of_wrapping_negative` | **divergence** : saturation, là où l'`int` de Java devient négatif |
| `normalising_twice_changes_nothing_more` | la normalisation est idempotente |

### `mod.rs` — 2

| Test | Ce qu'il prouve |
| --- | --- |
| `every_refusal_has_its_own_name` | 7 refus, 7 noms, tous préfixés `recipe_utils.refusal.` |
| `the_four_factory_refusals_quote_java_and_the_rest_do_not_invent_one` | les 4 refus d'usine ont le texte de Java ; les 3 refus propres au port n'en inventent pas |

---

## §3 — Ce que le port décide, et qui n'est pas dans le Java

Chaque point est aussi écrit dans le fichier concerné.

1. **Un cycle de requêtes s'arrête** (`chain.rs`). `addChild` est un `children.add`
   nu (`AbstractRequest.java:245-248`), donc un cycle fait déborder la pile de
   Java. Le port marche une pile explicite et visite chaque token une fois ; pour
   la question posée (« une feuille quelconque qualifie-t-elle »), une seconde
   visite n'ajoute rien. **Trois tests le prouvent, dont un qui vérifie que la
   réponse reste correcte quand une feuille valide est atteinte après le cycle.**
2. **L'ordre des livraisons est celui de la première apparition** (`delivery.rs`).
   Java accumule dans un `HashMap` (`:2812`) : l'ordre de la liste rendue n'est
   **pas défini** par la source. Un ordre stable est la seule chose testable.
3. **Une livraison refusée ne modifie rien** (`delivery.rs`). Java ajoute puis
   normalise (`:405-406`) et rien là-bas ne peut échouer.
4. **Une somme de comptes sature** au lieu de passer négative. Java additionne des
   `int` (`:2819`) ; un compte de quatre milliards est une sauvegarde corrompue.
5. **`filter_inputs` dit s'il a modifié** (`generic.rs`). Java rend l'objet
   d'origine (`:109-112`) et l'identité est la preuve ; un `GenericRecipe` rendu par
   valeur ne peut pas porter cette preuve, donc `Filtered::{Unchanged, Modified}`.
6. **Un effet partagé par deux recherches prend la première** (`restriction.rs`).
   Java prend `iterator().next()` d'un `Set` (`:146`) : arbitraire. Le port fixe
   l'ordre chez l'appelant, une fois.
7. **`create` normalise l'id de recette** (`generic.rs`) : `crafting_api`'s
   `from_storage` copie `storage.source` tel quel et omet `withRecipeId`
   (`GenericRecipe.java:81-87`). Le cas est atteignable :
   `Identifier::parse("minecolonies:")` est accepté avec un path vide
   (`horizon-core/src/identifier.rs:55-57`). Corriger `from_storage` réglerait tous
   les appelants ; c'est une ligne dans un fichier que je n'écris pas.

---

## §4 — Ce que je n'ai pas pu vérifier, en le disant

1. **Rien n'a été compilé ni exécuté.** Les 74 tests sont écrits. Toute la
   vérification de signature vient de la lecture de `src/` et de
   `.horizon/sdk/api/crates/`. Le premier `cargo check` peut encore trouver une
   erreur de type que cette lecture n'a pas vue — je ne prétends pas le contraire.
2. **`Stack` ne porte pas de NBT**, donc la fusion de `delivery` n'est fidèle que
   pour l'id d'item (`inventory/stack.rs:93-98`). Deux outils abîmés différemment
   sont une pile ici, deux en Java. Ce n'est pas réparable dans ce module
   (`MANQUANT` §6).
3. **`TexturedBlocks` n'a pas d'implémentation.** Le prédicat Domum est testé avec
   une table, pas avec le vrai registre de blocs ; `Host::item_block` existe
   (`block_states.rs:56`), le « est-il retexturable » n'existe nulle part
   (`MANQUANT` §1). Un appelant qui n'a que la première moitié obtiendra
   `fallback_accept = true` même sur une recette Domum, et le filtrage ne sera
   alors **pas** celui de Java.
4. **Les vingt usines de requête concrètes ne sont pas portées**, seulement le
   contrat (`MANQUANT` §4) : `RequestFactory` est prouvé par une usine de test,
   pas par `ItemStackRequestFactory`.
5. **Treize états de requête contre cinq.** Un état sauvegardé hors des cinq ne
   peut pas être présenté à `RequestFactory::new_instance` (`MANQUANT` §3) ; aucun
   test ne couvre ce cas parce qu'il n'a pas de représentation.
6. **`create` n'a jamais lu une vraie `RecipeStorage`.** Les tests la construisent
   par `crafting_api::Builder`, ce qui est la même structure mais pas le chemin
   `RecipeStorageFactory` → `CustomRecipeManager`.
7. **L'ordre de `typeIndexList`**, l'égalité de deux recettes, et tout ce que
   `crafting_api` décide déjà ne sont pas réaudités ici : ce module les consomme.
8. **La grandeur du module dépasse la cible.** La mission visait 600 à 900 lignes
   de Rust ; il y en a 2 058 (1 512 hors commentaires et blancs), dont environ 850
   de tests. Je n'ai pas coupé les citations de source (règle 3) ni les tests
   (minimum 30) pour rentrer dans la fourchette : le code utile est plus proche de
   650 lignes, le reste est documentation et vérification. À arbitrer si c'est trop.

---

## §5 — Une prémisse fausse de la mission, corrigée

La mission annonçait « **zéro occurrence de ces noms dans `src/`** » pour les trois
pièces. C'est vrai pour les trois noms, et **faux pour ce qu'ils portent** :

- `IGenericRecipe`, `GenericRecipe`, `IRecipeStorage` et `ItemStorage` **sont**
  portés, dans `crafting_api/` (`recipes.rs:57`, `:561` ; `storage.rs:59`). Seule
  `GenericRecipeUtils`, qui les *assemble*, manquait. Ma première version a
  dupliqué ces deux types avant que je lise `crafting_api/` ; ils ont été
  supprimés (voir §1bis).
- Le `PARTIAL_JEI_INFO` et le plafond de niveau JEI sont portés dans
  `compatibility/recipes.rs:72`, `:79`. Le seul nombre que je redéfinis est
  `CONST_DEFAULT_MAX_BUILDING_LEVEL` (`BuildingConstants.java:11`), parce que
  c'est **une autre constante Java** que `Constants.java:20` — un test vérifie
  qu'elles valent encore 5 toutes les deux.

Autrement dit : la mission était bonne sur les trois fichiers à porter, et
optimiste sur ce qui restait à écrire autour.

---

## §6 — Où ces règles devraient vivre

`chain.rs` et `delivery.rs` appartiennent à `crate::colony_requests`, `factory.rs`
à `crate::rs_factory`. Ils sont ici parce que la mission donne `src/recipe_utils/`
comme seule zone d'écriture et que d'autres agents écrivent ailleurs en même
temps. Quand la frontière se lève :

| Fichier ici | Destination | Raison |
| --- | --- | --- |
| `chain.rs` | `src/colony_requests/chain.rs` (ou un `needs_player.rs` à côté) | il lit l'état d'une requête et son résolveur, tous deux déjà là |
| `delivery.rs` | `src/colony_requests/` | il complète `transition`/`assignment` sur le même objet |
| `factory.rs` | `src/rs_factory/` | il restreint `Factory::new_instance`, qui est là-bas |
| `restriction.rs`, `generic.rs` | restent | c'est bien de la recette |

Aucun de ces trois fichiers n'importe `recipe_utils` depuis l'extérieur : le
déplacement est un `git mv` plus trois `mod`/`pub use`, sans réécriture.
