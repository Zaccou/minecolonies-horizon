# Audit de fidélité — `src/structures`

Date : 23/11/2026. Périmètre : `src/structures/` (5 fichiers, 2 830 lignes, 55 tests).
Java de référence : `minecolonies-src`, `strukturize-src`, et le moteur `horizon` pour les
trois formules de transformation.

**Aucun code n'a été modifié, et rien n'a été compilé** (règle 2 du brief : la machine a déjà
gelé deux fois sur deux compilations concurrentes). Les correctifs ci-dessous sont donc des
deltas **relus mais non compilés** : chacun dit quel test le couvre, et ce test est écrit pour
échouer sur le code actuel. Les cinq fichiers et leur doc sont vérifiés ligne à ligne ; ce qui
suit est ce qui ne tient pas.

---

## 0. Verdict en une page

**Ce qui tient, vérifié pièce par pièce** (rien à corriger) :

| Affirmation du module | Vérifiée contre |
| --- | --- |
| 23 styles, 9 515 `.nbt`, 1 691 fichiers sans niveau, 54 `Kind` | corpus, mesuré (`§7`) |
| `foldersToHuts` = 49 lignes sur 54 kinds ; 5 kinds sans dossier | `BlueprintMapping.java:57-72` |
| `styleMapping` = 20 clés + 10 `…alternative` ; 3 alias pré-1.14 | `:25-55` |
| `runForAlt` écrit `alt<name>`, `runForStyle` le chemin nu | `:150-175` |
| `getPathMapping` replie sur `":"+hut` (donc sur le chemin nu) | `:140-143`, `:101` |
| `getBlueprintLevel` = **un** chiffre final, sinon `-1` | `Utils.java:199-219` |
| `with_level` réécrit le dernier caractère | `WorkOrderBuilding.java:64-65` |
| `turn_from_count` = 1/2/3 sinon `NONE` | `BlockPosUtil.java:1011-1024`, `Constants.java:15-17` |
| `transform` = miroir **puis** rotation, pivot 0 | `StructureTemplate::transform`, `template.rs:479-497` |
| `size` d'un quart de tour échange x et z | `Blueprint.java:649-663` |
| l'ancre est tournée avec le template (`boxed`) | `Blueprint.java:648`, `:671` |
| boîte = `at − ancre`, `size − 1` | `SurvivalHandler.java:296-303` |
| hauteur du monde : −64 inclus, 320 exclu | `level/mod.rs:912-918` |
| ordre des étapes d'une construction neuve / d'une amélioration / d'une démolition | `AbstractEntityAIStructure.java:765-786` |
| `CLEAR` vide **toute** la boîte (le blueprint en air ne protège rien) | `skipClearing`, `:636-648` |
| pas de `structure_void` dans le corpus : la boîte = le volume écrit | mesuré, 0 fichier / 0 cellule |

**Ce qui ne tient pas**, du plus grave au plus petit :

| # | Écart | Sévérité | Effet mesurable |
| --- | --- | --- | --- |
| É-1 | Aucune entité de blueprint n'est portée | **haute** | 1 170 bâtiments à niveau perdent leurs cadres/armures/tableaux (7 023 entités) |
| É-2 | `alt<name>` est essayé pour 4 styles où Java ne le génère pas | **haute** | mauvais bâtiment collé, silencieusement (`stonealternative`+residence) |
| É-3 | `survey` ignore les 7 973 546 cellules de substitution | **haute** | verdict faux sur 16,8 % des cellules du corpus |
| É-4 | la « fondation sous chaque colonne » n'existe pas dans Java | **haute** | `NeedsPreparation` sur un site que Java accepte |
| É-5 | deux orthographes (`<name>alt`, `<name>_alt`) que Java ne nomme jamais | moyenne | `fortressalternative`+fisherman → fichier que Java ne peut pas charger |
| É-6 | `Placing::site` compare des **tailles**, pas des boîtes | moyenne | un refus `TooBigForSite` qui ne se déclenche jamais sur un débordement |
| É-7 | `candidates` ne replie pas sur le chemin nu après un override | moyenne | `caledoniaalternative`+farmer refusé alors que `farmer1..5` existent |
| É-8 | clé `folder/base` reconstruite à la main dans 3 endroits | basse (latent) | un fichier à la racine d'un style serait introuvable |
| É-9 | pas de lecture du booléen `mirror` d'une sauvegarde | basse (manque) | `Placing` ne se construit pas depuis `(rotation, isMirrored)` |
| É-10 | `Ambiguous` ne nomme que 2 dossiers sur 3 | basse | `cavern`+tavern en a trois |
| É-11 | l'eau donne `Ready` alors que `CLEAR_WATER` est une étape | basse | `needs_work()` ment |
| É-12 | 9 références Java fausses ou décalées | basse | la règle ne se vérifie plus à la ligne citée |
| É-13 | `Entry::size` n'est pas validée | basse | une dimension nulle devient une boîte d'un bloc, sans un mot |
| É-14a-d | 5 prémisses fausses dans la doc du module et dans `MANQUANT.md` | moyenne | `MANQUANT` §1 et §2 annoncent des coûts qui n'existent pas |

Les prémisses du **brief** sont fausses sur un point, dit en `§6.0` : le Java des structures
n'est pas dans `core/structures/` ni `api/structures/`.

---

## 1. Ordre de pose, entités, variantes

### 1.1 Ce que Java fait, et où le port le porte

L'ordre n'est pas dans `src/structures`, et c'est **correct** : il est déjà porté deux modules
plus loin, et `mod.rs:36-38` le dit.

`AbstractEntityAIStructure.java:765-786` :

```java
if (removal)              → {REMOVE_WATER, REMOVE}
else if (niveau > 0 …)    → {BUILD_SOLID, WEAK_SOLID, CLEAR_WATER, CLEAR_NON_SOLIDS, DECORATE, SPAWN}
else                      → {CLEAR, BUILD_FRAME, BUILD_SOLID, WEAK_SOLID, CLEAR_WATER,
                             CLEAR_NON_SOLIDS, DECORATE, SPAWN}
```

`src/ai/facts.rs:559-612` porte les trois listes, dans l'ordre, avec les totaux annoncés
(2/5/6 alors que les tableaux font 2/6/8 — la bizarrerie de `setTotalStages` est conservée et
documentée). Les dix valeurs de `Stage` (`:503-524`) sont les dix de
`BuildingProgressStage.java:8-17`. **Aucun écart ici.**

Ce que l'ordre signifie concrètement, et qui n'est écrit nulle part dans le port :

