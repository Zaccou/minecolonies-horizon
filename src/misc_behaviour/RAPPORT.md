# Rapport — `src/misc_behaviour`

Trois comportements isolés : la phrase de mort d'un citoyen, la taille d'un navire
pirate, la boîte surlignée temporaire. **44 tests**, quatre fichiers de code, deux
fichiers de documentation. Aucune compilation lancée (consigne de la mission), aucune
écriture hors de `src/misc_behaviour/`.

## 1. Fichiers, lignes et règles portées

| Fichier | Lignes | Dont code | Règle portée | Java |
| --- | --- | --- | --- | --- |
| `mod.rs` | 65 | 13 | la carte du dossier, et les trois prémisses du brief corrigées | — |
| `death_message.rs` | 862 | 589 | le sujet de la phrase (métier ou citoyen), l'ordre des quatre branches, les trois clés `death.fell.*`, `equals(null)` qui donne `assist`, le repli `death.attack.generic`, le crédit de mise à mort, l'arme du **causant** et jamais de l'**direct**, le lien MCPE des morts « voulues par le jeu », la seconde phrase du journal de l'hôtel de ville, et la conversion en `Text` | `CitizenCombatTracker.java:33-123`, `EntityCitizen.java:1591-1631`, `TranslationConstants.java:448-450`, `JobEntry.java:129` |
| `ship_size.rs` | 496 | 313 | les trois tailles et leurs six champs, l'échelle `<= 5` / `< 18`, le chemin du blueprint, la clé de message, la vague de débarquement, le gate `raiders < spawners * 2`, le refus d'un ordinal inconnu | `ShipSize.java:8-93`, `ColonyConstants.java:80-93`, `AbstractShipRaidEvent.java:68`, `:185`, `:216`, `:279-290`, `:519-542`, `ShipBasedRaiderUtils.java:42`, `:136` |
| `timed_box.rs` | 660 | 428 | ce que la boîte porte (position, textes ordonnés, durée, ARGB), les trois constructeurs, la troncature `getSeconds()`, le groupement du texte 3 par ligne, la coupure à 32 blocs, la géométrie en deux passes (couleur divisée par deux), le vidage avant remplissage des deux fenêtres, les sous-clés de position | `TimedBoxRenderData.java:18-93`, `WindowSupplies.java:45`, `:180-192`, `WindowHutAllInventory.java:123-145`, `HighlightManager.java:77`, `:108-116`, `ColonyWorldRenderMacros.java:24-57`, `WorldRenderMacros.java:28`, `:952-984` |
| `MANQUANT.md` | 5 trous | — | ce que l'API ne permet pas, avec la primitive qui le fermerait | — |

**Total : 2 083 lignes de fichier, 1 343 hors commentaires et lignes vides.** C'est
au-dessus des 600-900 demandés, et je le dis plutôt que de le maquiller : chaque
règle porte sa ligne Java en commentaire au-dessus du code (règle 3 du brief) et les
44 tests occupent à eux seuls la moitié des fichiers. Si le volume est un problème,
ce sont les tests qu'il faut couper, pas les sources.

## 2. Les 44 tests, et ce que chacun prouve

### `death_message.rs` (19)

