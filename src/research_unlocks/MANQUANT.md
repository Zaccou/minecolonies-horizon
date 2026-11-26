# Ce que ce module ne peut pas porter, et ce que ça coûte

Trois règles sont écrites : `condition::Condition` (la condition de butin, ses trois
sources et ses deux bornes), `initializers::Table` (les deux registres, leur clé, leurs
lecteurs) et `colonies::{Colonies, Held, Server}` (la force d'un effet, par position ou
par colonie). Ce fichier dit **ce qui manque autour**, avec la ligne du SDK ou de Java
qui le dit. Chaque point est un choix nommé, pas un oubli.

---

## 1. Rien n'associe une colonie à ses effets dans le port

Java garde le gestionnaire d'effets **dans la colonie** : `colony.getResearchManager()`
(`api/loot/ResearchUnlocked.java:105`), dont le `ResearchEffectManager` est une `Map`
privée (`core/research/ResearchEffectManager.java:18`). Le port a les deux moitiés et pas
le lien : `crate::research::Effects` est une valeur (`research/progress.rs:528-583`), avec son constructeur par colonie `Progress::rebuild_effects` (`:420-428`) et
`crate::colony::Colony` n'en tient aucune (le champ n'existe pas dans `colonie.rs:211-228`).

**Conséquence.** `colonies::Held` est la forme minimale de ce lien : une
`BTreeMap<i32, Effects>`. Ce n'est pas un doublon de `Effects` — c'est l'association que
personne ne portait.