| Étape | Filtre Java | Source |
| --- | --- | --- |
| `BUILD_FRAME` | positions marquées `hframe`/`vframe` dans la charge NBT de l'ancre | `:542-568`, `SchematicTagConstants.java:19-20` |
| `BUILD_SOLID` | blocs pleins qui tiennent sans support (`trueSolidBlocks` : non remplaçables, avec collision, **ni `Fallable`**, ni sol faible), hors déco | `skipBuilding`, `:620-626` ; `BlockUtils.java:60-64`, `:89-100` |
| `WEAK_SOLID` | blocs « sol faible » (terre, sable, gravier, feuilles) | `BlockUtils.java:808-822` |
| `CLEAR_NON_SOLIDS` | cellules où le blueprint est **air** et le monde ne l'est pas | `:418-424` |
| `DECORATE` | déco, blocs non pleins, **et blocs à gravité** (`Fallable`), qui tombent donc après le sol | `skipDecorate`, `:606-610` |
| `SPAWN` | les entités (voir É-1) | `:431-442` |

Le sens du parcours change aussi : `increment` (bas → haut) pour bâtir, `decrement`
(haut → bas) pour vider — `AbstractBlueprintIterator` + `BlueprintIteratorDefault:32-60`
(parcours en boustrophédon : x croissant aux z pairs, décroissant aux z impairs).

### É-1 — Aucune entité de blueprint n'est portée

- **Sévérité : haute.** C'est la plus grosse perte du module, et elle n'est ni dans le code ni
  dans `MANQUANT.md`.
- **Java.** Les entités sont un tag racine du template (`Blueprint.java:114-116`, `:284-294`),
  posées à l'étape `SPAWN` (`AbstractEntityAIStructure.java:431-442`) par
  `StructurePlacer.handleEntitySpawn` (`StructurePlacer.java:410-…`) et par la boucle inline
  `:265-333` :
  - `entity.deserializeNBT(compound)` puis **UUID neuf** (`:281`) ;
  - position = `entity.position() + (centre − primaryOffset)` (`:282`), avec le correctif des
    `HangingEntity` (`:283-286`) ;
  - pas de doublon : une entité de la même classe déjà à la position exacte est sautée
    (`:290-303`) ;
  - **un `Mob` n'est jamais posé en survie** (`if (entity instanceof Mob && !handler.isCreative()) continue;`, `:300`) ;
  - coût en items : `ItemStackUtils.getListOfStackForEntity` ; inconnu → l'entité est sautée,
    connu → les items sont exigés puis consommés (`:305-331`) ;
  - et une cellule dont le bloc est déjà correct **n'est pas considérée comme finie** si elle
    porte une entité (`AbstractBlueprintIterator.java:109` : `&& info.getEntities().length == 0`).
- **Port.** `Entry` ne porte que `style, path, folder, base, level, size`
  (`index.rs:51-58`) ; `Placing` porte `id, at, anchor, orientation` (`place.rs:240-252`).
  Le mot « entité » n'apparaît pas une fois dans les cinq fichiers.
- **Mesure (corpus, `§7`).** 1 248 fichiers sur 9 515 portent au moins une entité, **7 023
  instances** au total, dont **1 170 fichiers de bâtiments à niveau** (le nom finit par un
  chiffre) contre 78 décorations. Répartition : `item_frame` 5 908, `armor_stand` 679,
  `painting` 309, `item` 55, `hopper_minecart` 18, `chest_minecart` 16, `minecart` 14,
  `glow_item_frame` 11, `furnace_minecart` 9, `text_display` 2, `boat` 2.
  **Zéro monstre** : la règle `Mob` de `:300` ne se déclenche jamais sur ce corpus. Tout est
  décoratif ou conteneur — c'est-à-dire exactement ce qui fait qu'une hutte paraît habitée.
- **La donnée existe déjà.** `crate::blueprint::Structure::entities` est
  `Vec<StructureEntity { pos, block_pos, nbt }>` (`src/blueprint/structure_nbt.rs:212-238`),
  rempli par le convertisseur. Le trou n'est pas le parseur : c'est la couture
  `Index::from_files(style, path, size)` (`index.rs:218-227`), qui jette tout sauf `size`.
- **Correction.** `Entry` gagne la liste, alimentée par l'appelant comme la taille :

  ```rust
  /// Les entités du template, dans les coordonnées **non tournées** du fichier
  /// (`Structure::entities`, `structure_nbt.rs:212-221`).
  ///
  /// Java les pose à la dernière étape (`AbstractEntityAIStructure.java:431-442`,
  /// `StructurePlacer.java:265-333`) : UUID neuf, position = `pos` + origine,
  /// `HangingEntity` corrigée, `Mob` jamais en survie (`:300`), items exigés et
  /// consommés (`:305-318`), et une cellule à entité n'est jamais « déjà posée »
  /// (`AbstractBlueprintIterator.java:109`).
  pub fn entities(&self) -> &[Spawn] { &self.entities }
  ```

  `Spawn { at: [i32; 3], id: String }` suffit à `structures` (le `nbt` complet reste au
  placeur). `Placing` expose `entities_at(cell)` pour que `crate::placement` sache quoi poser.
- **Test qui tombe.** Aucun aujourd'hui — c'est la mesure du trou. Le test à écrire :

  ```rust
  #[test]
  fn a_blueprint_that_carries_entities_says_so() {
      // Measured: darkoak/agriculture/husbandry/fisherman1.nbt porte des item_frame,
      // et 1 170 des 1 248 fichiers à entités sont des bâtiments à niveau.
      let entry = Entry::parse("darkoak", "agriculture/husbandry/fisherman1", [..], spawns).unwrap();
      assert!(!entry.entities().is_empty());
      assert!(entry.entities().iter().all(|s| s.id == "minecraft:item_frame"));
  }
  ```

### É-2 — `alt<name>` est essayé pour quatre styles où Java ne le génère pas

- **Sévérité : haute.** C'est le seul écart qui colle **un autre bâtiment** sans rien signaler.
- **Java.** `styleMapping` déclare **dix** clés `…alternative` (`:46-55`), mais `runForAlt`
  n'est appelé que pour **six** d'entre elles (`:103-108`) : `medievalbirchalternative`,
  `medievaloakalternative`, `medievaldarkoakalternative`, `medievalsprucealternative`,
  `fortressalternative`, `asianalternative`. Les quatre autres — `junglealternative`,
  `woodalternative`, `stonealternative`, `caledoniaalternative` — n'obtiennent **aucune** ligne
  `:…builder`. `getPathMapping` replie alors sur `pathMapping.get(":" + hut)` (`:142`), et
  `":builder"` a été rempli par `runForStyle(foldersToHuts, "")` (`:101`) : le chemin **nu**.
