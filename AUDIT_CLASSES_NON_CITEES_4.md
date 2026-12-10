# Audit — classes Java jamais citées, rangs 86 à 93

**Verdict général : mesuré, pas opiné.** Chaque ligne porte un compteur ou un
`fichier:ligne` vérifiable. Ce document ne porte aucune classe : carte pour les
vagues suivantes. Règle de verdict recopiée de `AUDIT_CLASSES_NON_CITEES.md`
(T-0116), appliquée dans l'ordre : `portee ailleurs` (implémentation Rust citée,
pas un nom en table) > `API manquante` (`MANQUANT.md` nommant le primitif absent)
> `client hors SPEC` (GUI, rendu, particules —
`projects/port-horizon/SPEC.md:28`) > `a porter` (résiduel).

## Mesure

- **SHA mesuré** : `8b6b2155bcb944a67e656f91c7eba40030ac164f`
  (`bureau/integration`, 10/12/2026 15:51 +0100) — recopié du ticket T-0142,
  non remesuré.
- **Résultat** : `1849/2062` classes citées, **213 jamais citées**.
- **Tranche** : rangs **86-93**, soit 8 classes, 438 lignes Java.

## Les 8 classes (rangs 86-93)

| # | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 86 | ChildrenBuildingModule | core/colony/buildings/modules | 58 | a porter | Java `:35` `onColonyTick` auto-embauche l'enfant sans bâtiment (`:42` `isChild()`) puis renvoie le non-enfant (`:51`) ; seule trace Rust : ligne de catalogue `src/building/behaviour/modules.rs:257` (`pupil_work`/`ChildrenBuildingModule`/`worker(Job::Pupil)`) — insuffisante au sens de la règle 1 ; la chaîne embauche/renvoi générique est dite incomplète `src/building/behaviour/MANQUANT.md:90` (§11, `:94`/`:97`) |
| 87 | Tuple | api/util | 58 | a porter | Java `:13` `Tuple<A,B>`, `:25` `getA`, `:31` `getB`, `:37` `hashCode`, `:43` `equals` ; côté port : « **rien** — `(A, B)` » `src/util_api/RAPPORT.md:44`, aucun `struct Pair` dans `src/` (grep : 0). Les `Tuple` Rust trouvés par `grep` sont des homonymes du SDK (`.horizon/sdk/.../wire/mod.rs`, tests `payload_codec_tests.rs`), hors `src/` du port : pas une preuve |
| 88 | CompactColonyReference | api/colony | 55 | a porter | Java champs `:15` `name`, `:20` `center`, `:25` `id`, `:30` `hasTownHall`, `:35` `dimension`, constructeur `:46` ; aucun type Rust à ces cinq champs (`CompactColonyReference` : 0 occurrence dans `src/`) ; le record complet `Colony` (`src/colony/colonie.rs:238`, sans `has_town_hall`) et `Link` (`src/manager_04/connections.rs:223` : `id/name/gate/status`) ne sont pas ce référentiel compact |
| 89 | IEntityListModuleView | api/colony/buildings/modules | 55 | portee ailleurs | `FilterList` `src/moduleviews/lists.rs:68` (`id` `:73`, `inverted` `:75`) : `allowed` `:90` (= `isAllowedEntity`, Java `:23`), `add` `:96` (= `addEntity`, Java `:15`), `remove` `:102`, `size` `:113`, `clear` `:119` ; la doc du module rattache ces opérations à `EntityListModuleView.java:60-99` (`lists.rs:3`, `:24`) |
| 90 | ModParticleTypesInitializer | apiimp/initializer | 55 | client hors SPEC | Java `:45` `value = Dist.CLIENT`, `:51` `particleEngine.register(SLEEPINGPARTICLE_TYPE, SleepingParticle.Factory)` ; l'homonyme Rust `src/network/particles.rs:204` est le message `SleepingParticleMessage` (doc `:201`), pas l'enregistrement du type ni de sa fabrique (aucun `minecolonies:sleeping` dans `src/` ni `data/`, grep : 0) ; `projects/port-horizon/SPEC.md:28` |
| 91 | SpearItemTileEntityRenderer | core/client/render | 53 | client hors SPEC | Java `:19` `@OnlyIn(Dist.CLIENT)`, `:20` `extends BlockEntityWithoutLevelRenderer`, `:40` `renderByItem` ; la géométrie `SpearModel` est portée (`src/client_models/objects.rs:58`), pas ce renderer : « non porté » `src/render/MANQUANT.md:192` (domaine `register_item_models`/`crate::items`, `:193-194`) ; `projects/port-horizon/SPEC.md:28` |
| 92 | IEntityListModule | api/colony/buildings/modules | 53 | a porter | Java `:17` `addEntity`, `:25` `isEntityInList` ; Rust : ligne de catalogue `src/building/behaviour/modules.rs:168` (`data()`) et nom seul en table `src/colony_modules/container.rs:47` (`EntityList => "IEntityListModule"`) ; l'appartenance arrive en booléen fourni (`src/combat_threat/MANQUANT.md:102`) ; le message `AssignFilterableEntity` (`src/network/buildings.rs:183`) transporte l'affectation, il n'est pas le module |
| 93 | ModBannerPatterns | api/items | 51 | a porter | Java `:14` `DeferredRegister<BannerPattern>`, seize motifs `:33` (`horse`) à `:48` (`anarchy`) ; aucune instance dans le port : « no `data/minecolonies/banner_pattern/` » `src/ui_window_01/banner.rs:32`, « La règle est portée, l'instance manque » `src/ui_window_01/RAPPORT.md:109` ; aucun `MANQUANT.md` ne nomme un primitif d'enregistrement absent pour cette classe (celui de `src/ui_window_01/MANQUANT.md:29` vise la lecture `holders()` de la fenêtre, pas l'enregistrement) |

## Totaux par verdict (rangs 86-93)

| Verdict | Classes | Lignes Java | Détail |
|---|---|---|---|
| portee ailleurs | 1 | 55 | n° 89 |
| API manquante | 0 | 0 | — |
| client hors SPEC | 2 | 108 | n° 90, 91 |
| a porter | 5 | 275 | n° 86, 87, 88, 92, 93 |

- **Total `a porter` de la tranche : 275 lignes** (5 classes ;
  somme vérifiée : 58+58+55+53+51).
  Contrôle : 55+0+108+275 = **438**, les 8 classes du ticket.
- Rappel du total général (mesure du ticket, non remesurée) :
  `1849/2062` citées, **213 jamais citées**, 15214 lignes ;
  cette tranche (rangs 86-93) en porte 438.

## Les `a porter` de la tranche, par poids décroissant

Matière du prochain ticket de port, dans l'ordre du tableau ci-dessus.

| Classe | Paquet | Lig. | MANQUANT |
|---|---|---|---|
| ChildrenBuildingModule (n°86) | `core/colony/buildings/modules` | 58 | `src/building/behaviour/MANQUANT.md:90` (§11) |
| Tuple (n°87) | `api/util` | 58 | aucune — « rien » `src/util_api/RAPPORT.md:44` |
| CompactColonyReference (n°88) | `api/colony` | 55 | aucune |
| IEntityListModule (n°92) | `api/colony/buildings/modules` | 53 | `src/combat_threat/MANQUANT.md:102` |
| ModBannerPatterns (n°93) | `api/items` | 51 | aucune pour l'enregistrement (voir preuve n°93) |
