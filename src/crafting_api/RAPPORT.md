# RAPPORT — `crafting_api`, le tag compté qui répondait pour un four

Contrôle rendu : **1 test rouge sur 92**.

```
test crafting_api::counted::tests::a_counted_tag_asks_the_same_tag_question_as_the_bare_tag ... FAILED
  panicked at src/crafting_api/counted.rs:154:9
    assertion `left == right` failed
    left: Some(16)
   right: None
```

Le test demandait : « un four satisfait-il une entrée `{"tag": "forge:chests"}` ? »,
réponse attendue `None`. Le code a répondu `Some(16)` — donc son `admits` a dit
oui pour un four, et `demand` a rendu le compte.

## La cause : un double de test qui répondait « oui » au **nom** du tag

J'ai remonté la chaîne avant de toucher quoi que ce soit :

```
CountedIngredient::demand  →  Self::admits  →  Ingredient::admits
   (counted.rs:94)            (counted.rs:84)     (src/crafting/ingredient.rs:274)
                                                    Self::Tag(tag) => facts.in_tag(tag, item)
```

Aucun maillon ne court-circuite la question du tag, et `Ingredient::admits` ne
répond rien d'autre que `Facts::in_tag` pour une variante `Tag`. Le `Some(16)`
venait donc de `in_tag` lui-même — c'est-à-dire du **double de test**, qui était
écrit ainsi :

```rust
struct Tags(Vec<String>);                       // ← des noms de tags
impl Facts for Tags {
    fn in_tag(&self, tag: &str, _item: &ItemId) -> bool {
        self.0.iter().any(|known| known.as_str() == tag)   // ← l'item est ignoré
    }
}
```

Dès que `"forge:chests"` figurait dans la liste, `in_tag` répondait `true` **pour
n'importe quel item** : un four devenait un coffre. La résolution du tag et
l'attente étaient justes toutes les deux ; c'est la source de faits qui mentait.
Conséquence : l'assertion du four était juste mais **invérifiable**, et la boucle
qui compare le tag compté au tag nu passait sans rien prouver (les deux répondaient
`true` à tout). Un rouge de ce genre ne se répare pas en changeant l'attente — il
se répare en rendant la table honnête, sinon on garde un test qui ne mesure rien.

## La ligne Java qui tranche : un tag est un ensemble d'items, et le compté hérite exactement de cet ensemble

La question posée par le test est celle de `CountedIngredient`, pas celle d'un tag
quelconque. La réponse est dans le constructeur, `CountedIngredient.java:41` :

```java
super(Arrays.stream(child.getItems()).map(ItemValue::new));   // :41
```