- **Port.** `Style::is_alternative()` (`naming.rs:239-243`) répond « la clé finit par
  `…alternative` », et `candidates` en tire `alt<name>` **pour les dix** (`:331-333`).
  `is_alternative` et « Java a généré une variante » ne sont pas la même question.
- **Mesure.** Le corpus tranche :

  | Requête | Java (`:142` → `:101`) | Port (`naming.rs:331-338`) | Fichiers existants (mesuré) |
  | --- | --- | --- | --- |
  | `stonealternative` + residence | `original/fundamentals/residence3` | `original/fundamentals/altresidence3` | les deux (`residence1..5`, `altresidence1..5`) |
  | `stonealternative` + mysticalsite | `original/mystic/mysticalsite<n>` | `original/mystic/altmysticalsite<n>` | les deux (`mysticalsite1..5`, `altmysticalsite1..5`) |
  | `woodalternative` + residence | `original/fundamentals/residence<n>` | `original/fundamentals/altresidence<n>` | les deux |
  | `junglealternative` + residence | `jungle/fundamentals/residence<n>` | `jungle/fundamentals/altresidence<n>` | les deux (`altresidence1..5`) |

  Les deux fichiers existent dans chaque cas : le port ne refuse pas, il colle l'autre. Pour
  `woodalternative`, l'entrée explicite `:citizen → fundamentals/altresidence` (`:113`)
  n'excuse rien : c'est `citizen`, pas `residence`, et `Kind::Residence` demande `residence`
  (`AbstractBlockHut.getBlueprintName`, `:344-347`).
- **Correction.** Séparer les deux notions ; `STYLE_ALIASES` gagne la troisième colonne qui
  manque (`alternative` y est déjà, c'est la **génération** qui n'y est pas) :

  ```rust
  /// Les six clés pour lesquelles `runForAlt` écrit des lignes `alt<name>`
  /// (`BlueprintMapping.java:103-108`). Les quatre autres clés `…alternative`
  /// (`junglealternative`, `woodalternative`, `stonealternative`,
  /// `caledoniaalternative`) n'en ont aucune : `getPathMapping` replie sur
  /// `":<hut>"` (`:142`), c'est-à-dire sur le chemin **nu**. Mesuré :
  /// `stonealternative`+residence est `fundamentals/residence3`, pas `…/altresidence3`.
  const GENERATES_ALT: &[&str] = &[
      "asianalternative", "fortressalternative", "medievalbirchalternative",
      "medievaldarkoakalternative", "medievaloakalternative", "medievalsprucealternative",
  ];

  impl Style {
      /// Vrai quand Java a écrit une ligne `alt<name>` pour cette clé (`:103-108`).
      pub fn generates_alternatives(&self) -> bool {
          GENERATES_ALT.contains(&self.key)
      }
  }
  ```

  puis `if style.generates_alternatives()` dans `candidates` (`:331`) à la place de
  `style.is_alternative()`. `is_alternative()` reste — il sert à la documentation et au test
  qui distingue les 10 clés des 13 alias.
- **Test qui tombe.**

  ```rust
  #[test]
  fn only_the_six_keys_java_generates_alt_rows_for_try_the_alt_spelling() {
      // BlueprintMapping.java:103-108 — runForAlt est appelé pour six clés.
      let stone = Style::parse("stonealternative").unwrap();
      assert!(stone.is_alternative());
      assert!(!stone.generates_alternatives());
      // Java: getPathMapping("stonealternative","residence") → pathMapping.get(":residence")
      // = "fundamentals/residence" (:142, :101).
      assert_eq!(
          named(&stone, Kind::Residence),
          vec![Named::new("fundamentals", "residence")]
      );
      let oak = Style::parse("medievaloakalternative").unwrap();
      assert!(oak.generates_alternatives());
      assert_eq!(named(&oak, Kind::Builder)[0].base, "altbuilder");
  }

  #[test]
  fn a_style_java_gave_no_alt_rows_for_reads_the_plain_residence() {
      let mut index = Index::new();
      index.insert(Entry::parse("original", "fundamentals/residence1", [14, 17, 15]).unwrap());
      index.insert(Entry::parse("original", "fundamentals/altresidence1", [15, 18, 16]).unwrap());
      // AbstractSchematicProvider.java:230-231 + BlueprintMapping.java:142.
      let plain = index.resolve(&Style::parse("stonealternative").unwrap(), Kind::Residence, 1);
      assert_eq!(plain.unwrap().entry.path(), "fundamentals/residence1");
  }
  ```

  Les deux échouent aujourd'hui : le premier rend 4 candidats, le second
  `fundamentals/altresidence1`.

### É-5 — deux orthographes de variante que Java ne nomme jamais

- **Sévérité : moyenne** (le port colle un fichier différent, mais un fichier qui existe).
- **Java.** Le seul nom de variante que Java écrit est `alt<name>` (`:156`) et il ne l'écrit
  que pour **six** clés (`:103-108`). `<name>alt` et `<name>_alt` ne sont nommés par aucune
  ligne de `BlueprintMapping.java`.
- **Port.** `naming.rs:331-337` les essaie **avant** le chemin nu, pour tout style
  `…alternative`.
- **Mesure.** `<name>alt` existe dans 9 styles (birch 5, darkoak 5, fortress 18, incan 5,
  jungle 10, nordic 5, original 15, sandstone 5, shire 38) et `_alt` dans **un seul**
  (darkoak 5, `military/barracks_alt`). Trois de ces styles sont atteignables par une clé
  alternative : `fortress`, `jungle`, et `original` (par `stonealternative`/`woodalternative`).
  Deux cas nets, vérifiés fichier par fichier :
  - `fortressalternative` + `fisherman` → Java demande `agriculture/husbandry/altfisherman`
    (**absent** : fortress n'a que `altbarracks`, `altbarrackstower`, `altguardtower`,
    `althospital`, `altresidence`, `altuniversity`, `altwarehouse`), obtient un blueprint
    `null` et masque le bouton *Build* (`WindowBuildBuilding.java:323-329`) ; le port trouve
    `fishermanalt` et le colle.
  - `stonealternative` + `shepherd` → Java replie sur `:shepherd` (`:142`, `:101`) =
    `agriculture/husbandry/shepherd1` ; le port essaie `altshepherd` (absent, 0 fichier), puis
    `shepherdalt` (**présent**, 5 fichiers dans `original/`) et colle celui-là.

  Et `barracks_alt` (darkoak) est **inatteignable** : darkoak n'est pas une clé alternative, la
  branche ne s'exécute jamais.