| Test | Ce qu'il prouve |
| --- | --- |
| `the_subject_names_the_job_first_then_the_citizen` | `messageworkerdesc` reçoit `(clé du métier, nom)` **dans cet ordre**, `messagecitizendeathdesc` le nom seul (`:39-48`) |
| `a_citizen_with_no_combat_entry_dies_of_the_generic_cause` | `entries.isEmpty()` sort par `death.attack.generic` avant tout le reste (`:51-54`) |
| `a_named_killer_is_named_and_an_unnamed_one_is_not` | la branche par défaut : `death.attack.<cause>` + le nom du tueur en second argument (`:105-119`) |
| `a_named_weapon_adds_the_item_key_and_a_third_argument` | l'arme nommée ajoute `.item` **et** un troisième argument (`:117-119`) |
| `the_direct_entity_names_the_killer_when_the_source_has_no_entity` | quand `getEntity()` est nul, le nom vient de `getDirectEntity()` (`:115`) |
| `the_kill_credit_is_read_only_when_the_source_names_nobody` | `.player` seulement si les deux entités sont nulles **et** un crédit existe (`:110-111`) |
| `the_weapon_comes_from_the_causing_entity_never_from_the_direct_one` | une flèche tirée par un squelette nommé nomme le **squelette** : l'arme lue est celle de `entity` (`:115-116`) |
| `a_fall_without_a_fall_entry_falls_through_to_the_ordinary_branch` | `FALL_VARIANTS` sans entrée `IS_FALL` donne `death.attack.fall`, **pas** `death.fell.killer` (`:60`) |
| `a_real_fall_lists_the_fall_location_and_the_generic_one_is_the_fallback` | `requireNonNullElse(fallLocation(), GENERIC)` et la clé du lieu qui entre par le fait (`:94`) |
| `an_always_most_significant_fall_takes_the_location_branch_too` | la seconde moitié du `&&` de `:65` |
| `a_named_fall_and_the_same_last_name_end_the_message_with_finish` | deux noms égaux → `death.fell.finish` (`:80-87`) |
| `a_named_fall_against_an_anonymous_last_entry_is_an_assist_not_a_finish` | `fallMessage.equals(null)` est faux → `death.fell.assist` (`:70`), le piège que la lecture rapide rate |
| `a_fall_nobody_is_named_in_ends_with_killer` | aucun nom des deux côtés → `death.fell.killer` (`:89`) |
| `the_weapon_of_an_assisted_fall_is_the_fall_entrys_and_of_a_finished_one_the_lasts` | l'objet de l'aide vient de l'entrée de **chute** (`:73`), celui du finish de la **dernière** (`:83`) |
| `the_most_significant_fall_is_the_worst_one_and_the_first_wins_a_tie` | `getMostSignificantFall` : plus gros dégât, première à égalité, et une entrée non-chute ne compte pas |
| `an_intentional_game_design_death_carries_a_bracketed_mojang_link` | `.message` + `.link`, URL et survol du style (`:97-101`, `:21-22`) |
| `the_town_hall_describes_the_same_death_with_the_vanilla_branch_only` | **les deux phrases divergent** sur une chute : `death.fell.assist` contre `death.attack.fall` (`EntityCitizen.java:1631`) |
| `the_line_becomes_a_translatable_component_with_the_link_still_attached` | la composante garde la clé **non résolue**, le lien comme enfant, et l'URL traverse jusqu'à `TextClick::OpenUrl` |
| `the_town_hall_line_replaces_the_first_occurrence_of_the_name_only` | `replaceFirst` : une seule occurrence remplacée par `Citizen` |

### `ship_size.rs` (11)

| Test | Ce qu'il prouve |
| --- | --- |
| `the_three_sizes_keep_their_ordinals_because_the_save_stores_them` | l'ordre `SMALL, MEDIUM, BIG` = 0, 1, 2 : c'est le contrat de `:519`/`:542` |
| `five_raiders_is_a_small_ship_and_six_is_already_a_medium_one` | la borne **incluse** `<= 5` de `:79` |
| `seventeen_raiders_is_a_medium_ship_and_eighteen_is_a_big_one` | la borne **exclue** `< 18` de `:83` |
| `a_negative_raider_count_has_no_floor_and_falls_into_small` | aucune borne basse : le port n'en invente pas |
| `ten_raiders_is_the_medium_horde_size_and_still_a_medium_ship` | `MEDIUM_HORDE_SIZE` (10) n'est **pas** le seuil (18) : les confondre ferait un `BIG` dès 10 |
| `the_message_id_is_a_suffix_on_the_pirate_or_drowned_base` | `raidmessage_p1/2` et `raidmessage_u3`, et le message 4 n'est produit par aucune taille |
| `the_schematic_prefix_names_the_blueprint_under_the_ships_folder` | le chemin exact `decorations/ships/{small,medium,big}_<navire>.blueprint` |
| `a_small_wave_is_two_normal_raiders_and_no_archer_and_no_boss` | les trois compositions `:10-20` et leurs totaux (2, 3, 5) |
| `the_two_fields_nothing_reads_still_carry_their_values` | `raidLevel` et `spawnerCount` gardent leurs valeurs tout en restant lus par personne |
| `a_saved_ordinal_reads_back_and_an_impossible_one_is_refused_by_name` | 0/1/2 relus, 3 et -1 refusés **par un nom** là où Java lève |
| `a_wave_lands_only_while_the_raiders_stay_under_twice_the_spawners` | le gate `:279`, et le produit qui sature au lieu de déborder |

### `timed_box.rs` (14)

