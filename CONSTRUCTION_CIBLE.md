# Construction pour la cible du jeu — mesure T-0202

- SHA mesuré : `fcaea741869d1140cc109d9cd02025034d392fb3` (`git rev-parse HEAD`)
- Date : 2026-12-11
- Chaîne mesurée sur l'hôte (`ssh deb`, dossier `/home/zaccou/opencode-server/workspace/bureau-wt/port-horizon/T-0202`) : `cargo 1.100.0 (3acc79c0c 2026-11-05)`. Journaux complets de la session : `/tmp/t0202-step1-host.log` (331 lignes), `/tmp/t0202-step2-wasm.log` (252 lignes), `/tmp/t0202-step3-paquet.log` (5 lignes avec le code de sortie).

| # | Commande exacte (sous verrou) | Code de sortie |
|---|---|---|
| 1. Hôte | `flock -w 2400 /home/zaccou/.port-build.lock cargo check -p ported-minecolonies` | 0 |
| 2. Cible du jeu | `flock -w 2400 /home/zaccou/.port-build.lock cargo check --target wasm32-unknown-unknown -p ported-minecolonies` | 101 |
| 3. Paquet | `flock -w 2400 /home/zaccou/.port-build.lock cargo horizon-mod build` | 0 |

## 1. Hôte — passe

- Code de sortie : **0**.
- Dernières lignes mesurées : `warning: \`ported-minecolonies\` (lib) generated 44 warnings` puis `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 41.02s`.
- Aucune ligne `error` dans le journal (0 occurrence de `^error`).

## 2. Cible du jeu (wasm32-unknown-unknown) — échoue

- Préalable mesuré : `rustup target list --installed` rend `wasm32-unknown-unknown` et `x86_64-unknown-linux-gnu` ; la cible était déjà installée, aucun `rustup target add` n'a été nécessaire.
- Code de sortie : **101**.
- Compteurs : 1 erreur (E0599), sortie finale `31 warnings emitted`, aucune autre ligne `^error` que celle ci-dessous et la ligne `could not compile`.

Première — et unique — erreur, recopiée telle quelle :

```text
error[E0599]: no method named `entity_part` found for mutable reference `&mut dyn Registrar` in the current scope
   --> src/lib.rs:402:19
    |
402 |         registrar.entity_part(goal_selector::CITIZEN_ENTITY, goal_selector::CitizenPart);
    |                   ^^^^^^^^^^^
    |
help: there is a method `block_entity_part` with a similar name
    |
402 |         registrar.block_entity_part(goal_selector::CITIZEN_ENTITY, goal_selector::CitizenPart);
    |                   ++++++
```

```text
error: could not compile `ported-minecolonies` (lib) due to 1 previous error; 31 warnings emitted
```

### Le refus nommé (étape 4 du ticket)

- Symbole manquant sur cette cible : **`entity_part`** sur `&mut dyn Registrar`. API nommée : la méthode héritée `entity_part` de `impl dyn Registrar + '_`.
- Appel du port : `src/lib.rs:402` — `registrar.entity_part(goal_selector::CITIZEN_ENTITY, goal_selector::CitizenPart);`
- Définition dans le SDK épinglé : `.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/entities.rs:140` (`pub fn entity_part<P: EntityPart>(&mut self, entity: &str, part: P)`), dans le bloc `impl dyn Registrar + '_` ouvert à `entities.rs:134`.
- Pourquoi elle existe sur l'hôte et pas sur wasm : la définition est gardée par `#[cfg(not(target_arch = "wasm32"))]` à `entities.rs:139` (même garde à `entities.rs:151` pour `entity_part_with_state`, et aux lignes 209 et 218 pour les méthodes du trait `EntitiesRegistrar` `attach_entity_part` et `declare_entity_part_state`). La doc du trait dit, à `entities.rs:205-208` : « Not on wasm: the goal surface a part's `register_goals` hands the game does not cross; entity parts are a native mod's. The gate keeps a wasm mod's call a compile error, not a runtime one ». Ce n'est donc ni un renommage ni une méthode absente du SDK épinglé en général : c'est une méthode **volontairement retirée de la cible wasm32** par le SDK. Si la livraison wasm est requise, c'est une vraie demande d'API (ou un garde `cfg` côté port, à décider dans la vague suivante) — pas un remplacement par `block_entity_part`, que le `help:` du compilateur suggère seulement parce que le nom est proche.
- Méthodes que le SDK offre sur le même type et le même fichier (`grep -n "fn " .horizon/sdk/api/crates/horizon-mod-vocab/src/parts/entities.rs`) :

