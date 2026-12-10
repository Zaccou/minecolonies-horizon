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
| 95 | PacketUtils | api/network | 50 | portee ailleurs | codec porté sous `uuid`/`uuid_of` : table `src/network/common.rs:32`, `uuid` :278, `uuid_of` :427 ; employé au site Java équivalent (`src/network/permissions.rs:229`, commentaire :217 « Java sends `PacketUtils.writeUUID`'s two longs »). Limite : forme texte `String` (`common.rs:42`), pas les deux `long` LSB/MSB d'un `FriendlyByteBuf` — aucun tampon à curseur exposé (`src/api_impl/API_MANQUANT.md:182`, W5) |
| 96 | BasicEvent | api/entity/ai/statemachine/basestatemachine | 47 | portee ailleurs | même objet sous le nom du port : `Transition` (`src/ai/state.rs:340` state, :344 blocking/type, :355 condition, :357 action), construite par `event` :433 / `event_when` :454 ; lecteurs `src/colony_modules/transition.rs:69` (`state_of` ; Java `getState` :42 rend `null`) et :74 (`event_type`), test :213. Java : aucun appelant direct de `BasicEvent` (grep : définition seule) — la forme utilisée, tickée, est `AIEventTarget`, celle des constructeurs ci-dessus |
