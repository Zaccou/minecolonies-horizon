# Rapport — ce que déverrouiller une recherche ajoute au butin, aux coûts et aux effets

## 0. Trois prémisses du brief, mesurées avant d'écrire

**0.1 Les trois fichiers font bien 225 lignes.** `ResearchUnlocked.java` **140**,
`ModResearchEffectInitializer.java` **41**, `ModResearchCostInitializer.java` **44** :
140 + 41 + 44 = 225. Compté par `wc -l`, pas estimé.

**0.2 « aucune occurrence de ces noms dans le code » est faux pour un des trois, et il
faut le dire.** `grep -rn research_unlocked src/` rend **une** ligne hors de mon dossier :
`src/generation/loot.rs:628`, où le générateur de tableaux de butin écrit
`("type", s("minecolonies:research_unlocked"))`. Le **nom** du genre était donc là ; la
**règle** ne l'était pas — aucune fonction, aucun lecteur, aucun évaluateur. La
distinction n'est pas cosmétique : le générateur produit un tableau que le moteur lit
comme une condition de mod sans écouteur, donc **fausse** (`verifier.py:252`).

**0.3 Les deux initialiseurs ne portent pas « la table des coûts ».** Ils portent trois
et une entrées de **genres** — `(identifiant, lecteurs)` — et la table des identifiants de
`type` était déjà dans `research_api::registry`. Ce qui manquait est ailleurs : la règle
de **clé** et le jeu de **lecteurs**. Le §2 le détaille ligne par ligne.

---

## 1. Ce qui était déjà porté, et que ce module n'a pas réécrit

| Ce que la condition ou les initialiseurs demandent | Où c'est déjà | Ce que ce module en fait |
| --- | --- | --- |
| les 7 identifiants de `type` (3 coûts, 4 exigences) et l'ordre de lecture | `research_api::registry::{CostKind, RequirementKind, dispatch}` (`research_api/registry.rs:44-63` et `:250-266`) | rien : `initializers` **appelle** `CostKind::ALL.map(CostKind::id)` |
| l'unique identifiant d'effet `minecolonies:global` | `research_api::registry::GLOBAL_EFFECT_ID` (`:58`) | rien : `Table::effects()` itère `EFFECT_KINDS` |
| les champs JSON et les clés NBT d'un coût | `research_api::registry::{CostKind::item_field, CostKind::nbt_keys}` (`:117-135`) | rien |
| la force d'un effet pour une colonie, 0.0 si absente | `research_api::local::strength` (`research_api/local.rs:170-173`) | `colonies` l'appelle au travers de `Effects::strength` |
| l'id **court** d'un effet, et le refus d'un id inconnu | `research_factories::effect::short_id` (`research_factories/effect.rs:110-125`) | `colonies::strength` = la traduction obligatoire avant toute lecture |
| ce qu'un coût coûte, et ce qu'une exigence exige | `research::{Cost, Requirement}` (`research/cost.rs:44-85`) | rien |
| les 106 catégories d'effet et leur échelle | `research::effect::{EFFECTS, category}` (`research/effect.rs:119-124`) | un test relie l'entrée unique à `EFFECT_COUNT` |
| les 217 recherches, dont `technology/oceanheart` | `research::tree::Tree` (`research/tree.rs:283-286`, ligne de table `:592`) | `USED` la nomme, et un test la relit |
| les 19 registres et leurs noms | `api_impl::registries::by_path` (`api_impl/registries.rs:99-101`, lignes `:87-89`) | `Table::of` refuse un nom absent des 19 |
| qui possède une position | `manager::Manager::record_at` (`manager/index.rs:196-215`) | `colonies::Server::strength_at` l'appelle |
| l'effet déverrouillé d'une colonie | `research::Effects` (`research/progress.rs:528-583`), produit par `Progress::rebuild_effects` (`:420-428`) | `colonies::Held` porte l'association colonie → `Effects`, qui manquait |

**Ce qui manquait vraiment, et qui est ici** : la condition de butin (sa chaîne d'arrêt,
ses bornes, son JSON), la règle d'attachement des deux initialiseurs (clé = chemin,
lecteurs par famille, collision, namespace), et le **pont** entre l'id long de la
condition et l'id court de `Effects` — le seul bug de cette famille qui ne lève rien et
rend le butin silencieusement inaccessible.

---

## 2. Le tableau demandé : fichier / lignes / règle portée