| Test | Ce qu'il prouve |
| --- | --- |
| `a_fresh_box_carries_its_position_only` | les quatre défauts de la classe : pas de texte, durée `null`, blanc opaque |
| `the_builders_append_text_and_keep_the_order` | `addText` ajoute (ne remplace pas), et quatre textes font **deux** lignes (3 + 1) |
| `a_box_without_duration_never_expires` | `null` ne teste rien, même à 40 millions de ticks (`HighlightManager.java:111-115`) |
| `a_sixty_second_box_lives_exactly_twelve_hundred_ticks_and_is_stopped_after` | expiration **strictement après** `start + 1200`, `stop` sans `render`, groupe emporté |
| `a_duration_with_milliseconds_is_truncated_to_whole_seconds` | `getSeconds()` tronque : 1 500 ms valent vingt ticks, pas trente |
| `re_adding_the_same_subkey_replaces_the_box_and_restarts_its_timer` | la sous-clé remplace et le minuteur repart de zéro (`:77`) |
| `a_fault_box_carries_the_fault_key_the_alert_colour_and_a_minute` | la boîte de `WindowSupplies` : clé, `0x80FF0000`, 60 s, position de la faute |
| `placing_faults_clears_the_group_first_and_the_second_pass_leaves_nothing_stale` | `clear` **avant** les `add` (`:180-192`) : un second passage avec une faute n'en laisse aucune des trois |
| `the_locate_boxes_skip_empty_racks_and_take_the_colour_of_the_inventory_window` | un rack vide ne fait pas de boîte, et la couleur vient de `ui_window_03` sans être recopiée |
| `two_racks_on_the_same_block_share_one_box_because_the_subkey_is_the_position` | la sous-clé de position : même bloc = une boîte, deux blocs = deux |
| `the_colour_survives_both_passes_and_the_ghost_one_is_halved_per_channel` | 24 arêtes × 2 passes, **fantôme d'abord**, canaux divisés par deux (`0x80FF0000` → `0x407F0000`) |
| `the_two_boxes_are_the_block_expanded_and_contracted_by_half_the_line` | la géométrie exacte : `min - 0.0125`, `max + 0.0125`, et les deux faces intérieures |
| `the_text_shows_up_to_thirty_two_blocks_away_and_no_further` | le seuil `8 * 8 * 16` (`:967`), et un texte vide ne s'affiche jamais |
| `the_distance_is_measured_from_the_corner_of_the_block_and_not_its_centre` | Java mesure depuis `worldPos.getX()` : le **coin**, pas le centre |

Deux tests du troisième fichier traversent le vrai `Highlights::frame` de
`crate::manager_01::highlight` (celui de `manager_01` n'est pas simulé) : la durée de
vie et l'ordre de retrait sont donc prouvés sur le gestionnaire réel, pas sur une
réécriture.

## 3. Ce que je n'ai pas pu vérifier, et que je dis

1. **Le corps de `CombatTracker.getMostSignificantFall()`.** La méthode est privée
   dans le vanilla et **absente de cette machine** (aucune source vanilla, le jar
   n'est pas décompressé). La règle implémentée (« plus gros dégât parmi les entrées
   `IS_FALL`, la première l'emporte à égalité », la comparaison étant `>` chez
   vanilla) vient de la lecture de vanilla 1.20.1, pas d'un fichier de ce dépôt. Le
   mod ne la redéfinit pas — il l'appelle. Si l'ordre interne diffère, seul
   `most_significant_fall` change, et il tient en huit lignes.
2. **Les membres de `FallLocation` autres que `GENERIC`.** Le mod n'en nomme aucun
   (`CitizenCombatTracker.java:94` se contente de `languageKey()`), et l'énumération
   est vanilla. Le port ne recopie donc pas les six ou sept valeurs : il prend la
   clé en fait (`Blow::fall_location`) et n'affirme que
   `death.fell.accident.generic`, celui du repli. Une liste recopiée de mémoire
   aurait été de l'invention.
3. **`Component.equals` contre l'égalité de chaînes.** Java compare des composantes
   (style compris) pour décider entre `assist` et `finish` ; le port compare le
   texte des noms. Deux noms de même texte mais de styles différents seraient égaux
   ici et différents chez Java. Inatteignable en pratique (deux entités nommées),
   mais c'est un écart, et il est dans la note du module.
4. **`String.replaceFirst` prend une expression régulière.** Le nom du citoyen est
   utilisé comme motif : un nom contenant `.` ou `(` se comporte autrement, et un
   nom `(` lève `PatternSyntaxException` chez Java. Le port remplace
   **littéralement** (`event_cause`), faute d'expression régulière dans ce crate —
   en ajouter une dépendance pour cette ligne serait disproportionné.
5. **`BlockPos.toString()`.** Java s'en sert comme sous-clé
   (`WindowHutAllInventory.java:140`). Le port garde l'**unicité** (trois nombres) et
   ne prétend pas reproduire le texte exact de Java, qui n'est pas une règle ici.
6. **Les deux champs morts de `ShipSize`.** `raidLevel` et `spawnerCount` ne sont lus
   nulle part : mesuré par `grep -rn '\.raidLevel\b'` et sur `spawnerCount` (une
   écriture, zéro lecture, sur les 4 377 fichiers Java). C'est vrai **de l'arbre
   mesuré** ; un autre commit peut les lire.
7. **Le dessin de la boîte.** La géométrie est calculée, la couleur et l'ordre des
   passes sont testés, mais **rien ne s'affiche** : pas de hook souscrit dans
   `lib.rs` (hors de mon dossier), pas de `GREATER` de profondeur, largeur en pixels
   contre blocs, aucun texte dans le monde. Les trois écarts sont dans `MANQUANT.md`
   §M-3, avec la primitive qui les fermerait.
8. **La conversion en `Text`.** Vérifiée par lecture des sources du SDK
   (`Text::translate` `text/mod.rs:220-227`, `TextStyle::default()` `:295-311` et
   champs publics, `TextClick::OpenUrl` `:143-145`, `TextHover::Text` `:169-172`,
   `with_style` `:237`) et par un test qui lit le `Debug` de l'arbre produit — elle
   n'a **pas été exécutée**.
9. **Aucune compilation lancée**, conformément à la consigne de la mission (le
   `AGENTS.md` du dépôt demande de lancer `port-check` ; la mission l'interdit
   explicitement, et c'est la mission que j'ai suivie). Ce que j'ai fait à la place :
   `rustfmt --edition 2024 --emit stdout` sur les quatre fichiers, qui **parse** sans
   compiler — code 0 sur les quatre. Un `cargo test` peut encore révéler une erreur
   de type ; les points que j'ai vérifiés à la main sont les dérivations (`Copy` sur
   une structure à `String` aurait échoué), les comparaisons `&[String]` contre des
   tableaux de `&str`, et l'ombre d'une fonction par une variable locale dans
   `segments()`.