- **Correction.** Une seule orthographe par défaut, les deux autres derrière un drapeau
  explicite (fidélité > rattrapage silencieux) :

  ```rust
  // dans candidates(), à la place des deux push :
  if style.accepts_corpus_spellings() {
      out.push(make(format!("{schematic}alt")));
      out.push(make(format!("{schematic}_alt")));
  }
  ```

  avec `accepts_corpus_spellings() == false` par défaut, et la raison écrite : Java ne les lit
  pas, donc les atteindre, c'est coller un bâtiment que le mod d'origine aurait refusé.
- **Test qui tombe.**

  ```rust
  #[test]
  fn a_variant_java_cannot_name_is_not_a_candidate() {
      let fortress = Style::parse("fortressalternative").unwrap();
      // Java: runForAlt écrit fortressalternative:fisherman → altfisherman, absent du corpus.
      let list = named(&fortress, Kind::Fisherman);
      assert_eq!(list.last().unwrap().base, "fisherman", "le chemin nu existe");
      assert!(!list.iter().any(|n| n.base == "fishermanalt"));
  }
  ```

  Il échoue aujourd'hui (`fishermanalt` est le 2ᵉ candidat).

---

## 2. Orientation et miroir

Le cœur est juste : `Orientation::transform` (`place.rs:104-120`) est
`StructureTemplate.transform` à pivot nul (`template.rs:479-497`), le miroir d'abord, la
rotation ensuite, exactement comme `RotationMirror.of = NONE.mirrorate(mirror).rotate(rotation)`
(`RotationMirror.java:133-136`) ; `size` échange x/z sur un quart de tour
(`place.rs:125-130` = `Blueprint.java:649-663`) ; `rotated` (`:158-178`) reproduit
`RotationMirror.rotate` (`:104-113`) sur les 16 combinaisons. Les tests de `place.rs` couvrent
les trois miroirs, les quatre rotations, l'ancre tournée et la composition.

### É-9 — le miroir d'une sauvegarde n'a pas de porte d'entrée