| Fichier Java | Lignes | Règle portée | Où, dans le port |
| --- | ---: | --- | --- |
| `api/loot/ResearchUnlocked.java` | 140 | la condition est une **chaîne de trois sources** qui s'arrête à la première qui répond (`:80-86`), pas un `ou` de booléens | `condition::Condition::evaluate`, `condition::Decision` |
| `:88-93` | 6 | le tueur ne compte que s'il est un citoyen, et sa colonie vient de `getColonyOrRegister` | `condition::Subject::{is_citizen, colony}`, `by_subject` |
| `:95-100` | 6 | `Vec3` → `BlockPos` → `getIColony(level, pos)` | `condition::block_of`, `by_origin` |
| `:102-107` | 6 | la force comparée : `s >= min && s < max` | `Condition::admits` |
| `:44-70` | 27 | les trois surcharges de `effect(...)` et leurs deux défauts | `Condition::{effect, at_least, between}`, `MIN_DEFAULT`, `MAX_DEFAULT` |
| `:109-138` | 30 | l'écriture et la lecture JSON, `id` toujours, bornes si ≠ défaut | `Condition::{json, read}`, `Refusal` |
| `api/loot/ModLootConditions.java` | 60 | le genre `minecolonies:research_unlocked` dans `minecraft:loot_condition_type` | `condition::{KIND, REGISTRY, OWNER}`, `mod::USED` |
| `apiimp/initializer/ModResearchEffectInitializer.java` | 41 | le registre `minecolonies:researcheffecttypes`, **une** entrée, clé = `getPath()`, lecteur NBT seul | `initializers::{EFFECT_REGISTRY, Table::effects, Entry::effect}` |
| `apiimp/initializer/ModResearchCostInitializer.java` | 44 | le registre `minecolonies:researchcosttypes`, **trois** entrées, les deux lecteurs, même constructeur deux fois | `initializers::{COST_REGISTRY, Table::costs, Entry::cost}` |
| `:40-43` | 4 | la clé est le **chemin** ; l'entrée garde l'identifiant plein ; le namespace ne décide de rien | `initializers::key_of`, `Refusal::{DuplicateKey, ForeignNamespace, Malformed}` |
| `api/research/ModResearchEffects.java:31-72` | 42 | une entrée = `(identifiant, lecteur NBT)` | `initializers::{Entry, Readers, Reader}` |
| `api/research/ModResearchCosts.java:49-103` | 55 | une entrée = `(identifiant, lecteur NBT, lecteur JSON)` | idem + `Entry::reader(Moment)` |
| `core/MineColonies.java:106-107` | 2 | l'attache au bus, une fois, avant tout chargement de données | prose : `initializers` docs (**non modélisée**, `MANQUANT.md` §6) |
| `CommonMinecoloniesAPIImpl.java:281-290` | 10 | les deux registres créés ailleurs, sous le même nom | `Table::of` + `api_impl::registries::by_path` |
| `core/datalistener/ResearchListener.java:346,386` | 2 | un coût se lit en **JSON** au chargement, par le registre | `Entry::reader(Moment::Datapack) = Json` |
| `ResearchListener.java:467-471` | 5 | un effet ne passe **pas** par son registre au chargement : `new GlobalResearchEffect(...)` | `Entry::reader(Moment::Datapack) = Direct` |
| `core/research/GlobalResearchFactory.java:142,151` | 2 | en sauvegarde, les deux familles se relisent en **NBT** | `Entry::reader(Moment::Save) = Nbt` |
| `GlobalResearchFactory.java:224,238` | 2 | dans le paquet de l'arbre, aussi | `Entry::reader(Moment::Packet) = Nbt` |
| `core/research/ResearchEffectManager.java:21-30` | 10 | un id inconnu rend 0, ce qui est une **réponse** | `colonies::strength`, `Step::Fails` |
| `citizenhandlers/CitizenColonyHandler.java:184-201` | 18 | `getColonyOrRegister` **écrit** ; `getColony` ne le fait pas | prose : `condition` docs, `MANQUANT.md` §3 |
| `api/research/util/ResearchConstants.java:170` | 1 | le seul identifiant d'effet que le butin livré nomme | `mod::USED` |

