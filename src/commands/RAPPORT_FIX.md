# RAPPORT_FIX — deux tests rouges, tranchés contre le Java

18/11/2026. **Aucune compilation lancée** (deux builds simultanés ont gelé l'hôte le 13/11),
**aucune commande git**. Écriture limitée à `src/commands/`.

Les deux tests tombent sur les corrections de l'audit de ce module (D1 et D6 de
`RAPPORT_AUDIT.md`). Dans les deux cas, **c'est le code du port qui a raison et l'attente du test
qui est périmée** : les deux corrections sont dans des fichiers que je n'ai pas le droit
d'écrire, donc elles sont données ici en patch exact.

---

## 1. `wire_commands::tests::a_command_where_no_colony_stands_…` — `src/wire_commands/mod.rs:180`

```
left:  ["There is no colony here"]      ← le port
right: ["There is no colony @here"]     ← le test
```

**Verdict : Java ne nomme PAS l'accès dans le message ; l'attente du test est fausse.**

La ligne qui tranche, `core/commands/arguments/ColonyIdArgument.java:32-33` :

```java
private static final SimpleCommandExceptionType ERROR_UNKNOWN_COLONY =
    new SimpleCommandExceptionType(Component.translatable("com.minecolonies.command.argument.colony.unknown"));
```

Le composant est construit **sans argument** (pas de `%s`), et `HereOption.resolveValue` le lève
tel quel (`:142` : `throw ERROR_UNKNOWN_COLONY.create();`). `getColonyId` (`:80-91`) envoie le
message du composant **verbatim** (`:88-89`) ; `manual_en_us.json:393` dit :

```json
"com.minecolonies.command.argument.colony.unknown": "There is no colony here",
```