- **Sévérité : basse** (manque d'API, pas une erreur).
- **Java.** Le miroir n'est pas un état à trois valeurs dans une sauvegarde : c'est un
  **booléen**, `TAG_MIRROR` (`NbtTagConstants.java:170`), écrit par
  `AbstractSchematicProvider.java:172` (`compound.putBoolean(TAG_MIRROR, isBuildingMirrored)`)
  et relu `:195`. Les deux endroits qui collent le convertissent :
  `SurvivalHandler.java:100` (`placementSettings.mirror == Mirror.NONE ? NONE : FRONT_BACK`) et
  `WindowBuildBuilding.java:331` (`building.isMirrored() ? FRONT_BACK : NONE`).
  **`LEFT_RIGHT` n'est jamais écrit par le mod.**
- **Port.** `Mirror` a les trois valeurs (bien, c'est le moteur), `turn_from_count` existe pour
  la rotation, mais rien pour le booléen : un appelant doit écrire
  `.with_mirror(if b { Mirror::FrontBack } else { Mirror::None })` à la main, donc peut écrire
  `LeftRight` et obtenir une boîte que Java n'aurait jamais produite.
- **Correction.**

  ```rust
  impl Mirror {
      /// `TAG_MIRROR` (`NbtTagConstants.java:170`) : un booléen, converti en
      /// `FRONT_BACK`/`NONE` aux deux poses (`SurvivalHandler.java:100`,
      /// `WindowBuildBuilding.java:331`). `LEFT_RIGHT` n'est jamais écrit.
      pub const fn from_save(mirrored: bool) -> Mirror {
          if mirrored { Mirror::FrontBack } else { Mirror::None }
      }
  }
  ```
- **Test qui tombe.** Aucun : le helper n'existe pas. Test à ajouter
  (`mirror_from_save_is_the_boolean_java_stores`) : `Mirror::from_save(true)` = `FrontBack`,
  et le `Placing` de `(turn_from_count(2), from_save(true))` couvre la boîte
  `[at.x−14, at.y, at.z−12] .. [at.x, at.y+7, at.z]` (déjà l'assertion de
  `a_half_turn_and_a_mirror_flip_the_box_the_way_the_engine_writes_it`).

### É-12 — neuf citations Java fausses ou décalées

- **Sévérité : basse** (aucune ne change un comportement), mais la règle 3 du dépôt dit
  « chaque règle porte sa source », et une source fausse ne se vérifie pas.

  | Où | Ce qui est écrit | Le Java réel |
  | --- | --- | --- |
  | `place.rs:123` | `Blueprint.setRotationMirrorRelative`, `Blueprints:648-661` | `blueprints/v1/Blueprint.java:649-663` (mauvais nom de fichier) |
  | `place.rs:313` et `mod.rs:136` | `Footprint::covers` / « too big » = `AbstractSchematicProvider.java:505-521` | ces lignes sont `isInBuilding`, un test de **position** ; aucune règle de taille n'existe là (voir É-6) |
  | `terrain.rs:116` | `crate::ai::Blocks::at`, `facts.rs:156-162` | `facts.rs:171-177` |
  | `mod.rs:92` et `mod.rs:256` | `WorkOrderBuilding.java:57-60` pour le niveau d'un `REMOVE` | `:58-60` (le `case`) et `:63` (la réutilisation réelle) |
  | `mod.rs:132`, `naming.rs:384`, `naming.rs:699` | `WorkOrderBuilding.java:63-65` pour la réécriture | `:64-65` |
  | `mod.rs` (`MIN_LEVEL`) | niveau 0 = hutte jamais bâtie, `AbstractSchematicProvider.java:64` | `:64` est un commentaire ; le champ est `private int buildingLevel = 0;` en `:52`, et le test en `:411` |
  | `mod.rs` (plafonds) | `gatehouse` 3, `BuildingGateHouse.java:34` | `:35` (`MAX_LEVEL = 3`) |
  | `MANQUANT.md:52` | `Block` cinq valeurs, `facts.rs:89-102` | six valeurs, `:95-112` (É-14a) |
  | `MANQUANT.md` §7 | « 20 clés, `BlueprintMapping.java:26-53` » | 30 `styleMapping.put`, `:25-55` |

  Les autres références vérifiées sont justes : `BlueprintMapping` `:25-55`, `:46-55`,
  `:57-72`, `:101-108`, `:110-121`, `:140-143`, `:150-159`, `:166-175` ; `Blueprint.java:577-584`,
  `:641-663`, `:671` ; `SurvivalHandler.java:100-101`, `:270-277`, `:296-325` ;
  `AbstractEntityAIStructure.java:403-424`, `:431-442`, `:454-458`, `:542-568`, `:606-648`,
  `:658-672`, `:765-786` ; `AbstractEntityAIInteract.java:160-166` ; `RotationMirror.java:14-21`,
  `:104-136`, `:180-198` ; `BlockUtils.java:808-822`, `:858-861` ; `Utils.java:199-219` ;
  `BlockPosUtil.java:1011-1024` ; `Constants.java:15-17` ; `ModBuildingsInitializer.java:247`,
  `:521`, `:631`, `:638` ; `PostBox.java:63-67` ; `Stash.java:54-57` ;
  `SchematicTagConstants.java:19-20` ; `StructurePlacer.java:265-333`, `:410-…`, `:507-547` ;
  `PlacementHandlers.java:1179-1204`, `:1236-1285` ; `AbstractBlueprintIterator.java:109` ;
  `level/mod.rs:912-918`.

---

## 3. Ce qui est écrit en NBT, et ce qui ne l'est pas

### 3.1 Le corpus, mesuré

Les 9 515 fichiers convertis n'ont que cinq tags racine — `DataVersion`, `size`, `palette`,
`blocks`, `entities` — ce que `MANQUANT.md` §1 dit déjà. `src/structures` en lit **un** : le
nom (qui donne le niveau), et reçoit `size` par l'appelant.

### É-1 bis — ce que la boîte jette

| Donnée du fichier | Où elle est déjà lue | Où `src/structures` l'ignore |
| --- | --- | --- |
| `entities` (7 023 instances) | `Structure::entities` | partout (É-1) |
| `palette` + `blocks` (47 564 857 cellules) | `Structure::blocks` | partout (É-3) |
| charge NBT de l'ancre (`hframe`/`vframe`, `blueprintDataProvider`) | `StructureBlock::nbt` | partout (É-3, É-3 bis) |
| `DataVersion` | `Structure::data_version` | partout — le port ne sait pas dire si un fichier est en dialecte ancien |

### É-3 — `survey` ignore les substitutions, qui font 16,8 % du corpus

- **Sévérité : haute.** C'est l'écart le plus large en nombre de cellules.
- **Java.** Quatre blocs de substitution, traités par quatre handlers
  (`PlacementHandlers.java:57-62`) :

  | Marqueur | Handler | Ce que Java fait | Cellules mesurées |
  | --- | --- | --- | --- |
  | `structurize:blocksubstitution` | `:1236-1285` | `PASS` : **ne touche à rien** ; et `doesWorldStateMatchBlueprintState` répond `fancyPlacement()` (`:1284`), or `BuildingStructureHandler.fancyPlacement()` rend **toujours `true`** (`:345-348`, et `:221` le commente), donc l'itérateur saute la cellule *avant* tout handler (`AbstractBlueprintIterator.java:109`) | **4 355 826** |
  | `structurize:blocksolidsubstitution` | `:1179-1204` | écrit un sol **du monde** (`getSolidBlockForPos`, `IStructureHandler.java:211-221`) | **3 485 035** |
  | `structurize:blockfluidsubstitution` | `:199-246` | jamais vidée : `skipClearing` sort `true` (`:638-641`) et `CLEAR_WATER` la saute (`StructurePlacer.java:517`) | **132 421** |
  | `structurize:blocktagsubstitution` | — | remplacée par un bloc du tag | 264 |

- **Port.** `terrain::survey_within` (`terrain.rs:121-211`) traite la boîte comme homogène :
  tout `Block::Solid` de la boîte devient `blocked`, et la rangée `low.y − 1` est lue colonne
  par colonne. Il ne peut pas distinguer une cellule où Java **ne fait rien**
  (`blocksubstitution`) d'une cellule qu'il **remplit** (`blocksolidsubstitution`).
  Conséquence chiffrée : sur 47,56 M cellules, **4,49 M (9,4 %) sont comptées `blocked` alors
  que Java n'y touche pas** (4,36 M `blocksubstitution` + 132 k `fluidSubstitution`), et
  aucune des 3,49 M cellules « sol pris au monde » n'est reconnue.
- **Correction.** La règle est par cellule, elle exige donc la palette — que
  `crate::blueprint::Structure` a déjà. `survey` prend un `&Structure` (ou le
  `&Blueprint` + `Conversion`), et la catégorie d'une cellule se lit dans sa `BlockState` :

  ```rust
  /// Ce que Java fait d'une cellule au vidage, avant tout handler
  /// (`PlacementHandlers.java:1236-1285`, `AbstractEntityAIStructure.java:636-648`).
  enum Clearing {
      /// `structurize:blocksubstitution` : rien, la cellule reste telle quelle.
      KeepAsIs,
      /// `structurize:blockfluidsubstitution` : `skipClearing` sort `true` (`:638-641`).
      NeverCleared,
      /// Le reste : vidé si le monde porte quelque chose de non-aérien/non-fluide.
      Cleared,
  }
  ```

  Tant que la signature ne change pas, la moindre des corrections est de **dire** dans la doc
  de `terrain` et dans `MANQUANT.md` §2 que le verdict est faux sur ces 4,49 M cellules —
  aujourd'hui la doc affirme l'inverse (voir É-14a).
- **Test qui tombe.** Aucun aujourd'hui. Test à écrire, avec le corps de `Structure` minimal :

  ```rust
  #[test]
  fn a_substitution_cell_is_not_blocked_work() {
      // structurize:blocksubstitution : l'itérateur saute la cellule
      // (PlacementHandlers.java:1284 + AbstractBlueprintIterator.java:109).
      let report = survey(&facts_stone_everywhere, &structure_with_blocksubstitution);
      assert_eq!(report.blocked, 0);
      assert_eq!(report.verdict, Verdict::Ready);
  }
  ```

### É-3 bis — `hframe`/`vframe` : l'ordre de la première étape est hors d'atteinte

- **Java.** `BUILD_FRAME` n'existe que si le **bloc d'ancre** porte, dans sa charge NBT, une
  carte de tags (`blueprintDataProvider`) contenant `hframe`/`vframe`
  (`AbstractEntityAIStructure.java:542-568`, `BlueprintTagUtils.java:32-43`,
  `SchematicTagConstants.java:19-20`) ; `BlueprintFrameIterator:29-75` en tire la liste
  ordonnée (montants verticaux d'abord, puis les lignes horizontales, triées par `y`).
  Si `hframe` < 2 et aucun `vframe`, l'étape est vide (`:563-566`).
- **Port.** `Entry` ne porte ni l'ancre ni la charge de l'ancre ; `Placing::anchor` est un fait
  de l'appelant. Donc `src/structures` ne peut pas répondre « y a-t-il un échafaudage, et dans
  quel ordre ».
- **Mesure.** 81 fichiers sur 9 515 portent **à la fois** `hframe` et `vframe`, 102 portent
  `vframe` ; 8 296 portent un `blueprintDataProvider`. Donc 99,1 % des constructions sautent
  `BUILD_FRAME` — c'est une petite perte, mais c'est le seul endroit où l'ordre de pose n'est
  pas le parcours générique.
- **Correction.** La donnée est dans `StructureBlock::nbt` de la cellule d'ancre (déjà
  parsée) ; il faut que `Entry` la garde, ou que l'appelant passe la liste des positions de
  cadre. À écrire dans `MANQUANT.md` tant que ce n'est pas fait.

### É-8 — la clé `folder/base` est reconstruite à la main

- **Sévérité : basse, latent** (0 fichier à la racine d'un style dans le corpus, mesuré).
- `Entry::key()` (`index.rs:142-148`) traite `folder == ""` en ne gardant que `base`. Mais
  `anywhere` (`:395`), `levels` (`:352`) et `level_range` (`:418`) écrivent
  `format!("{folder}/{base}")` : pour un fichier à la racine, ils cherchent `"/builder"` et ne
  trouvent jamais `Entry` qui, lui, est rangé sous `"builder"`.
- **Correction.** Une seule fonction, utilisée aux quatre endroits :

  ```rust
  fn key(folder: &str, base: &str) -> String {
      if folder.is_empty() { base.to_owned() } else { format!("{folder}/{base}") }
  }
  ```
- **Test qui tombe.** `Entry::parse("original", "builder1", …)` puis
  `index.resolve(&original, Kind::Builder, 1)` devrait rendre `builder1`. Aujourd'hui :
  `Refusal::UnknownStructure` — `exact` cherche `fundamentals/builder` (le dossier que la
  table de Java donne à `builder`) et rate, puis `anywhere` cherche `"/builder"` et rate
  aussi. Le fichier est dans l'index et reste introuvable.

### É-13 (NBT) — `Entry::size` n'est pas validée

`Entry::parse(style, file, size)` accepte `[0, 0, 0]` : `Footprint::at_size` le transforme en
une case (`size[axis].max(1)`, `requirements.rs:69-74`) et `Orientation::offsets` en une boîte
d'un bloc. Un `size` faux traverse donc tout le module sans un mot. Correction : une neuvième
variante (`Refusal::EmptyTemplate`, avec son bras dans `Refusal::name` — le `match` est
exhaustif par choix) refusée dès `Entry::parse`, puisqu'aucun des 9 515 fichiers n'a de
dimension nulle (mesuré).

---

## 4. Les refus

Les huit variantes de `Refusal` (`mod.rs:52-104`) ont chacune une règle et un nom ; toutes sont
atteignables sauf preuve du contraire, et `every_refusal_has_its_own_name` tient l'invariant.
Ce qui ne tient pas :

### É-6 — `TooBigForSite` compare des tailles, et cite la mauvaise règle Java

- **Sévérité : moyenne.** Le refus existe, il ne peut pas se déclencher sur le cas qui compte.
- **Java cité** : `AbstractSchematicProvider.java:505-521`. Ces lignes sont **`isInBuilding`**,
  un test « cette position est-elle dans la boîte, ±1 » :

  ```java
  return positionVec.getX() >= cornerA.getX() - 1 && positionVec.getX() <= cornerB.getX() + 1 …
  ```

  Ce n'est pas un test de taille, et Java n'a **aucun** refus « le site est trop petit » dans
  cette classe. La même règle est déjà portée, correctement et sous son vrai nom, dans
  `src/building/requirements.rs:91-98` (`Footprint::contains`, « one block of slack »). Deux
  modules citent donc les mêmes lignes : celui qui les nomme correctement, et `place.rs:310-315`
  qui en tire une règle de taille qu'elles ne contiennent pas.
- **Port.** `Placing::site` (`place.rs:316-325`) fait `site.covers(needs)`, et `covers`
  (`requirements.rs:103-106`) compare `size[axis] >= needs[axis]` : **la position est ignorée**.
  Une boîte 15×13 posée à 200 blocs du coin d'un site 15×13 passe.
- **Correction.**

  ```rust
  pub fn site(&self, size: [u32; 3], site: &Footprint) -> Result<Footprint, Refusal> {
      let boxed = self.boxed(size);
      if !site.contains_box(&boxed) {
          return Err(Refusal::TooBigForSite { needs: boxed.size(), site: site.size() });
      }
      Ok(boxed)
  }
  ```

  avec `Footprint::contains_box` (low et high strictement dedans, sans le ±1 de
  `isInBuilding`) dans `src/building/requirements.rs` — module d'un autre agent, donc à
  demander, ou à écrire localement en attendant.
- **Test qui tombe.** `a_terrain_too_small_for_the_blueprint_is_refused_naming_both_sizes`
  passe aujourd'hui parce que le site 3×3 est *petit* ; le test qui manque est celui du
  **débordement** : site 15×13 à `[0,64,0]`, pose à `[1,64,0]` → doit refuser, et aujourd'hui
  répond `Ok`.

### É-10 — `Ambiguous` nomme deux dossiers sur trois

- **Mesure.** `cavern` porte `tavern1..3` dans **trois** dossiers :
  `fundamentals/alternative`, `fundamentals/default`, `fundamentals/megahall`. `archery1`
  dans deux (`military/default`, `military/megahall`).
- **Port.** `Refusal::Ambiguous { first, second }` (`mod.rs:75-82`) et `anywhere`
  (`index.rs:384-391`) ne peut en citer que deux. Le message d'un appelant qui suit le refus
  laisse donc `alternative` de côté, alors que c'est précisément le dossier que le joueur
  pourrait vouloir.
- **Correction.** `folders: Vec<String>` (ou `BTreeSet<String>` sérialisé), ou à défaut
  documenter « les deux premiers, dans l'ordre trié » et ajouter un test sur `cavern`+tavern.
- **Test qui tombe.** `two_folders_of_one_style_are_refused_rather_than_guessed`
  (`index.rs:595-609`) utilise `archery`, qui en a exactement deux : le jour où on l'écrit sur
  `tavern`, la variante à deux champs ne peut pas représenter la réponse.

### É-7 — `candidates` ne replie pas sur le chemin nu après un override

- **Java.** Deux des sept entrées explicites nomment `farmeralt` (`:118`, `:120`), qui
  **n'existe dans aucun style** (mesuré : 0 fichier `farmeralt*.nbt` sur 9 515).
  `getPathMapping` rend la chaîne `agriculture/horticulture/farmeralt`, donc Java demande un
  fichier absent et obtient un blueprint `null` : pour `caledoniaalternative` et
  `junglealternative`, **le farmer ne se construit pas**, même si `farmer1..5` existent
  (mesuré : `caledonia/agriculture/horticulture/farmer1..5.nbt`).
- **Port.** `candidates` sort **un seul** candidat dès qu'un override correspond
  (`naming.rs:321-323`) : `Index::resolve(caledoniaalternative, Farmer, 3)` rend
  `Refusal::UnknownStructure`. C'est le refus honnête — mais `naming.rs:158-159` affirme
  « *the fallback to the plain base is what saves them* », et **ce repli n'existe pas dans le
  code**. La doc décrit une protection qui n'est pas là.
- **Correction.** Trancher explicitement, et l'écrire : soit on garde le refus (fidèle : Java
  échoue aussi) et on corrige le commentaire ; soit on ajoute le chemin nu en dernier et on
  note que le port fait mieux que Java. Je recommande le refus + commentaire corrigé, pour ne
  pas coller un bâtiment que le mod d'origine refuse.
- **Test qui tombe.** `javas_explicit_entries_win_over_the_generated_variant` vérifie que
  l'override gagne, pas ce qui se passe quand le fichier manque. Test à ajouter :
  `caledoniaalternative`+farmer → `Err(UnknownStructure { name: "farmer", .. })`, avec la ligne
  de `:118` en commentaire.

### É-11 — l'eau donne `Ready`, donc `needs_work()` ment

- **Java.** `CLEAR_WATER` est dans **les deux** listes de construction (`:784`, `:777`) et
  pompe tout fluide de la boîte (`StructurePlacer.java:507-547`).
- **Port.** `terrain.rs:161` ignore `Water | Fluid` et le test
  `water_in_the_volume_is_pumped_not_refused` affirme `Verdict::Ready`.
- **Ce n'est pas faux** sur la question « le terrain autorise-t-il la pose » (un étang ne
  bloque rien), mais `needs_work()` (`terrain.rs:85-88`) répond alors `false` sur un site que
  le constructeur devra pomper. Correction : soit un champ `water: usize` et un
  `Verdict::NeedsPreparation` quand il est non nul, soit renommer `needs_work` en
  `needs_clearing` et documenter que l'eau n'en est pas.
- **Test qui tombe.** Celui qui existe est celui à changer
  (`water_in_the_volume_is_pumped_not_refused`) : c'est le seul cas où le port contredit un
  stage de Java sur le verdict.

### É-4 — la fondation « sous chaque colonne » est une invention

- **Sévérité : haute**, parce que c'est la règle qui produit le plus de `NeedsPreparation`
  faux (et elle n'apparaît pas dans `MANQUANT.md`, qui laisse croire l'inverse — É-14a).
- **Java.** Il n'existe **aucune** règle « chaque colonne de la boîte doit porter ». Le sol
  vient du blueprint lui-même ; là où le blueprint dit `blocksolidsubstitution`, le bloc est
  choisi dans le monde (`getSolidBlockForPos`, « classically biome dependent »,
  `IStructureHandler.java:211-221`), et `WEAK_SOLID` ne remplace que les cellules dont **le
  blueprint** est un sol faible (`AbstractEntityAIStructure.java:403-413`).
- **Port.** `terrain.rs:181-201` lit `low.y − 1` sous **chaque** colonne et compte
  `foundation` dès que c'est de l'air ou un fluide. Une hutte sur pilotis (fond de blueprint en
  air), un débouché de grotte sous l'empreinte, ou un bâtiment au-dessus d'un lac sortent
  `NeedsPreparation` sans que Java ait rien à faire.
- **Correction.** La rangée `low.y − 1` n'a de sens que pour les cellules
  `blocksolidsubstitution`. Deux options :
  1. supprimer la boucle et le champ `foundation`, et laisser `crate::placement` décider
     cellule par cellule (il a déjà `getSolidBlockForPos` en `Delegated`,
     `src/placement/MANQUANT.md` §3) ;
  2. garder le compteur mais le documenter comme **un avis du port, pas une règle de Java**,
     et le rendre `false` quand la couche basse du blueprint est en air.
- **Test qui tombe.** `nothing_under_the_box_means_a_foundation_for_every_column`
  (`terrain.rs:334-348`) est précisément le test qui **enregistre l'invention** : il affirme
  `foundation == 4 * 3` sur un `WorldFacts::new()` (tout en air) sans jamais regarder le
  blueprint. À réécrire quand la signature prendra le `Structure`.

---

## 5. Ce que le module refuse de faire, et qui est légitime

Trois « manques » de `MANQUANT.md` sont en fait **corrects**, et il faut le dire pour qu'on ne
les « corrige » pas :

- **`postbox` et `stash` n'ont pas de blueprint** (mesuré : 0 fichier) et Java leur force un
  niveau 1 / 0 (`PostBox.java:63-67`, `Stash.java:54-57`). `UnknownStructure` est la bonne
  réponse.
- **Les carrières n'ont qu'un niveau** (mesuré : `simplequarry1`/`mediumquarry1` dans 10
  styles, plus les puits `*shaft1` dans 10/10/21). Le puits n'est pas nommé par
  `<bâtiment><niveau>`, donc il est hors sujet ici : correct.
- **Quatre styles du corpus ne sont pas dans `styleMapping`** (`ancientathens`, `cavern`,
  `colonial`, `shire`) et 19 y sont : vérifié, 20 clés « nues » dont 17 sont des dossiers et 3
  des alias (`stone`, `wooden`, `asian`) → 17 + 2 dossiers atteints par alias = 19. Le compte
  du module est juste.

---

## 6. Prémisses fausses

### 6.0 Le brief

> Java de référence dans `…/core/structures/` et `…/api/structures/`

Faux. `core/structures/` ne contient que **deux** fichiers (`EmptyColonyStructure.java`,
`MineColoniesStructures.java`) et `api/structures/` **n'existe pas**. Le Java des structures
est ailleurs, et le module le sait déjà (`mod.rs:1-10`) :

| Sujet | Fichier réel |
| --- | --- |
| nommage (styles, dossiers, variantes) | `api/compatibility/newstruct/BlueprintMapping.java` |
| chemin d'un bâtiment | `core/colony/buildings/AbstractSchematicProvider.java` |
| pose par le build tool | `core/placementhandlers/main/SurvivalHandler.java` |
| étapes du constructeur | `core/entity/ai/workers/AbstractEntityAIStructure.java` |
| ordre dans une étape | `strukturize/placement/BlueprintIterator{Default,Hilbert,…}.java` |
| substitution / handlers | `strukturize/placement/handlers/placement/PlacementHandlers.java` |
| ancre et rotation | `strukturize/blueprints/v1/Blueprint.java` |

La leçon n'est pas cosmétique : chercher `getSchematicName` ou `skipClearing` dans
`core/structures/` ne rend rien, ce qui a probablement arrêté l'audit précédent.

### É-14a — `MANQUANT.md` §2 : cinq valeurs, et « jamais plus strict »

- « `Block` … cinq valeurs — `Air`, `Fluid`, `Solid`, `Barrel`, `Undestroyable`
  (`src/ai/facts.rs:89-102`) » : il y en a **six** (`Water` est oubliée), aux lignes **95-112**.
- « Le port est **plus permissif** que Java, jamais plus strict » : **faux dans deux
  directions**. Plus strict sur la fondation (É-4) et sur les substitutions (É-3) ; plus
  permissif sur le sol faible, ce qui est vrai. La phrase doit être remplacée par les deux
  cas.

### É-14b — `MANQUANT.md` §1 : l'ancre coûte un champ, pas une réécriture

> Réécrire les 9 515 fichiers avec un tag d'ancre … ou la relire depuis les `.blueprint`
> d'origine. Les deux sont hors de `src/structures`.

Le second cas est **déjà fait**, deux modules plus loin : `crate::blueprint` lit
`optional_data.structurize.primary_offset` et le rend dans `Conversion::anchor`
(`structure_nbt.rs:196-199`, `:241-246`), avec `AnchorSource::Declared` pour **les 9 515**
fichiers. Donc le coût réel de `Placing::anchor` est un champ à remplir depuis
`Conversion::anchor.pos`, pas 9 515 fichiers à réécrire. `MANQUANT` §1 doit être réécrit : ce
qui manque n'est pas la donnée, c'est la couture (`Index::from_files` ne prend pas de
`Conversion`).

### É-14c — `src/ai/facts.rs:510` : `WEAK_SOLID` décrit à l'envers

> `/// WEAK_SOLID — panes, fences, things that are not fully solid.`

C'est l'inverse de la règle : `BlockUtils.isWeakSolidBlock`
(`BlockUtils.java:808-822`) rend `false` sur tout bloc remplaçable ou sans collision (donc
vitres et barrières), et `true` sur le tag `WEAK_SOLID_BLOCKS` **qui peut survivre sans
support** — terre, sable, gravier, feuilles. `structures/MANQUANT.md` §2 le décrit
correctement ; c'est `src/ai` qui se trompe (hors de mon périmètre d'écriture — signalé).