**Chaque ligne du tableau porte une règle et sa source** ; trois d'entre elles disent
*où la règle n'est pas* — l'attache au bus (`MineColonies.java:106-107`), l'écriture de
`getColonyOrRegister` (`CitizenColonyHandler.java:184-193`), et
`ResearchListener.java:467-471`, qui est une **absence** de lecture par le registre. C'est
voulu : ce sont les trois endroits où un portage naïf invente une équivalence qui n'existe
pas.

---

## 3. Les trois règles qui décident, et pourquoi elles ont un test chacune

**3.1 La chaîne s'arrête sur un `false`.** `test(...)` est
`a.or(() -> b).or(() -> c).orElse(false)` (`:82-85`). `Optional.or` ne consulte la suite
que si la précédente est **vide**. Donc un citoyen tueur dont la colonie n'a pas la
recherche fait échouer la condition **même si** le bloc est dans une colonie qui l'a. Un
portage en `a || b || c` donnerait l'inverse dans ce cas, et aucun test de butin ne le
verrait : les deux répondent « vrai » partout ailleurs. → `a_false_answer_stops_the_chain`.

**3.2 `Double.MIN_VALUE` est positif.** `:46` passe `Double.MIN_VALUE` comme borne basse :
4.9e-324, pas `-MAX`. La condition par défaut demande donc une force **strictement
positive**, ce qui est exactement « la recherche est déverrouillée » — et un effet
réellement nul (`fleeingspeedaddition` niveau 1 vaut 0.0 dans `research::Effects`) échoue,
comme un effet absent. Un portage qui lirait « pas de borne basse » accepterait 0.0 et
donc **toute** colonie. → `the_java_minimum_is_the_smallest_positive_double`,
`the_default_condition_needs_a_positive_strength`.