**Coût.** Un appelant doit tenir la table et la remplir depuis
`Progress::rebuild_effects` (`progress.rs:420-428`) ou `Effects::rebuild` (`:600-606`) ; une colonie absente de la table est **silencieuse** (`None`,
donc Java's `null`, cf. §2), ce qui donne une condition fausse plutôt qu'une erreur. Le
jour où `Colony` portera son `Effects`, `Held` disparaît et `Server` lit le champ.

---

## 2. Le contexte de butin du SDK ne porte pas la colonie d'une entité

C'est le point le plus lourd. `ResearchUnlocked` remonte d'une entité à sa colonie par
`citizen.getCitizenColonyHandler().getColonyOrRegister()`
(`api/loot/ResearchUnlocked.java:89-93`). Le SDK ne donne pas d'entité vivante : il donne
un **instantané de faits** — `LootEntity { kind, living, on_fire, baby, vehicle,
cube_size, sheep, captain, frog_variant, chicken_variant, powered, equipment }`
(`.horizon/sdk/.../world/snapshots.rs:143-173`). Aucun id de colonie, aucune attache.

**Conséquence.** `condition::Subject` porte les deux faits que Java demande (`kind`,
`colony`), et `Parameters::of` remplit `colony` par `None` — donc, par ce chemin, la
branche « tueur citoyen » ne répond **jamais** : la chaîne passe à `THIS_ENTITY` puis à
`ORIGIN`. L'appelant qui sait la colonie écrit le `Subject` lui-même après
`Parameters::of` — `parameters.killer = Some(Subject::of("minecolonies:citizen",
Some(7)))` — et rétablit la règle le jour où la donnée existe. Le SDK ne réexporte pas
`LootEntity` (`exports/snapshots.rs:1`), donc ce module ne peut même pas écrire une
fonction qui prendrait une `&LootEntity` : il lit `entity.kind` par accès de champ.

**Ce que ça change, mesuré sur le cas réel.** La divergence n'apparaît que si les deux
colonies diffèrent : un citoyen de la colonie A tue un mob sur la terre de B, A n'a pas la
recherche et B l'a. Java répond **faux** (la colonie du tueur, `:92`), le port répond
**vrai** (l'origine, `:99`). Dans le cas courant — le citoyen tue dans sa propre colonie —
les deux répondent la même chose, parce que `ORIGIN` est alors dans la même claim.

**Coût.** Une réponse fausse dans un cas de bord, et aucune erreur nulle part : c'est
exactement le genre de silence que `condition::Decision` rend visible (la trace dit
`Killer = NoColony`, et une trace de log le montre).

**Deux façons de le fermer**, aucune dans mon dossier :
(a) une attache d'entité (`AttachmentType`, `crates/horizon-mod-vocab/src/entity/`)
portant l'id de colonie, lue hors du crochet — mais le crochet `loot_condition` ne reçoit
pas de `Host` (`hooks/loot_condition.rs:5-8` : « No enumeration or full Host is exposed ») ;
(b) un champ de plus sur `LootEntity`, côté moteur.

---

## 3. `getColonyOrRegister` écrit, et le port ne peut pas

`CitizenColonyHandler.getColonyOrRegister` (`core/entity/citizen/citizenhandlers/
CitizenColonyHandler.java:184-193`) **inscrit** le citoyen auprès de sa colonie quand son
champ est nul et qu'on n'est pas côté client ; la lecture sans effet de bord est
`getColony()` (`:195-201`), que `ResearchUnlocked` n'appelle pas. Une condition de butin
peut donc, en Java, provoquer une inscription.

**Conséquence.** Le port n'écrit rien : il n'a ni la structure à écrire ni le `Host` pour
le faire depuis un crochet de butin (§2). `Subject::colony` est une **entrée**, pas une
conséquence.

**Coût.** Aucun sur la réponse ; le port ne reproduit simplement pas l'effet de bord, et le
dit ici plutôt que de le simuler derrière une fonction qui aurait l'air de le faire.

---

## 4. Le crochet `loot_condition` n'est pas abonné, et ce n'est pas mon dossier

Le SDK offre le crochet (`crates/horizon-mod-vocab/src/hooks/loot_condition.rs:16-19` :
`[[native.hook]]`, côté serveur, `out = "holds"`, cible
`mod_api::loot_callbacks::native_loot_condition`), et le moteur l'appelle pour tout genre
hors de `minecraft:` (`horizon-world/src/loot.rs:108-123`). Un genre que personne ne
revendique **vaut faux** (`hooks/notes.rs:2273`).

**Conséquence.** Aujourd'hui, dans ce dépôt, `minecolonies:research_unlocked` vaut faux
partout — `verifier.py:252` le dit déjà des données livrées : « type de condition propre à
un mod (`minecolonies:research_unlocked`) : sans écouteur il vaut faux ». Ce module porte
la règle que le crochet appellera ; **il ne remplit pas le crochet**, parce que cela
demande `src/lib.rs` (`impl Hooks`, `[[native.hook]]` dans `horizon-mod.toml`), qui
appartient à l'orchestrateur.

**Coût.** Le butin de trésor du pêcheur reste inaccessible en jeu. La couture est prête :
`Condition::read(&data)?.evaluate(&Parameters::of(ctx), &server)` rend un `bool`, et
`Decision::trail()` donne la ligne de log.

**Le même manque vaut pour l'autre genre du même tableau** :
`minecolonies:entity_in_biome_tag` (`api/loot/ModLootConditions.java:25`, `:49-50`,
utilisé par `data/minecolonies/loot_table/fisherman.json:19`) n'a pas d'écouteur non plus
et n'est le sujet d'aucun module de ce dépôt (il n'apparaît que comme chaîne dans
`src/generation/loot.rs:624`). Ce n'est pas à ce module de le porter : il ne lit aucune
recherche.

---

## 5. Les types de butin du SDK ne se construisent pas hors du SDK

`LootContext`, `LootEntity`, `LootDamage`, `LootPlace` et `LootLevel` sont tous
`#[non_exhaustive]` (`world/snapshots.rs:102`, `:143`, `:174`, `:187`, `:200`). Un mod ne
peut donc pas fabriquer un contexte de test : `LootContext::new(seed)` (`:233-250`) est le
seul constructeur, et il rend un contexte **vide**.

**Conséquence.** `Parameters::of` est testé sur un contexte vide (quatre `None`) ; les deux `map` qui
liraient une entité (`damage.source`, `entity`) ne sont **pas exercées**, faute de
pouvoir fabriquer une entité. Les tests de `condition` qui portent sur les entités passent
par `Subject::of`, qui ne dépend pas du SDK.

**Coût.** Un bug dans le câblage `ctx.damage.source → killer` ne serait vu par aucun test
d'ici ; il faudrait un contexte fourni par le moteur (les tests du moteur en construisent,
`horizon-world/src/loot.rs:3877`).

---

## 6. Il n'y a pas de `DeferredRegister`, donc pas d'objet de registre

Un `RegistryObject` (`ModResearchEffects.java:15`, `ModResearchCosts.java:19-21`) est un
**handle** : `get()` rend l'entrée, et l'entrée n'existe qu'après l'attache au bus
(`core/MineColonies.java:106-107`). Le port n'a que la table
(`initializers::Table`) et un `Option<&Entry>` par identifiant.

**Conséquence.** Trois choses ne sont pas modélisées : la **paresse** du fournisseur
(`() -> new ResearchEffectEntry(...)`, `:39`), l'**identité** de l'objet (deux `get()`
rendent le même), et un éventuel refus de Forge sur deux enregistrements de même nom.
`Table::of` refuse la collision de clé lui-même (`Refusal::DuplicateKey`) : c'est un choix
du port, pas une reproduction de Forge, dont la source n'est pas sur cette machine.

**Coût.** Un mod tiers ne peut pas ajouter une entrée à ces deux registres dans le port ;
la table est construite par `Table::effects()` / `Table::costs()`.

**Ce qui est en revanche vérifié** : les deux noms de registre des initialiseurs sont bien
les deux des 19 de `CommonMinecoloniesAPIImpl` (`:281-285`, `:286-290`), par
`crate::api_impl::registries::by_path` — la seule divergence que rien d'autre ne
signalerait.

---

## 7. `serde_json` ne peut pas porter un nombre non fini

`Refusal::BoundNotFinite` existe pour une borne `inf` ou `NaN`. Or un `serde_json::Value`
ne peut pas en contenir : `Number::from_f64` rend `None` pour une valeur non finie, et
`Value` n'a pas d'autre porteur de nombre.

**Conséquence.** Le refus est **défensif** et n'est pas atteint par `Condition::read` sur
un document réel ; aucun test ne le couvre (le test qui le visait a été retiré plutôt que
d'être écrit contre un comportement de parseur non mesuré).

**Coût.** Java, lui, accepte `1e999` (Gson en fait `Infinity`) et une borne infinie est
alors une intention qu'il honore : `maxStrength: 1e999` veut dire « pas de plafond ».
Dans le port, ce document serait refusé — le seul écart de ce module dans le sens de la
sévérité. Il est nommé ici et dans la documentation de `condition::Refusal`.

---

## 8. Le sens de `Double.MIN_VALUE` n'est pas un manque, mais il se paie

`effect(id)` (`ResearchUnlocked.java:44-47`) passe `Double.MIN_VALUE` comme borne basse,
c'est-à-dire **4.9e-324**, le plus petit double positif — pas le plus petit, pas `-MAX`.
La condition par défaut demande donc une force **strictement positive**, et un effet
réellement nul (`fleeingspeedaddition` niveau 1 vaut 0.0) ne la satisfait pas, comme un
effet absent (`ResearchEffectManager.java:28`).

**Ce n'est pas un manque du port** : `condition::MIN_DEFAULT = f64::from_bits(1)` le
calcule, et un test le pin contre `f64::MIN_POSITIVE`, qui porte presque le même nom et
vaut 2.2e-308. C'est écrit ici parce que c'est le piège de lecture du fichier Java le plus
court des trois.