### É-14d — `naming.rs:158-159` : le repli annoncé n'existe pas

Voir É-7.

---

## 7. Annexe — mesures, et comment les refaire

Toutes faites le 23/11/2026 sur
`/home/zaccou/minecolonies-horizon/data/minecolonies/structure/minecolonies`
(lecture seule, un décodeur NBT en Python jetable dans `/tmp`, aucun binaire du dépôt lancé).

| Mesure | Valeur |
| --- | --- |
| fichiers / styles / cellules | 9 515 / 23 / 47 564 857 |
| fichiers sans niveau final (`getBlueprintLevel == -1`) | 1 691 |
| `Kind::ALL` | 54 (55 constantes, `largeQuarry` commentée) |
| `structure_void` | 0 fichier, 0 cellule |
| fichiers à la racine d'un style | 0 |
| cellules de substitution | 7 973 546 = `blocksubstitution` 4 355 826, `blocksolidsubstitution` 3 485 035, `blockfluidsubstitution` 132 421, `blocktagsubstitution` 264 |
| fichier le plus chargé en substitutions | `colonial/infrastructure/mineshafts/mediumquarryshaft1.nbt`, 51 674 |
| fichiers à entités | 1 248 (dont **1 170 de bâtiments à niveau**, 78 décorations), 7 023 instances, **0 monstre** |
| types d'entités | item_frame 5 908, armor_stand 679, painting 309, item 55, hopper_minecart 18, chest_minecart 16, minecart 14, glow_item_frame 11, furnace_minecart 9, text_display 2, boat 2 |
| fichiers avec (`hframe`+`vframe`) / `vframe` / `blueprintDataProvider` | 81 / 102 / 8 296 |
| `tavern*` | 23 styles, niveaux 1-3 (25 fichiers par niveau : `cavern` en a 3) |
| `gatehouse` | 19 styles, 3 niveaux (19 fichiers au niveau 3) |
| `mediumquarry` / `simplequarry` | 10 styles, niveau 1 seul, + `*shaft1` (10/10/21) |
| `stable` / `kitchen` / `postbox` / `stash` | 11 styles / 5 styles / 0 / 0 |
| `residence` | 23 styles × 5 niveaux |
| `alt*` par style | ancientathens 5, caledonia 5, colonial 20, fortress 35, jungle 5, medievalbirch 100, medievaldarkoak 100, medievaloak 110, medievalspruce 105, original 15, pagoda 15 |
| `<name>alt` par style | birch 5, darkoak 5, fortress 18, incan 5, jungle 10, nordic 5, original 15, sandstone 5, shire 38 |
| `_alt` | darkoak 5 (`military/barracks_alt`) |
| `farmeralt` | 0 (les deux overrides de `:118`, `:120` pointent dans le vide) |
| `cavern` tavern / archery | 3 dossiers (`alternative`, `default`, `megahall`) / 2 dossiers |