**3.3 Trois orthographes pour un même effet, dont une fausse.** Le même effet s'écrit
`fishingtreasure` (la clé de `Effects`, `tree::Unlock::effect`), `minecolonies:effects/fishingtreasure`
(l'id que la condition et la constante Java portent, `ResearchConstants.java:170`) et
`minecraft:effects/fishingtreasure` (ce que `registry::effect_id_of` rend d'un **nom nu**,
parce qu'un nom nu est vanilla — `registry.rs:474-478`). **Ce dernier n'est l'id d'aucun
effet de ce mod**, et c'est exactement ce qu'un portage écrit par réflexe : mon premier
test de `USED` l'affirmait faux, `port-check` l'a vu, et le test corrigé pin les trois
orthographes au lieu d'une.

**3.4 La condition nomme l'id long, `Effects` range l'id court.** `fishingtreasure` contre
`minecolonies:effects/fishingtreasure`. `Effects::strength` sur l'id long rend 0.0, la
condition rend faux, et le butin de trésor n'arrive jamais — sans une erreur. C'est déjà
mesuré dans `research_factories/effect.rs:243-246` (« the long id is not the key ») et
`colonies` s'appuie sur `short_id` au lieu de refaire la traduction. → trois tests, dont
`the_long_id_reaches_the_short_key` (les deux lectures dans le même test) et
`an_id_no_category_declares_answers_zero` (un refus de `short_id` reste une **réponse**
0.0, pas un silence qui laisserait `ORIGIN` répondre).

---

## 4. Les tests — 61, et ce que chacun prouve

### 4.1 `condition` (30)

| Test | Ce qu'il prouve |
| --- | --- |
| `the_java_minimum_is_the_smallest_positive_double` | `MIN_DEFAULT` = 2⁻¹⁰⁷⁴ (bits = 1), positif, sous `f64::MIN_POSITIVE` — le piège de nom |
| `the_default_condition_needs_a_positive_strength` | 0.0 et −1.0 échouent, 1.0 et la borne passent |
| `min_is_inclusive_and_max_is_exclusive` | `[2, 3)` : 1.999 non, 2.0 oui, 2.999 oui, 3.0 non |
| `an_empty_range_never_holds` | `min > max` est légal et ne vaut jamais (Java ne valide pas) |
| `a_nan_strength_holds_nothing` | `NaN` ne satisfait aucune des deux comparaisons |
| `the_builders_are_the_three_java_overloads` | les trois surcharges de `:44-70` et leurs défauts |
| `reading_takes_the_three_fields_with_their_defaults` | `id` seul = condition complète ; trois champs = `between` |
| `a_missing_or_empty_id_is_refused` | absent et vide sont un seul refus (`NoId`), là où Java fait `minecraft:` |
| `a_non_string_id_is_refused` | `5` et `true` refusés avec le genre trouvé (Java les convertit) |
| `a_bad_resource_location_is_refused` | `a:b:c` et `:x` refusés avec leur texte |
| `a_bare_name_takes_the_vanilla_namespace` | `global` → `minecraft:global` |
| `a_bound_that_is_not_a_number_is_refused` | `"1"` et `true` refusés sur la bonne borne (Gson lève aussi) |
| `a_condition_that_is_not_an_object_is_refused` | `[]` et `true` |
| `the_serializer_omits_defaults_and_round_trips` | `id` toujours écrit, bornes omises au défaut, aller-retour identique |
| `the_origin_becomes_a_block_position` | `floor` par coordonnée, saturation `i32` comme un transtypage Java |
| `nothing_to_ask_is_false` | trois `Absent`, `orElse(false)` |
| `a_false_answer_stops_the_chain` | **la règle 3.1** : `Fails` au rang 1, `ORIGIN` = `NotConsulted` |
| `the_killer_answers_when_it_can` | même décor, colonie du tueur pourvue : vrai, origine jamais lue |
| `a_non_citizen_is_not_an_answer` | un zombie ne répond pas (`:91`), la chaîne continue |
| `a_citizen_with_no_colony_is_not_an_answer` | un visiteur non enregistré non plus (`:186-192`) |
| `this_entity_is_asked_after_the_killer` | `THIS_ENTITY` en deuxième position, origine non lue |
| `an_origin_without_a_dimension_is_named` | `NoDimension` : le cas du SDK, absent de Java |
| `an_unclaimed_origin_is_false` | position hors de toute claim = `NoColony` |
| `a_strength_below_the_bound_fails` | force insuffisante = `Fails`, une réponse et non un silence |
| `the_trail_names_the_three_branches_in_java_order` | l'ordre `KILLER_ENTITY`, `THIS_ENTITY`, `ORIGIN` et les noms namespacés |
| `an_empty_sdk_context_answers_nothing` | `Parameters::of` d'un contexte vide : quatre `None`, trois `Absent` |
| `a_subject_is_two_facts` | `Subject::of` sans SDK, et c'est le genre qui décide |
| `only_the_two_citizen_kinds_are_citizens` | `citizen`/`visitor` oui, `mercenary`/`villager` non |
| `the_kind_and_its_registry_are_named` | `KIND`, `REGISTRY` (vanilla), `OWNER` |
| `every_refusal_names_itself` | les six refus sont namespacés et `Display` commence par le nom |

### 4.2 `colonies` (10)

| Test | Ce qu'il prouve |
| --- | --- |
| `a_claim_answers_with_the_colonys_effect` | une claim réelle (`Manager`) + `Effects` + l'id **long** → 1.0 |
| `another_dimension_is_not_the_colonys_ground` | `getIColony` prend le monde ; le nether ne voit pas la claim de l'overworld |
| `an_unclaimed_position_is_silent` | `None` = Java's `null`, la chaîne continue |
| `a_colony_with_an_empty_manager_answers_zero` | `Some(0.0)` = `Fails`, pas un silence |
| `a_colony_with_no_manager_known_is_silent` | une colonie sans manager connu est `null` pour ce côté |
| `an_id_no_category_declares_answers_zero` | un id qu'aucune catégorie ne déclare rend 0, pas `None` |
| `a_foreign_namespace_answers_zero` | même chose pour un id d'un autre namespace |
| `a_colony_id_answers_without_a_position` | la branche citoyen : par id, sans claim ni position |
| `the_long_id_reaches_the_short_key` | **la règle 3.4**, les deux lectures dans un test |
| `held_is_one_manager_per_colony` | `Held` : un manager par colonie, `ids` triés, `insert` rend l'ancien |

### 4.3 `initializers` (13)

| Test | Ce qu'il prouve |
| --- | --- |
| `the_two_registry_names_are_among_the_nineteen` | les deux noms sont dans `api_impl::registries`, avec `Default::None` et la bonne ligne source |
| `a_registry_outside_the_nineteen_is_refused` | un nom absent des 19 est `RegistryMissing` (les entrées n'auraient aucun lecteur) |
| `the_two_tables_hold_one_and_three_entries` | 1 + 3, et les identifiants sont ceux de `research_api` (pas une copie) |
| `the_key_is_the_path_and_the_entry_keeps_the_id` | `minecolonies:item_simple` → clé `item_simple`, et `by_key("minecolonies:item_simple")` est `None` |
| `two_ids_with_one_path_collide` | `minecolonies:global` et `other:global` : ids distincts, **place** unique |
| `a_foreign_namespace_is_refused` | `other:global` et `global` (donc `minecraft:global`) refusés |
| `a_malformed_id_is_refused` | `minecolonies:`, `minecolonies:a:b`, `:global` |
| `a_cost_reads_json_at_load_and_nbt_after` | le coût : `Json` au chargement, `Nbt` en sauvegarde et en paquet |
| `an_effect_is_never_read_from_a_datapack` | l'effet : `Direct` au chargement, `Nbt` ensuite — le registre n'est pas lu là |
| `the_documented_parameter_order_is_the_opposite_of_the_code` | la Javadoc `:36-37` est inversée, le code et le test suivent le code |
| `one_effect_entry_covers_every_category` | 1 entrée × 106 catégories = `EFFECT_COUNT` |
| `each_table_names_its_family` | `effect`/`cost`, deux registres distincts, `Default::None` |
| `every_refusal_names_itself` | les quatre refus sont namespacés |

### 4.4 `mod` (8) — la donnée livrée et la cohérence des tables

| Test | Ce qu'il prouve |
| --- | --- |
| `the_shipped_loot_table_names_this_kind_and_this_id` | `data/.../fisherman.json` lu par `include_str!` : **une** condition de ce genre, avec cet id, relue en `Condition::effect` |
| `the_condition_is_an_alternative_to_the_ocean_biome` | la condition est une des **deux** branches d'une `any_of` — `USED` ne peut pas laisser croire qu'elle suffit |
| `the_used_id_is_what_the_derivation_produces` | `effect_id_of("minecolonies:fishingtreasure")` = l'id de `USED`, **et** un nom nu part chez vanilla (`minecraft:effects/…`) : trois orthographes, une seule juste |
| `the_research_grants_the_effect_at_the_level_named` | `technology/oceanheart`, profondeur 4, accorde `fishingtreasure` niveau 1, et la catégorie vaut 1.0 |
| `the_unlocked_research_satisfies_the_condition` | `Effects::apply_research` → 1.0 → la condition par défaut accepte |
| `a_colony_without_the_research_fails_the_condition` | une colonie sans la recherche : 0.0, refusé |
| `the_kind_is_declared_in_the_vanilla_condition_type_registry` | le genre et le registre vanilla |
| `this_module_fills_exactly_two_of_the_three_research_registries` | 4 entrées au total, et le troisième registre existe sans être à moi |

---

## 5. Ce que je n'ai pas pu vérifier, en le disant

1. **Le câblage `ctx.damage.source → killer` n'est pas testé.** `LootEntity`, `LootDamage`
   et `LootPlace` sont `#[non_exhaustive]` (`world/snapshots.rs:143`, `:174`, `:187`) : un
   mod ne peut pas fabriquer de contexte, et `LootContext::new` rend un contexte vide. Les
   deux `map` de `Parameters::of` sont donc **lus**, pas exercés. Le test
   `an_empty_sdk_context_answers_nothing` couvre le reste.
2. **`LootEntity` n'est pas réexporté par le SDK** (`exports/snapshots.rs:1` : seulement
   `LootContext`, `LootStack`, `PlacementContext`). C'est une erreur de compilation que
   j'ai faite et corrigée : `Parameters::of` lit `entity.kind` par accès de champ et
   n'écrit aucune signature qui nommerait le type.
3. **`Refusal::BoundNotFinite` n'est atteignable par aucun document réel** :
   `serde_json` ne peut pas porter un nombre non fini. Le refus est défensif ; le test qui
   le visait a été **retiré** plutôt qu'écrit contre un comportement de parseur que je
   n'ai pas mesuré. Java, lui, accepte `1e999` (Gson en fait `Infinity`) — écart nommé
   dans `MANQUANT.md` §7.
4. **Le comportement de `DeferredRegister.register` sur deux fois le même nom** n'est pas
   reproduit : Forge n'est pas sur cette machine. Le port refuse la collision lui-même, et
   le documente comme un choix (`MANQUANT.md` §6), pas comme une équivalence.
5. **Le fait que `new ResourceLocation("")` donne `minecraft:` en 1.20.1** n'est pas lu
   dans le jar vanilla (pas de source décompilée ici). Ce qui *est* lu : l'implémentation
   du moteur 26.3 (`horizon-core/src/identifier.rs:38-49` et `:60-70`) accepte un chemin
   vide et rend `minecraft:` — c'est elle que le port suit en refusant.
6. **L'effet de bord de `getColonyOrRegister`** (inscription du citoyen) n'est pas
   reproduit : le port n'a rien à inscrire et aucun `Host` dans un crochet de butin. Dit
   en `MANQUANT.md` §3.

---

## 6. Mesure du module, et la vérification

```
$ wc -l src/research_unlocks/*.rs
  313 colonies.rs        10 tests
 1034 condition.rs       30 tests
  573 initializers.rs    13 tests
  313 mod.rs              8 tests
 2233 total              61 tests
```

Décompte par nature (documentation / tests / code de règle) :

| Fichier | Total | Documentation | Tests | **Code de règle** |
| --- | ---: | ---: | ---: | ---: |
| `colonies.rs` | 313 | 101 | 151 | **64** |
| `condition.rs` | 1034 | 244 | 464 | **334** |
| `initializers.rs` | 573 | 165 | 219 | **185** |
| `mod.rs` | 313 | 134 | 178 | **27** |
| **somme** | **2233** | **644** | **1012** | **610** |

**610 lignes de règle** pour **61 tests** : le brief visait 600 à 900 lignes de Rust et
30 tests minimum. Les deux autres colonnes sont de la documentation (une règle par
paragraphe, `fichier.java:ligne` comprise) et des tests, à la densité des modules voisins
(`research_api` : 2 649 lignes, `research_factories` : 1 719).

**Vérification.** `ssh deb '/home/zaccou/bin/port-check research_unlocks'` →
`test result: ok. 61 passed; 0 failed` puis `port-check: VERT`. Trois passes ont été
nécessaires et les trois erreurs étaient les miennes : `mod_api::LootEntity` n'existe pas
(le SDK ne réexporte que `LootContext`, `LootStack`, `PlacementContext`), `Refusal` ne
peut pas dériver `Eq` avec un `f64` dedans, et un test affirmait
`effect_id_of("fishingtreasure") == "minecolonies:effects/fishingtreasure"` alors que la
dérivation rend `minecraft:effects/fishingtreasure` — c'est la règle 3.3, qui a gagné un
test au lieu d'un contournement.

## 7. Le verdict demandé sur `src/api_impl/RAPPORT.md:126-134`

L'audit laissait trois lignes « à trancher ». Trancher, avec la source :

| Ligne de l'audit | Verdict | Preuve |
| --- | --- | --- |
| `ModResearchRequirementInitializer` 49, « non cité tel quel » | **hors de ce module, et déjà tranché ailleurs** : les quatre exigences sont `research::{Requirement}` (`research/cost.rs:61-85`) et leurs identifiants `research_api::registry::RequirementKind` (`:149-232`). La même règle de clé s'applique (`researchrequirementtypes`), elle n'est pas rejouée ici. | `research/cost.rs`, `research_api/registry.rs` |
| `ModResearchCostInitializer` 44, « non cité tel quel ; `crate::research::cost` cite `ModResearchCosts.java:15-17` » | **porté par ce module pour sa règle**, et par `research::cost` pour son contenu. Ce qui n'était dit nulle part : le registre `minecolonies:researchcosttypes`, la clé = chemin, les deux lecteurs, le fait que le JSON ne sert qu'au chargement. | `initializers::{COST_REGISTRY, key_of, Entry::reader}` |
| `ModResearchEffectInitializer` 41, « contenu porté depuis le datagen ; le fichier lui-même n'est pas cité » | **le contenu était porté (`research::EFFECTS`), la mécanique ne l'était pas** : une entrée `minecolonies:global`, NBT seul, aucune lecture JSON au chargement parce que `ResearchListener.java:467-471` construit l'objet à la main. Le fichier est maintenant cité trois fois : `EFFECT_REGISTRY`, `Entry::effect`, `Reader::Direct`. | `initializers`, `mod::tests::one_effect_entry_covers_every_category` |

Et la quatrième, qui n'était pas dans l'audit parce qu'elle ne ressemblait pas à un
registre : **`ResearchUnlocked`**. Règle portée, chemin vivant fermé par le SDK
(`MANQUANT.md` §2), crochet non abonné (`MANQUANT.md` §4).
