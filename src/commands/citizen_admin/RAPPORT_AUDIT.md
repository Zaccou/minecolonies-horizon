# Relecture de fidélité — les commandes citoyen (`src/commands/citizen_admin/`)

17/11/2026. Relecture **sans porter rien de neuf** : chaque commande citoyen du port a été re-dérivée
du Java, puis le Rust comparé. Sources : `core/commands/citizencommands/`
(`CommandCitizenInfo`, `CommandCitizenList`, `CommandCitizenKill`, `CommandCitizenTeleport`,
`CommandCitizenSpawnNew`, `CommandCitizenReload`), `core/commands/commandTypes/` (`IMCCommand`,
`IMCOPCommand`, `IMCColonyOfficerCommand`), `core/commands/arguments/ColonyIdArgument.java`,
`core/colony/managers/CitizenManager.java`, `core/colony/CitizenData.java`,
`core/colony/ColonyManager.java`, et les phrases de
`assets/minecolonies/lang/manual_en_us.json`.

**Résultat : 5 divergences corrigées, 4 gardées et déclarées, 3 prémisses de la mission fausses.**
Aucune compilation n'a été lancée (interdit) : les tests ajoutés sont écrits, non exécutés — voir §6.

---

## 1. Les prémisses fausses de la mission

1. **`CommandCitizen.java` n'existe pas** dans cet arbre. Il n'y a pas de classe parente des commandes
   citoyen : les six sont des classes indépendantes qui implémentent directement une interface de
   `commandTypes/`. Rien n'est résolu par un ancêtre commun.
2. **`AbstractCitizensCommands.java` n'existe pas non plus**, ni aucun utilitaire de résolution de
   citoyen partagé. Le clone est superficiel (`minecolonies-src/.git/shallow`), donc l'historique ne
   peut pas dire **quand** ces deux fichiers ont disparu — je ne peux que constater leur absence.
3. **Il n'y a pas de résolution « par nom » ni « par entité visée ».** Les six commandes prennent un
   identifiant entier (`IntegerArgumentType.integer(1)`) et appellent
   `colony.getCitizenManager().getCivilian(int)` (`CitizenManager.java:484-487`), qui est un
   `Map.get` sur le roster **de cette colonie**. Une cible nommée ou une entité pointée n'existe pas
   dans ce sous-arbre : la seule autre voie est `citizens modify`, hors périmètre (`MANQUANT.md` §8).

Conséquence : la « resolution du citoyen (par id, par nom, par entité visée) » demandée se réduit à
**une** règle, déjà portée et revérifiée ici (ligne 5 du tableau).

---

## 2. Le tableau — chaque règle, son Rust, son Java, le verdict

Verdicts : **identique** (même règle, même sortie) · **corrigé** (divergence réparée dans ce
dossier) · **gardé** (divergence assumée, argumentée §4) · **équivalence** (formulation différente,
même effet démontrable).

### 2.1 `citizens info` — `CommandCitizenInfo.java`