Test de validation du corpus, sans rien compiler :

```sh
D=~/minecolonies-horizon/data/minecolonies/structure/minecolonies
find $D -name '*.nbt' | wc -l                                   # 9515
find $D -name '*.nbt' | awk -F/ '{n=$NF; sub(/\.nbt$/,"",n); if (n !~ /[0-9]$/) c++} END{print c}'   # 1691
find $D -name 'tavern[0-9].nbt' | sed "s|^$D/||; s|/.*||" | sort -u | wc -l                          # 23
find $D -name 'postbox[1-5].nbt' -o -name 'stash[1-5].nbt' | wc -l                                   # 0
```

---

## 8. Ordre de correction proposé

1. **É-1** (entités) et **É-3** (substitutions) : même cause — `Entry` ne porte que `size`.
   Une seule couture à ouvrir, `Index::from_files`, qui doit prendre ce que
   `crate::blueprint::Structure` a déjà. Faire les deux d'un coup.
2. **É-4** (fondation) : dépend de la même signature ; supprimer la règle inventée ou la
   déclarer comme avis du port.
3. **É-2** (quatre styles) et **É-5** (deux orthographes) : deux petits changements dans
   `naming`, avec les tests ci-dessus. Ce sont les seuls qui collent **le mauvais bâtiment**
   sans rien dire, donc à faire avant toute démo.
4. **É-6**, **É-7**, **É-8**, **É-9**, **É-10** : corrections locales, un test chacune.
5. **É-12**, **É-13**, **É-14** : les 9 citations, les 5 prémisses de doc, et la validation de
   `size`.

Aucune de ces corrections ne sort de `src/structures/`, sauf deux dépendances à demander :
`Footprint::contains_box` (`src/building/requirements.rs`) et le commentaire `WEAK_SOLID`
(`src/ai/facts.rs:510`).