## 4. Les prémisses du brief, corrigées

- **« Aucune occurrence de ces noms dans le code » : vrai pour les trois classes,
  trompeur pour une.** `HighlightManager` **est déjà porté** avec 13 tests
  (`crate::manager_01::highlight`), et `TimedBoxRenderData` est déjà nommé comme
  manquant dans deux fichiers (`ui_window_03/MANQUANT.md:118-121`,
  `manager_01/MANQUANT.md`). Ce qui manquait est la **charge utile** de la boîte ;
  `timed_box.rs` s'y branche et ne réécrit ni les durées ni l'ordre du retrait.
- **`ShipSize` manque, mais deux de ses constantes existent.** `SMALL_HORDE_SIZE` et
  `BIG_HORDE_SIZE` sont déjà dans `crate::manager_03::raid` et sont **réutilisées** ;
  seule `MEDIUM_HORDE_SIZE` (10) a été ajoutée ici, avec sa source.
- **« les messages de mort d'un citoyen » : il y en a deux**, et ils divergent sur une
  chute mortelle. Les deux sont portées, la divergence est un test. La seconde a un
  destinataire déjà porté : `crate::manager_04::events::Description.cause`
  (`KEY_DEATH_CAUSE = "deathCause"`, `CitizenDiedEvent.java:23`, `:62`) range la
  chaîne que `event_cause` fabrique — le module la rangeait, rien ne la produisait.
- **La couleur de la boîte de la loupe n'est pas recopiée** : elle est empruntée à
  `crate::ui_window_03::inventory::highlight`, et un test vérifie la valeur qui en
  sort (`0x80FF0700` pour un exemplaire). Idem pour les clés de faute
  (`crate::ui_window_07::supplies::Fault::key`).

## 5. Ce que le dossier ne contient pas, volontairement

- **Aucun accès au monde, au temps, au hasard ou au disque** : les trois fichiers
  sont des règles et des données, comme `crate::manager_01` et `crate::colony`. Ce
  qui les exécute est en haut (`lib.rs`), pas ici.
- **Aucun `unwrap()` sur une donnée venue d'un fichier** : le seul refus de lecture
  (`from_saved_ordinal`) est un `Result` avec un refus nommé.
- **Aucune nouvelle dépendance** : `mod_api` (déjà dans `Cargo.toml`) et `std`.