```text
7:    fn provide(&self, host: &mut dyn ServerHost, entity: EntityRef, context: C) -> Option<Box<T>>;
13:    fn provide(&self, host: &mut dyn ServerHost, entity: EntityRef, context: C) -> Option<Box<T>> {
24:pub fn has_entity_parts() -> bool {
32:pub fn entity_parts() -> PartsRef {
59:    pub fn entity_parts(&self, id: &str) -> &[Attached<dyn EntityPart>] {
65:    pub(crate) fn entity<'k>(
75:pub fn has_entity_providers<T: ?Sized + 'static, C: 'static>(
87:pub fn entity_providers<T: ?Sized + 'static, C: Copy + 'static>(
119:    pub fn ask(self, host: &mut dyn ServerHost, game: bool) -> Option<Capability<T>> {
140:    pub fn entity_part<P: EntityPart>(&mut self, entity: &str, part: P) {
152:    pub fn entity_part_with_state<P: crate::EntityPartState>(
169:    pub fn entity_capability<T: ?Sized + 'static, C: 'static>(
184:    pub fn entity_capability_before_game<T: ?Sized + 'static, C: 'static>(
210:    fn attach_entity_part(&mut self, entity: &str, kind: &'static str, part: Arc<dyn EntityPart>);
219:    fn declare_entity_part_state(
228:    fn provide_entity_capability(
242:    fn entity_provider(
251:    fn entity_provider(
```

Lecture de cette liste pour la cible wasm32 : dans `impl dyn Registrar`, seules `entity_capability` (`entities.rs:169`) et `entity_capability_before_game` (`entities.rs:184`) sont sans garde `cfg(not(target_arch = "wasm32"))` ; `entity_part` (140) et `entity_part_with_state` (152) sont gardées. Même partage dans le trait `EntitiesRegistrar` : `attach_entity_part` (210, garde ligne 209) et `declare_entity_part_state` (219, garde ligne 218) sont gardées, `provide_entity_capability` (228) ne l'est pas.

- Rapport antérieur, marqué comme tel : `PAQUET_HMOD.md` section 2 (29/11/2026, base `8a57d368`, cité par le ticket) rapportait le même `error[E0599]` sur `entity_part`, alors à `src/lib.rs:398`. Rejouée aujourd'hui sur `fcaea741869d`, la même erreur ressort à `src/lib.rs:402` : le verdict du 29/11 se confirme sur ce point, il ne s'agit pas d'une recopie — la ligne a bougé, le symbole et le code d'erreur sont identiques.

## 3. Paquet — passe, artefact écrit

- Préalable mesuré : `command -v cargo-horizon-mod` rend `/home/zaccou/.cargo/bin/cargo-horizon-mod` ; le binaire est présent, rien n'a été fabriqué à la main. Avant le build, aucun `.hmod` n'existait dans l'arbre (recherche `find . -maxdepth 3 -name "*.hmod"` : 0 résultat).
- Code de sortie : **0**.
- Sortie complète mesurée :

```text
SDK f1bb66f (build f1bb66f353cf67f2aa4665293fc75c8d91186fc7) in ./.horizon/sdk
note: no uses table packed (./.horizon is a symbolic link; the mod's source cannot be judged); the package counts as made for build f1bb66f only.
Built ./target/horizon-mod/ported_minecolonies.hmod
Nightly compatibility: exact-build-only ([[native.loop]]). Pinned to Nightly build f1bb66f353cf67f2aa4665293fc75c8d91186fc7. Rebuild for each Nightly.
```

- Artefact : `target/horizon-mod/ported_minecolonies.hmod`
- Taille : 42328730 octets (`-rw-rw-r-- 1 zaccou zaccou 42328730 11 déc. 07:53 target/horizon-mod/ported_minecolonies.hmod` ; `stat` : `2026-12-11 07:53:27.255703939 +0100`).
- SHA-256 : `7e5cb514e10bc7b4812efd40e11b039714bdd79479cd792fbb6e90ec99be1331` (`sha256sum target/horizon-mod/ported_minecolonies.hmod`).
- Limite de cette mesure : la sortie de `cargo horizon-mod build` ne nomme pas sa cible interne au-delà de la mention `[[native.loop]]` ci-dessus ; ce build réussi ne prouve donc pas le passage de la cible wasm32 mesurée en étape 2, qui échoue.

## Conclusion

La cible du jeu (wasm32-unknown-unknown) ne passe pas à `fcaea741869d1140cc109d9cd02025034d392fb3` : `cargo check --target wasm32-unknown-unknown` sort en 101 sur une seule erreur.
Le blocage est nommé : `entity_part` à `src/lib.rs:402`, méthode gardée `#[cfg(not(target_arch = "wasm32"))]` dans le SDK à `.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/entities.rs:139-140` — un refus d'API wasm délibéré du SDK, pas un renommage.
L'hôte (0) et le paquet natif `target/horizon-mod/ported_minecolonies.hmod` (0, 42328730 octets, sha256 `7e5cb514…1331`) passent, mais cette réussite de paquet ne lève pas l'échec wasm de l'étape 2.