| # | Règle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 1 | forme : `citizens info <colonyID> <citizenID>` | `mod.rs:300` (`path`), `:325` (`tail`) | `:173-178` | identique |
| 2 | `citizenID` est un entier **≥ 1** | `mod.rs:719` (`citizen_id`) | `:177` `integer(1)` | identique |
| 3 | autorité : gérant de colonie | `mod.rs:357` (`authority`), `:860-865` | `:32` `IMCColonyOfficerCommand` | identique |
| 4 | colonie résolue avant tout le reste | `mod.rs:846-858` + `target.rs:67` | `:42` `getColony` | **corrigé** (D1) |
| 5 | citoyen cherché dans **ce** roster | `target.rs:120` (`citizen`) | `:43` + `CitizenManager.java:484-487` | identique |
| 6 | inconnu → « Wrong citizen ID, no citizen found. », rend 0 | `reply.rs:243-246` | `:45-49` | **gardé** (K2) |
| 7 | ligne d'identité `ID:  %d  Name:  %s` (deux espaces de chaque côté) | `reply.rs:334` (`desc`) | `:51` + lang `:441` | identique |
| 8 | position de l'entité + clic `/tp x y z` | `reply.rs:348`, `:354` | `:58-63`, `:158-161` | identique |
| 9 | santé `%s %s` (donc « 20.0 », pas « 20 ») | `reply.rs:661` (`number_f`) | `:65-66` | identique |
| 10 | sans entité : dernière position + « Citizen entity not loaded! » | `reply.rs:371-391` | `:68-76` | identique |
| 11 | ligne maison toujours imprimée, clic inclus ; ordre résidence → taverne **construite** → hôtel de ville → centre | `reply.rs:393-398`, `target.rs:310` | `:78-83` + `CitizenData.java:2126-2149` | identique |
| 12 | ligne travail, ou « No work position found! » | `reply.rs:400-407` | `:85-97` | identique |
| 13 | ligne métier **seulement si** la hutte porte un module de travail | `reply.rs:409-435`, `target.rs:350` | `:99-120`, `:104` | équivalence (proxy, §5) |
| 14 | le métier affiché est la **clé** (`com.minecolonies.job.builder`) — bug de Java reproduit | `reply.rs:424` | `:108` | gardé (déjà `MANQUANT.md` §4) |
| 15 | ligne d'activité : trois chaînes de l'IA, seulement si l'entité existe | `reply.rs:425-432` | `:110-119` | gardé (pas d'IA, `MANQUANT.md` §7) |
| 16 | `Stuck level: <int>` en littéral | `reply.rs:437-440` | `:122-127` | identique |
| 17 | ligne aliments (4 valeurs, liste jointe `a, b`) — **aucune ligne** si la liste est vide | `reply.rs:442-455` | `:129-147`, `:139` | gardé (Java plante, `MANQUANT.md` §5) |
| 18 | rend 1 | `mod.rs:875-884` | `:149` | identique |
| 19 | aucun switch de config | `mod.rs:72` (`Config` n'a que `kill_citizens`) | `ServerConfiguration.java:150-159` (pas de `canPlayerUseCitizenInfoCommand`) | identique |

### 2.2 `citizens list` — `CommandCitizenList.java`

| # | Règle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 20 | forme : `citizens list <colonyID> [startpage]`, page `integer(1)` | `mod.rs:325`, `:739` | `:161-167` | identique |
| 21 | sans page : page 1 | `mod.rs:739-742` | `:46` | identique |
| 22 | 9 par page, `pageCount = count/9 + (count%9==0 ? 0 : 1)` | `reply.rs:466-469` | `:36`, `:66-67` | identique |
| 23 | page hors bornes → page 1 (y compris `count = 0`, qui donne « page 1 of 0 ») | `reply.rs:471` | `:69-72` | identique |
| 24 | tranche `[9*(page-1) .. min(9*page, count))`, vide si l'index sort | `reply.rs:473-481` | `:74-77`, `:87-100` | identique |
| 25 | en-tête `--- page %d of %d ---` **avant** les citoyens | `reply.rs:483` | `:78-81` | identique |
| 26 | une ligne par citoyen, clic `/minecolonies citizens info <col> <id>` | `reply.rs:484-485`, `:340` | `:104-108`, `:34` | identique |
| 27 | ligne de position **seulement** si l'entité est chargée | `reply.rs:486-492` | `:110-115` | identique |
| 28 | pied : `prev = max(0, page-1)`, `next = min(page+1, count/9+half)` | `reply.rs:506-521` | `:130-131` | identique |
| 29 | pied composé `— prev \| next —`, boutons or et gras | `reply.rs:506-521`, `:628-645` | `:133-148` | identique |
| 30 | diffusion `sendSuccess(…, true)` | — | `:79`, `:106`, `:114`, `:145` | gardé (K3) |

### 2.3 `citizens kill` — `CommandCitizenKill.java`

| # | Règle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 31 | forme et autorité (gérant) | `mod.rs:325`, `:357` | `:82-87`, `:27` | identique |
| 32 | switch `canPlayerUseKillCitizensCommand` **après** le rang, **avant** le citoyen, court-circuité par l'opérateur | `mod.rs:867-871`, `:1030` | `:37-43` | identique |
| 33 | citoyen inconnu → refus nommé, rend 0 | `mod.rs:893-896`, `reply.rs:243` | `:45-51` | gardé (K2) |
| 34 | entité absente (morte **ou** déchargée) → « Citizen entity not loaded! », rend 0 | `mod.rs:897-906` | `:53-59` | identique |
| 35 | trois lignes (identité, position, « Has been killed. ») **puis** la mort | `reply.rs:525` | `:61-65` puis `:67` | **corrigé** (D4) |
| 36 | `die(damageSources().source(DamageSourceKeys.CONSOLE))` | `mod.rs:170-183` (`Effect::KillCitizen`) | `:67` | corrigé côté contrat (D4) |
| 37 | rend 1 | `mod.rs:907-915` | `:69` | identique |

### 2.4 `citizens teleport` — `CommandCitizenTeleport.java`

| # | Règle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 38 | forme : `… <citizenID> <location:vec3>` | `mod.rs:325`, `:765` | `:77-84`, `:82` `Vec3Argument.vec3()` | identique |
| 39 | coordonnée décimale ramenée au bloc (`BlockPos.containing` = plancher) | `mod.rs:781` (`block_coordinate`) | `:55-56` | identique |
| 40 | `~` et `^` refusés (le dispatcher les résout avant) | `mod.rs:781-792` | `:55` (résolution par le dispatcher) | gardé, documenté |
| 41 | autorité (gérant), citoyen puis entité, dans cet ordre | `mod.rs:357`, `:916-931` | `:26`, `:38-52` | identique |
| 42 | « même niveau » : `source.getLevel() == entityCitizen.level` | `mod.rs:927-937` | `:58` | **équivalence démontrée** (D3) |
| 43 | `moveTo(x, y, z, yaw d'origine, pitch d'origine)` puis `navigation.stop()` | `mod.rs:184-196` (contrat) | `:60-61` | **corrigé** (D3) |
| 44 | autre niveau : rien ne bouge, rend **1**, aucune ligne | `mod.rs:943-950` | `:58-64` | identique |
| 45 | rend 1, aucune ligne dans tous les cas | `mod.rs:946-950` | `:64` | identique |

### 2.5 `citizens spawnNew` et `citizens reload`

| # | Règle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 46 | `spawnNew` : opérateur, `IMCOPCommand` | `mod.rs:366-368`, `:839-844` | `:23`, `:51-55` | identique |
| 47 | `spawnOrCreateCivilian(null, world, [], true)` et le nom rendu par l'hôte | `mod.rs:952-966`, `reply.rs:536` | `:34-35` | identique |
| 48 | sans hôtel de ville, Java déréférence un `null` : le port refuse nommément | `mod.rs:954-960` | `CitizenManager.java:238-242` + `:264`, puis `:34-35` | gardé (refus inventé, `MANQUANT.md` §3/§6) |
| 49 | `reload` : **aucun** contrôle d'entité, `updateEntityIfNecessary()` puis le message | `mod.rs:967-978` | `:29-43` | identique |
| 50 | `reload` : « Updated entity for citizen ID %s. » | `reply.rs:530` | `:41` + lang `:465` | identique |

### 2.6 La chaîne, les refus, les messages

| # | Règle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 51 | ordre : opérateur → colonie → rang → switch → travail | `mod.rs:832-874` | `IMCOPCommand:20-39`, `IMCColonyOfficerCommand:22-48`, `CommandCitizenKill:37-43` | identique |
| 52 | un non-opérateur voit « Must be OP » avant toute résolution de colonie | `mod.rs:839-844` | `IMCOPCommand.java:33-37` | identique |
| 53 | colonie introuvable (numéro) → « Colony with ID %s could not be found in this dimension! » | `reply.rs:280-291`, `:188` | `ColonyIdArgument.java:110-113` + lang `:468` | **corrigé** (D2) |
| 54 | colonie introuvable (`@here`, uuid, nom) → « There is no colony here » | `reply.rs:280-291`, `:193` | `ColonyIdArgument.java:32-33` + lang `:393` | corrigé (D2) |
| 55 | `citizens` ou `kill` seul → « incomplete command » | `mod.rs:106-110`, `:604-609` | `CommandTree.java:27`, `:60-66` | équivalence (nommé) |
| 56 | argument manquant / en trop / du mauvais type → erreur de Brigadier | `mod.rs:719-823` | Brigadier, via `RequiredArgumentBuilder` | équivalence (nommé) |
| 57 | « ancienne » clé de config `citizen info` : la ligne de langue existe, la règle non | `mod.rs:72` | `ServerConfiguration.java:150-159` | identique |

---

## 3. Les divergences corrigées

### D1 — la colonie était résolue sans tenir compte de la dimension (le plus grave)

**Java.** `ColonyIdArgument.getColony` lit
`IColonyManager.getInstance().getColonyByWorld(colonyId, context.getSource().getLevel())`
(`ColonyIdArgument.java:107`), c'est-à-dire **la capacité de ce monde-là**
(`ColonyManager.java:233-243`) : la colonie 7 de l'overworld **n'existe pas** quand la commande est
tapée depuis le Nether → `COMMAND_COLONY_ID_NOT_FOUND`, rend 0. Même chose pour `@here`
(`getIColony(level, pos)`, `:139-144`). Mais `@mine`, un uuid et un nom passent par
`resolveByOwner` (`:120-127`, `:165`, `:223`, `:246`), et sur un serveur `getIColonyByOwner(w, uuid)`
**ignore `w`** : il répond `getColonyByOwner(uuid)` (`ColonyManager.java:518-520`), qui parcourt
toutes les colonies (`:548-564`). Donc : deux options filtrées par dimension, trois non.

**Ce que faisait le port.** `Fleet::resolve` ne filtre jamais par dimension, et `resolve_colony`
retournait la colonie telle quelle. `citizens kill 7 1` tapé depuis le Nether **tuait** un citoyen de
l'overworld : Java refuse la commande.

**Avant** (`target.rs`) :

```rust
pub fn resolve_colony<'a>(
    fleet: &'a Fleet,
    reference: &ColonyRef,
    actor: Actor,
) -> Result<&'a Colony, Refusal> {
    let id = fleet.resolve(reference, actor).map_err(Refusal::Colony)?;
    Ok(fleet.get(id).expect("resolve answered an id the fleet holds"))
}
```

**Après** (`target.rs:67-99`), la signature prend le niveau de la source et une seule règle est
ajoutée :

```rust
    let colony = fleet.get(id).expect("resolve answered an id the fleet holds");
    if looked_up_per_dimension(reference) && colony.dimension != level {
        // `:107-113`: the id exists, not in this dimension, so it is not found.
        return Err(Refusal::Colony(crate::commands::Refusal::UnknownColony {
            reference: per_dimension_reference(reference),
        }));
    }
    Ok(colony)
```

avec `looked_up_per_dimension` = `Id` ou `Here` (les trois autres options restent non filtrées,
comme `ColonyManager.java:548-564`). L'appelant est `mod.rs:846-858`.

**Test changé, et pourquoi.** `teleport_from_another_dimension_changes_nothing_and_still_ran`
utilisait `teleport 7 …` depuis le Nether pour atteindre la règle `:58` — or Java n'y arrive jamais par
ce chemin (refus à la résolution). Le test nomme maintenant la colonie `@mine`
(`CommandCitizenTeleport.java:58` reste alors la seule règle en jeu), et un second test
(`a_citizen_of_another_dimension_is_not_reached_by_id`) tient le refus pour les cinq commandes.

### D2 — deux phrases de Java, une seule portée (et la mauvaise)

**Java.** Deux messages différents, choisis par l'option qui a échoué, pas par le goût :
`COMMAND_COLONY_ID_NOT_FOUND` = « Colony with ID %s could not be found in this dimension! »
(lang `:468`, levé par `:110-113`) pour un **numéro**, et `ERROR_UNKNOWN_COLONY`
(`ColonyIdArgument.java:32-33`) = « There is no colony here » (lang `:393`, levé `:123`, `:142`) pour
`@here`, un uuid ou un nom. Le discriminateur est le code de Java lui-même :
`ColonyIdOption.matches` décide qu'un mot est un id en essayant de le parser (`:180-188`).

**Ce que faisait le port.** Tous les cas passaient par `src/commands/reply.rs:359-361`, dont le
*fallback* de la clé `com.minecolonies.command.colonyidnotfound` dit **« There is no colony %s »** —
une paraphrase, pas la phrase de la clé. Comme le crate n'embarque pas de fichier de langue, c'est
cette paraphrase que le joueur lisait, pour tous les cas.

**Avant** (`reply.rs`) : `Refusal::Colony(inner) => crate::commands::reply::refusal(inner),`

**Après** (`reply.rs:280-295`) : `Refusal::Colony(inner) => colony_refusal(inner)`, où le cas
« colonie introuvable » est rendu avec **sa** clé et **sa** phrase de Java, et où le choix entre les
deux se fait par le même test que `ColonyIdOption.matches`. Les autres refus de colonie (argument,
rang) restent délégués au module voisin.

Même méthode que le correctif déjà consigné pour `playernotfound` (`CITIZEN_COMMANDS.md` §5.9) :
`src/commands/reply.rs` n'est pas modifié (hors dossier) — c'est son propriétaire qui doit reprendre
les deux phrases.

### D3 — le contrat de `teleport` était incomplet (rotation) et sa règle mal citée

**Java.** `entityCitizen.moveTo(x, y, z, entityCitizen.getViewYRot(1F), entityCitizen.getViewXRot(1F))`
puis `entityCitizen.getNavigation().stop()` (`CommandCitizenTeleport.java:60-61`) : la rotation passée
est celle de l'entité, donc le citoyen **garde son orientation** ; un hôte qui appelle un `moveTo` nu le
retourne vers le nord.

**Avant** : l'effet ne disait que `moveTo(...)` et `getNavigation().stop()`.
**Après** (`mod.rs:184-196`) : le contrat nomme la rotation et la conséquence.

**La règle du niveau** (`:58`) : Java lit `entityCitizen.level`, le port `colony.dimension`. Ce n'est
pas la même lecture, mais c'est la même valeur dans tout état atteignable — l'entité d'un citoyen est
créée dans le monde de sa colonie (`CitizenManager.java:270-300`, appelée avec `colony.getWorld()`) et
rien dans Java ne déplace un citoyen d'un niveau à l'autre. Depuis D1, la résolution garantit en plus
que la source est dans la dimension de la colonie pour les options filtrées. L'équivalence est
maintenant écrite au-dessus de la ligne (`mod.rs:927-936`), avec la raison de ne pas faire porter le
niveau par la fiche : une fiche qui le contredirait serait un mensonge de l'appelant.

### D4 — `kill` : l'ordre envoi/mort et la source de dégâts étaient implicites

**Java.** Les trois lignes partent en `:61-65`, **puis** `die(...)` en `:67`, avec
`damageSources().source(DamageSourceKeys.CONSOLE)`.

Le port construit bien les lignes dans la réponse et la mort dans l'effet, mais rien ne disait à
l'hôte dans quel ordre appliquer les deux, ni quelle source de dégâts prendre.
**Après** (`mod.rs:178-182`) : les deux contrats sont écrits sur `Effect::KillCitizen`.

### D5 — sept citations fausses

Une règle sans sa bonne ligne n'est pas sourcée. Corrigées :

| Où | Avant | Après | Vérité Java |
| --- | --- | --- | --- |
| `mod.rs` (autorité, `reload`) | `CommandCitizenReload.java:158` | `:21` | la classe est à la ligne 21 (fichier de 61 lignes) |
| `mod.rs` (`Effect::ReloadCitizen`) | `:177` | `:40` | `updateEntityIfNecessary()` |
| `reply.rs` (`reload`) | `:178` | `:41` | l'envoi du message |
| `mod.rs` (test `reload`) | `:177-179` | `:40-41` | idem |
| `MANQUANT.md` §3 | `:173` | `:36` | le `COMMAND_CITIZEN_NOT_FOUND` de `reload` |
| `MANQUANT.md` §6 | `:177` | `:40` | idem que ci-dessus |
| `target.rs` (aliments) | `CitizenData.java:1254-1257` | `:363` | `citizenFoodHandler = new CitizenFoodHandler(this)` |
| `target.rs` (maison) | `:2135-2143`, `:2148`, `:2151` | `:2136-2140`, `:2141-2144`, `:2145`, `:2148` | taverne, hôtel de ville, centre, `return null` |
| `mod.rs` (spawn) | `CitizenManager.java:239-243` | `:238-242` + `:264` | le repli sur l'hôtel de ville, puis le `return data` (null) |
| `mod.rs` (sous-commande absente) | `CommandTree.java:25-29` | `:27` + `:60-66` | le littéral nu, rendu tel quel par `build()` |
| `mod.rs` (les `kill`) | « `:11` in each » | `:11` pour `animals`/`monster`, `:10` pour les quatre autres | lignes de classe |
| `mod.rs` (`Subcommand::ALL`) | « in the order the trees list them » | ordre du port, dit comme tel | l'arbre `citizens` enregistre info, kill, list, modify, reload, spawnNew, teleport, … (`EntryPoint.java:72-81`) |
| `CITIZEN_COMMANDS.md` (tableau) | `:158`, `:166-180` | `:21`, `:29-43` | idem |

---

## 4. Les divergences gardées, et pourquoi

### K1 — le port parle là où Java se tait

`IMCColonyOfficerCommand.checkPreCondition` retourne `false` **sans aucun message** pour un
non-gérant (`:22-48`) ; `CommandHelp` rend `0` sans rien dire depuis la console (`:29-33`) ;
`CommandGetRanks` rend `0` sans rien dire quand le nom ne résout personne (`:61-68`). Le port nomme la
règle et l'écrit au joueur.

C'est une décision **du port entier**, portée par `src/commands/reply.rs` (hors dossier), pas une
erreur de ce sous-arbre : je ne la change pas ici, parce qu'un correctif local rendrait l'arbre
`citizens` muet et l'arbre `colony` bavard pour la même règle. Elle est maintenant déclarée dans
l'en-tête du module (`mod.rs:39-47`) pour que le câblage sache que ces phrases-là sont du port.

### K2 — une ligne de détail après la phrase de Java

`Refusal::UnknownCitizen` et `CitizenNotLoaded` ajoutent une seconde ligne (« Colony 7 has no
citizen 99. ») après la phrase exacte de Java. Java n'a que la première. Déjà argumenté
(`MANQUANT.md` §3), et c'est le refus nommé qui porte l'information pour les journaux.

### K3 — pas de diffusion

Java envoie `true` (diffusion aux opérateurs) pour `list`, `kill`, `reload`, `spawnNew`, `ranks`,
`backup`, `help`, et `false` pour `info` seul. Le vocabulaire de réponse du SDK ne connaît que le
demandeur : `CommandResult.feedback` = « messages received by the **source** »
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/command/mod.rs:203-208`). Ce n'est donc pas un oubli
du port mais une absence de canal (citation ajoutée à `MANQUANT.md` §9).

### K4 — un nom de joueur inconnu, deux phrases selon l'endroit

Le refus `UnknownPlayer` est produit par deux chemins différents : `ranks` (où Java dit
« Player %s could not be found. », `CommandGetRanks.java:73`) et l'argument colonie (où
`ColonyIdArgument.PlayerNameOption` lève `argument.player.unknown`, `:248`, phrase **vanille**
« Unknown player »). Le variant est le même, donc rendre la phrase vanille casserait `ranks` et
inversement. Non corrigé, faute de pouvoir distinguer les deux dans le type : à trancher par le
propriétaire de `src/commands/rules.rs` (ajouter un variant, ou porter l'option qui a échoué).

---

## 5. Ce que je n'ai pas pu vérifier

1. **Aucune compilation, aucun test lancé** — interdit par la mission. Les 2 tests ajoutés et les 4
   modifiés sont écrits, pas exécutés. `MANQUANT.md`, `CITIZEN_COMMANDS.md` et ce rapport peuvent
   donc contenir une erreur de type que seul `port-check citizen_admin` révélera.
2. **Les phrases exactes de Brigadier** (argument manquant, en trop, mauvais type). Java les laisse au
   dispatcher et je n'ai pas exécuté de serveur : le port les remplace par ses propres refus nommés,
   ce qui est une équivalence de *règle*, pas de *texte*.
3. **Le centrage de `vec3`.** Le SDK dit que `vec3` centre `x` et `z` sur le bloc (`5` devient `5.5`,
   `horizon-mod-vocab/src/command/mod.rs:101-102`). Vérifié **sur le papier** que cela ne change pas
   la position finale : `Vec3Argument.getBlockPos` passe par `BlockPos.containing`, un plancher, et
   `floor(5.5) = floor(5) = 5`, `floor(-2.5) = floor(-3) = -3`. Non vérifié en jeu.
4. **`Float.toString` (Java 17) contre `{}` de Rust** pour une santé non entière. Les deux donnent la
   forme la plus courte qui se relit pour les valeurs usuelles (`20.0`, `19.5`) ; Java 17 n'utilise
   pas encore Ryu (bascule en JDK 19), donc une valeur comme `0.1` reste une hypothèse, pas une
   mesure.
5. **Le proxy « module de travail »** (`has_worker_module` = « au moins un module qui déclare des
   compétences ») contre `hasModule(WorkerBuildingModule.class)`. Validé par la table de
   `src/jobs/employment.rs` et son test `the_three_modules_that_are_not_worker_modules_state_no_skills`
   (trois modules sans compétences : les deux carrières et les coursiers d'entrepôt) — pas par une
   comparaison hutte par hutte avec les modules Java.
6. **`Colony.dimension` contre `Session.level`** : le port compare deux chaînes. Si l'hôte écrit
   l'une en `minecraft:overworld` et l'autre en `overworld`, D1 refusera des colonies valides. Je n'ai
   pas vu d'endroit qui garantisse l'orthographe ; c'est un contrat à poser au câblage.
7. **Le cas `spawnNew` sans point d'arrivée autre que « pas d'hôtel de ville ».** Java rend aussi
   `null` quand le chunk de l'hôtel de ville n'est pas chargé ou qu'aucun point de spawn n'est trouvé
   (`CitizenManager.java:246-263`). Le port ne peut pas le savoir sur données et laisse donc passer
   l'effet : c'est à l'hôte de refuser là.
8. **L'historique de `CommandCitizen.java` / `AbstractCitizensCommands.java`** : clone superficiel,
   `git log` muet — je ne peux dater leur disparition.

---

## 6. Les tests touchés (dans ce dossier seulement)

| Fichier | Test | Ce qui change |
| --- | --- | --- |
| `mod.rs` | **`a_citizen_of_another_dimension_is_not_reached_by_id`** | **nouveau** : les cinq commandes citoyen refusent par « Colony with ID 7 could not be found in this dimension! » quand la colonie vit dans un autre monde |
| `mod.rs` | `teleport_from_another_dimension_changes_nothing_and_still_ran` | nomme la colonie `@mine` : c'est le seul chemin qui atteint `:58` en Java (D1) |
| `mod.rs` | `spawn_refuses_a_colony_with_no_arrival_position`, `reload_updates_the_entity_and_names_the_id` | commentaires de source corrigés (D5) |
| `target.rs` | **`a_numeric_colony_of_another_dimension_is_not_found_but_mine_is`** | **nouveau** : numéro et `@here` filtrés par dimension, `@mine` non |
| `target.rs` | `a_colony_reference_resolves_…`, `a_stranger_resolving_a_colony_…` | suivent la nouvelle signature (`level`) |
| `reply.rs` | `every_refusal_says_the_rule_that_fired_and_is_namespaced` | le cas « colonie inconnue » attend la phrase de Java, et un second cas tient la phrase `@here`/uuid/nom |

Total : 67 tests → 69, toutes choses égales par ailleurs.