Le parent `Ingredient` reçoit **les piles de l'enfant**, rien de plus : l'ensemble
accepté par un `minecolonies:counted` est celui de son enfant. `Ingredient.test`
étant un test d'appartenance à cette liste, un `forge:chests` enveloppé dans
`minecolonies:counted` refuse un four. Le compte, lui, ne change que le nombre
(`:60-63` : `getItems()` recopie les piles de l'enfant, `:62` `s.setCount(count)`)
— ce qui est exactement le titre du test : « il ajoute un compte, il ne change pas
la question ».

Trois autres sites confirment qu'un tag est une énumération de membres et non un
drapeau par nom :

- `api/util/ItemStackUtils.java:151` — `ISFOOD` finit par
  `&& !stack.is(ModTags.excludedFood)` ; `ItemStack.is(TagKey)` est un test
  d'appartenance, vrai pour un membre et faux pour tout le reste.
- `core/generation/defaults/DefaultItemTagsProvider.java:151-160` — les membres qui
  font répondre vrai pour ce tag précis : `enchanted_golden_apple`,
  `poisonous_potato`, `rotten_flesh`, `spider_eye`, `tropical_fish`, `pufferfish`,
  `suspicious_stew`, `chorusBread`, `goldenBread`.
- `api/util/constant/TagConstants.java:30` — `EXCLUDED_FOOD`, pour situer où l'id
  du tag est déclaré.

Et la lecture du fichier, qui montre que l'enfant est bien un **ingrédient** :
`CountedIngredient.java:96` (`Ingredient.fromJson(json.get("item"))`) et `:97`
(`count` par défaut à 1).

## Ce qui est sur le disque, et ce que j'ai ajouté ce tour-ci

La session précédente avait déjà corrigé la cause (le double porte maintenant ses
membres dans `counted.rs` ; elle rapporte que les deux doubles de `grid.rs`
souffraient du même défaut — les versions sur le disque comparent bien le tag **et**
l'item, je les ai relues). J'ai **gardé** ce travail et je l'ai vérifié maillon par
maillon contre le Java ci-dessus. Trois ajouts :

1. **`counted.rs` — la citation qui décide, mise là où elle sert.** Le commentaire
   du double et celui de l'assertion qui tombaient citaient
   `ItemStackUtils.java:151` (le tag des aliments), utile mais indirect : pour
   `minecolonies:counted` c'est `CountedIngredient.java:41` qui tranche. Il est
   maintenant au-dessus du type `Tags` et au-dessus de `demand(furnace) == None`.

2. **`counted.rs` — le double est vérifié avant de juger.** Le test commence
   désormais par
   `assert!(!tags.in_tag("forge:chests", &item("minecraft:furnace")))` : une table
   qui ré-accepterait tout item échoue sur sa propre ligne, au lieu de faire
   passer trois assertions pour de mauvaises raisons. C'est le défaut d'origine
   rendu impossible à réintroduire silencieusement.

3. **`counted.rs` — une prémisse fausse du commentaire de module, corrigée.** Il
   affirmait que `grid.rs` est « le seul lecteur » de `CountedIngredient::demand`.
   C'est faux : rien dans `grid.rs` n'appelle `demand` (la grille lit
   `InputSlot::count`, que l'appelant remplit avec `counted.count`) ;
   `demand` n'est lu que par les tests de ce fichier. Le commentaire dit maintenant
   cela. Aucun comportement n'a changé, mais l'affirmation était fausse et c'est
   exactement le genre de phrase qui fait croire à une couverture qui n'existe pas.

Rien d'autre n'a été touché : ni `storage.rs`, ni `recipes.rs`, ni `refusal.rs`, ni
`grid.rs`, ni `MANQUANT.md`, et aucun fichier hors de `src/crafting_api/`.

## Ce qui reste vrai après la correction

- Le code de `CountedIngredient` n'a pas bougé sur ce point : pour une variante
  `Tag`, `admits` interroge `Facts::in_tag` et rien d'autre, et `demand` n'ajoute
  le compte que là où l'enfant dit oui (`:41`, `:60-63`).
- Les deux refus de `counted` restent ceux documentés : `count <= 0` est refusé
  (`CountedEmpty`) là où Java fabrique une pile vide (`:62`), et un `item` absent
  est `MissingField`.
- `MANQUANT.md` n'a pas besoin d'entrée nouvelle : la correction ne demande aucune
  primitive d'API qui manquerait.

## Mesure — ce que j'ai pu obtenir, et ce que je n'ai pas pu

J'ai mesuré avec le verrou de l'hôte (`~/bin/port-check crafting_api`, puis
`flock /home/zaccou/.port-build.lock cargo test …`) : un seul build à la fois,
c'est le point qui avait gelé la machine les 13 et 15/11. Ce que j'ai obtenu, et ce
que cela prouve — pas plus :

1. **La première passe a dit `VERT` (code 0), et ce vert ne vaut rien pour mes
   tests.** La sortie portait `test result: ok. 0 passed; … 7972 filtered out` : le
   filtre n'a sélectionné aucun test. Je ne peux donc pas affirmer que mes fichiers
   aient été recompilés à ce moment-là (un artefact plus ancien produit le même
   `VERT`), ni que les 92 tests passent. Je préfère l'écrire que m'appuyer dessus.

2. **Les passes suivantes, espacées de plusieurs minutes, échouent avant mes
   fichiers**, sur des modules d'autres agents, avec des erreurs qui changent d'un
   essai à l'autre : `E0583 file not found for module` pour `marks`, `rest`,
   `chunk`, `flags`, `grant`, `raids`, `reply`, `report` et `tests` (modules
   déclarés dans `lib.rs`, fichiers pas encore écrits), puis `E0603 module cost is
   private`, `E0603 module nbt is private`, `E0618 expected function, found
   LadderStep`, `E0599 no variant … Stonemason found for enum jobs::job::Job`,
   `E0277 [ (i32, [i32; 3]) ] cannot be known at compilation time`, `E0716
   temporary value dropped while borrowed`, `E0599 no method named usage found for
   &colony_commands::Spec`, et une erreur de syntaxe (`expected one of ,, :, or }`).
   Journaux gardés (`/tmp/pc.log` … `/tmp/pc8.log`) : **aucune de ces erreurs ne
   pointe dans `src/crafting_api/`** — `grep -c crafting_api /tmp/pc*.log` rend `0`
   sur les huit sorties. Tant que ces modules ne compilent pas, aucun test de mon
   module ne peut être **exécuté**, et le juge reste `~/bin/port-check crafting_api`
   dès que l'arbre se referme.

Le seul contrôle vert que j'aie, et il est faible : `rustfmt --edition 2024
--emit stdout` (analyse sans compiler) rend `0` sur `counted.rs`, `grid.rs` et
`mod.rs`. Cela prouve que mes fichiers se lisent, pas qu'ils se typent.

Ce que je garantis, à la lecture : la chaîne `demand → admits → in_tag` ne peut plus
rendre `Some(16)` pour un four, parce que le double compare désormais le tag **et**
l'item (`member.same_item(item, false)`), et le test vérifie cette propriété avant
de s'en servir. Ce que je ne garantis pas : le badge vert, que je n'ai pas pu
obtenir cette fois-ci.