Le mot `@here` n'entre donc dans aucune phrase de Java. L'information « quel accès a échoué » vit
dans le refus typé (`Refusal::UnknownColony { reference: "@here" }`, que `commands/reply.rs:502-507`
n'imprime pas pour `@here`) : c'est exactement ce que dit déjà la seconde assertion du test
(« the access says the rule; `commands` says the sentence »). Deux voisins confirment la phrase :
`src/commands/reply.rs:130-133` (la clé) et `src/commands/citizen_admin/reply.rs:1053-1058` (le même
test pour la même clé) — sans ce correctif, les deux arbres du crate imprimeraient deux textes
différents pour une seule clé.

### Patch à appliquer (hors de ma zone, non appliqué)

`src/wire_commands/mod.rs:180` — remplacer :

```rust
        assert_eq!(text(&answer.lines), ["There is no colony @here"]);
```

par :

```rust
        // Java builds the failure with no argument at all
        // (`ColonyIdArgument.java:32-33`, thrown at `:142`) and
        // `manual_en_us.json:393` is "There is no colony here": the access is
        // carried by the typed refusal below, never by the sentence.
        assert_eq!(text(&answer.lines), ["There is no colony here"]);
```

Et, pour que le fichier ne se contredise pas, `src/wire_commands/mod.rs:6-7` :

```rust
//! when the world names none it answers an **empty fleet**, and the command then
//! says "there is no colony @here" — which is correct, and indistinguishable
```

devient :

```rust
//! when the world names none it answers an **empty fleet**, and the command then
//! says "There is no colony here" — which is correct, and indistinguishable
```

(Le même `@here` est utilisé comme *nom d'accès* plus loin dans l'en-tête, à propos de ce que la
flotte résout : là il est juste, c'est le mot tapé, pas la phrase.)

Détail de citation, `:165-166` : `ColonyIdArgument.java:139-142` est presque bon ; les deux lignes
qui décident du **texte** sont `:32-33` (le composant sans argument) et `:142` (le `throw`).

---

## 2. `wiring::tests::a_colony_command_answers_from_the_record_under_the_source` — `src/wiring.rs:708`

```
left:  ["Only a player can run this command"]   ← le port
right: ["Teleported to Bridgewater"]            ← le test
```

**Verdict : la source de la fixture (la console) ne peut pas être celle d'une téléportation, ni
en Java ni dans le port ; et la phrase attendue était une paraphrase.**

### Où la résolution de l'acteur a changé

- `src/wiring.rs::actor` (`:204-222`) **n'a pas changé** : `CommandSource::Console {
  permission: Owners }` y devient `Actor::console()`, c'est-à-dire `player: None, op: true` — ce
  que Java répond pour `hasPermission(4)` et que le test voisin
  `the_actor_is_the_two_facts_java_reads` (`:560`) épingle déjà.
- Ce qui a changé est dans **mon** dossier : `src/commands/mod.rs:508-522`, la garde D6. Elle
  refuse `tp` et `here` quand `actor.player.is_none()`, avec `Refusal::NotAPlayer` →
  `"Only a player can run this command"` (`src/commands/reply.rs:190`). C'est donc **le port qui a
  ajouté un refus**, et c'est lui qui a raison :

`core/commands/colonycommands/CommandTeleport.java:29` et `:43` :

```java
final Entity sender = context.getSource().getEntity();
...
final ServerPlayer player = (ServerPlayer) sender;
TeleportHelper.colonyTeleport(player, colony);
```

`CommandHomeTeleport.java:27-33` fait de même pour `home`. Depuis la console, `getEntity()` vaut
`null` : pour `tp`, `IMCCommand.isPlayerOped` déréférence ce joueur (`:110-112`
`player.getServer()`), et pour `home` c'est `TeleportHelper.java:72` ; dans les deux cas une
exception, avalée par `IMCCommand.checkPreConditionAndExecute` (`:73-78`), qui **journalise et rend
`0` sans rien envoyer**. Java ne téléporte jamais un non-joueur : il échoue en silence. Le port
nomme la règle (divergence K1 déjà déclarée), et refuse **avant** de toucher le record.

Second défaut de l'attente : `"Teleported to Bridgewater"` n'est pas une phrase de Java. La ligne
qui tranche, `manual_en_us.json:419` :

```json
"com.minecolonies.command.teleport.success": "Teleporting you to colony %s.",
```

envoyée par `TeleportHelper.java:177` une fois le joueur arrivé. Le port la porte déjà
(`src/commands/reply.rs:68-71`, `TELEPORT_SUCCESS`), et `src/commands/mod.rs` l'épingle désormais.

Conclusion : la fixture envoie `here` depuis la console, ce que Java refuse ; il faut lui donner le
joueur que la commande attend, et l'attente devient la phrase de Java. C'est la forme (b) du §4.1
de `RAPPORT_AUDIT.md` — le test garde alors son sujet (une commande de colonie répond depuis le
record sous la source), alors que la forme (a) (garder la console et attendre le refus) le vide de
son sens.

### Patch à appliquer (hors de ma zone, non appliqué)

`src/wiring.rs:676-678` — le commentaire est faux (la console n'est pas une source valable pour
`here`) :

```rust
        // The source stands in the main building's block. The console runs at
        // level 4, which is what a stock server gives `here`: its switch
        // (`canPlayerUseHomeTPCommand`) is off by default (`Config::default`).
```

devient :

```rust
        // The source stands in the main building's block, and it is a **player**:
        // `here` teleports, and `CommandHomeTeleport.java:33` (as
        // `CommandTeleport.java:43`) casts the source to `ServerPlayer` — a
        // console is not a source Java can move. Level 4 is kept because
        // `IMCColonyOfficerCommand.checkPreCondition:24-27` lets an operator
        // through before it reads any rank, and `rules::gate` does the same, so
        // `Config::default()` (where `canPlayerUseHomeTPCommand` is `false`,
        // `ServerConfiguration.java:154`) still lets him reach the record.
```

`src/wiring.rs:689-691` — remplacer :

```rust
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
```

par (même construction que le test voisin, `:561-575`) :

```rust
        let source = CommandSource::Player {
            player: mod_api::__private::game::player_ref(
                mod_api::EntityRef::new(mod_api::WorldEpoch::new(1), 100),
                OWNER,
            ),
            permission: PermissionLevel::Owners,
        };
```

`src/wiring.rs:697-698` — le commentaire devient :

```rust
        // The fake host answers no landing; the line this test reads is the one
        // `commands::reply` builds, which is all it is about.
```

`src/wiring.rs:708` — remplacer :

```rust
        assert_eq!(told, ["Teleported to Bridgewater"]);
```

par :

```rust
        // `manual_en_us.json:419`, via `TeleportHelper.java:177`.
        assert_eq!(told, ["Teleporting you to colony Bridgewater."]);
```

Vérifié pour ce patch (sans compiler) : `OWNER` vaut `7` dans ce module de tests et la colonie de la
fixture `colony()` est bien `ID = 7` / `"Bridgewater"` avec `OWNER` pour propriétaire, donc la
clause de rang (`Action::TeleportToColony`) passe ; `here` se résout depuis l'ancre
(`World::read` pose `with_here(at, id)` au bloc `MAIN`, qui est la position de l'invocation), et
`Fleet::resolve(ColonyRef::Here)` n'exige aucun joueur (`src/commands/rules.rs:478-490`).

### Hors périmètre, à signaler au propriétaire de `wiring.rs`

`Effect::Teleport` documente (`src/commands/rules.rs:265-277`) que la ligne de succès ne doit
**pas** être envoyée quand aucune aire d'atterrissage n'est trouvée (`TeleportHelper.java:163-166`),
et `teleport_to_level` rend un `bool` que `World::apply` (`src/wiring.rs:407-414`) ignore : l'hôte
peut refuser le déplacement et le joueur lit quand même « Teleporting you to colony X. ». C'est une
divergence de câblage, indépendante de ces deux tests, et je ne peux pas la corriger d'ici.

---

## 3. Ce que j'ai changé dans `src/commands/`

Aucune règle : les deux verdicts disent que le code de ce module est fidèle. Une seule assertion
ajoutée, dans `src/commands/mod.rs`, test `a_friend_may_list_the_colonies_and_teleport_home` :

```rust
        // The sentence is Java's, word for word: `COMMAND_TELEPORT_SUCCESS`
        // (`CommandTranslationConstants.java:69`, sent by
        // `TeleportHelper.java:177`) and `manual_en_us.json:419`
        // "Teleporting you to colony %s." — not the port's old paraphrase
        // "Teleported to X", which `wiring.rs:708` asserted and which this
        // module no longer produces.
        assert_eq!(text(&here), ["Teleporting you to colony Bridgewater."]);
```

Raison : la moitié « phrase » du verdict 2 n'était prouvée nulle part dans ce dossier (le test de
`reply.rs` vérifie la clé seule, celui-ci vérifiait la permission seule). Elle l'est maintenant
depuis l'intérieur, sans dépendre de `wiring.rs`.

Les deux autres faits en jeu sont déjà épinglés ici, je ne les ai pas dupliqués :

| Fait | Test qui le tient |
| --- | --- |
| la phrase de `argument.colony.unknown` ne prend pas l'accès | `reply.rs`, `each_refusal_says_the_rule_that_fired` (`:925-932`) |
| la console ne téléporte pas (`tp` **et** `here`) | `mod.rs`, `the_console_cannot_teleport_because_there_is_nobody_to_move` (`:869`) |
| `here` lit la config avant la colonie | `mod.rs`, `delete_and_here_read_the_config_before_they_look_the_colony_up` (`:888`) |

Les deux tests resteront rouges tant que les patches des §1 et §2 ne sont pas appliqués par
l'orchestrateur : ils vivent hors de ma zone d'écriture.

---

## 4. Ce que ces deux tests ont révélé et que je n'ai pas tranché

Le patch du §2 s'appuie sur une règle du port, pas sur une ligne de Java : `rules::gate` laisse un
opérateur passer devant l'interrupteur (`src/commands/rules.rs:185-196`, citation
`CommandColonyInfo.java:41`), donc un joueur niveau 4 atteint le record même avec
`canPlayerUseHomeTPCommand = false`.

**Ce n'est pas ce que fait la ligne la plus proche de Java**, `CommandHomeTeleport.java:27-31` :

```java
if (!MineColonies.getConfig().getServer().canPlayerUseHomeTPCommand.get())
{
    MessageUtils.format(COMMAND_DISABLED_IN_CONFIG).sendTo((Player) sender);
    return 0;
}
```

Aucune clause d'opérateur : un op avec l'interrupteur coupé lit « This command is disabled in the
config. » et rien ne bouge. `info`, `tp` et `delete` écrivent au contraire
`!hasPermission(OP_PERM_LEVEL) && !config` (`CommandColonyInfo.java:41`,
`CommandTeleport.java:35`, `CommandDeleteColony.java:150`), ce que `gate` reproduit.

`here` n'est pas `home` : c'est une commande du port (D5), avec une autre destination et une autre
règle de rang. La question ouverte est donc **laquelle des deux conventions elle suit pour
l'interrupteur**. Je ne la tranche pas ici parce qu'elle est hors des deux tests. Conséquence
pratique : le patch du §1 y est indifférent, mais **celui du §2 en dépend** — il utilise
`PermissionLevel::Owners` pour passer la clause de niveau 4 et la garde de rang. Si le propriétaire
du câblage choisit la lecture de `home` (aucun passe-droit d'opérateur), le patch du §2 ne peut plus
rien prouver avec `Config::default()` (`src/wiring.rs:99`) : il faudra alors que `wiring::run` passe
`Config::all_enabled()`, sinon le test affichera « This command is disabled in the config. » au lieu
de la ligne de téléportation, et une commande de colonie ne répondra plus depuis le record.
