# Audit — classes Java jamais citées, rangs 94 à 100 (fin du top 100)

**Verdict général : mesuré, pas opiné.** Chaque ligne porte un compteur ou un
`fichier:ligne` vérifiable. Ce document ne porte aucune classe : carte pour les
vagues suivantes. Méthode recopiée de `AUDIT_CLASSES_NON_CITEES.md` (T-0116) :
règle de verdict dans l'ordre `portee ailleurs` (implémentation Rust citée,
pas un nom en table) > `API manquante` (`MANQUANT.md` nommant le primitif) >
`client hors SPEC` (`projects/port-horizon/SPEC.md:28`) > `a porter`.

## Mesure

- **SHA mesuré** : `8b6b2155bcb944a67e656f91c7eba40030ac164f`
  (`bureau/integration`, 10/12/2026 15:51 +0100) — recopié du ticket T-0143,
  non remesuré.
- **Résultat** : `1849/2062` classes citées, **213 jamais citées**.
- **Tranche** : rangs **94-100**, soit 7 classes, 329 lignes Java. Avec ce
  ticket, **le top 100 est clos** : il reste **113 classes** jamais citées
  hors de lui (213 − 100).

## Les 7 classes (rangs 94-100)

| # | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 94 | IImmutableItemStorageFactory | api/crafting | 51 | a porter | `ImmutableItemStorage` porté (`src/crafting_api/storage.rs:215`, `new` :227) mais pas la fabrique : énumérée non portée `src/crafting_api/MANQUANT.md:148`, « rien, volontairement » :156, besoin `crate::persistence`/`crate::network` :162 ; nom seul en table `src/rs_factory/init.rs:172` (serial 45). Java :14 (`extends IFactory`), défaut :18 qui valide le contexte puis délègue (:48) |
| 95 | PacketUtils | api/network | 50 | portee ailleurs | codec porté sous `uuid`/`uuid_of` : table `src/network/common.rs:32`, `uuid` :278, `uuid_of` :427 ; employé au site Java équivalent (`src/network/permissions.rs:229`, commentaire :218 « Java sends `PacketUtils.writeUUID`'s two longs »). Limite : forme texte `String` (`common.rs:42`), pas les deux `long` LSB/MSB d'un `FriendlyByteBuf` — aucun tampon à curseur exposé (`src/api_impl/API_MANQUANT.md:182`, W5) |
| 96 | BasicEvent | api/entity/ai/statemachine/basestatemachine | 47 | portee ailleurs | même objet sous le nom du port : `Transition` (`src/ai/state.rs:342` state, :344 blocking/type, :355 condition, :357 action), construite par `event` :433 / `event_when` :454 ; lecteurs `src/colony_modules/transition.rs:69` (`state_of` ; Java `getState` :42 rend `null`) et :74 (`event_type`), test :213. Java : aucun appelant direct de `BasicEvent` (grep : définition seule) — la forme utilisée, tickée, est `AIEventTarget`, celle des constructeurs ci-dessus |
| 97 | ITokenFactory | api/colony/requestsystem/token | 46 | a porter | le jeton est porté, pas la fabrique : `Token` `src/colony_requests/token.rs:33`, `Token::new` :37, source fraîche `Tokens::take` :113 (le `TokenHandler`, pas une fabrique) ; fabriques de jetons absentes du registre (`src/rs_factory/init.rs:524` `absent[0]`, :508 deux seuls enregistrés) ; « jetons… Ce n'est pas une API manquante, c'est du travail qui n'est pas fait » `src/rs_factory/MANQUANT.md:72-77`. Java :13 marqueur `IFactory` restreint aux jetons, seul implémenteur `AbstractTokenFactory.java:15` |
| 98 | ItemGate | core/items | 45 | client hors SPEC | seul comportement propre : le tooltip, Java `appendHoverText` :33, clé `GATE_PLACEMENT_TOOLTIP` avec `maxWidth`/`maxHeight`/produit :38 ; l'item en catalogue est porté (`src/items/mod.rs:518` `gate_iron`, :519 `gate_wood`) et les dimensions `gate_size` `src/blocks/decoration.rs:323`, mais aucun `appendHoverText` dans `src/` (grep : 0) — ligne d'écran d'inventaire, `projects/port-horizon/SPEC.md:28` |
| 99 | ClickEventWithExecutable | core/commands | 45 | client hors SPEC | Java `getAction()` :32 exécute les `Runnable[]` une fois (:36-40) ; seul import Java : `ConnectionModuleWindow.java:19` (paquet `core/client/gui`), aucune instanciation dans l'arbre (grep : définition + import seuls) ; le pendant SDK est une donnée `TextClick::RunCommand` (`src/commands/citizen_admin/reply.rs:342`), sans rappel exécutable — interaction cliente, `projects/port-horizon/SPEC.md:28` |
| 100 | ITickRateStateMachine | api/entity/ai/statemachine/tickratestatemachine | 45 | portee ailleurs | `Machine` `src/ai/state.rs:527`, doc :521 (« `BasicStateMachine` plus the tick-rate… of `TickRateStateMachine` ») ; `tick` :712, `tick_rate()` :653 (Java `getTickRate`), `set_tick_rate` :664, `set_current_delay` :686 (Java cité :681) ; le `checkTransition` Java est le `step` privé :738 |

## Totaux par verdict (rangs 94-100)

| Verdict | Classes | Lignes Java | Détail |
|---|---|---|---|
| portee ailleurs | 3 | 142 | n° 95, 96, 100 |
| API manquante | 0 | 0 | — |
| client hors SPEC | 2 | 90 | n° 98, 99 |
| a porter | 2 | 97 | n° 94, 97 |

- **Total `a porter` de la tranche : 97 lignes** (2 classes ;
  somme vérifiée : 51+46).
  Contrôle : 142+0+90+97 = **329**, les 7 classes du ticket.
- Rappel du total général (mesure du ticket, non remesurée) :
  `1849/2062` citées, **213 jamais citées**, 15214 lignes ;
  cette tranche (rangs 94-100) en porte 329. Le top 100 est clos ;
  il reste **113 classes** jamais citées hors de lui.

## Les classes `a porter` de la tranche (poids décroissant)

| Classe | Paquet | Lig. | MANQUANT |
|---|---|---|---|
| IImmutableItemStorageFactory (n° 94) | `api/crafting` | 51 | `src/crafting_api/MANQUANT.md:148` |
| ITokenFactory (n° 97) | `api/colony/requestsystem/token` | 46 | `src/rs_factory/MANQUANT.md:72-77` (« pas une API manquante, c'est du travail qui n'est pas fait » — jetons) |
