# Ce qui manque pour finir le contrôleur de fabriques

Chaque entrée : ce que je voulais faire, l'API qui n'existe pas, et le repli tenu
dans le code. Rien de fictif n'a été écrit à la place.

## M-1 — La moitié réseau de `IFactory` et du contrôleur

`IFactory` a **deux** paires de sérialisation : NBT (`IFactory.java:58`, `:69`) et
réseau (`:79`, `:90`). Le contrôleur a les mêmes deux (`StandardFactoryController.java:262-312`
et `:315-346`), la seconde en `writeShort(factory.getSerializationId())` suivi du
corps de la fabrique dans un `FriendlyByteBuf`.

Ce qu'il faudrait : un curseur d'octets côté invité. `mod_api` n'en expose aucun,
et le port n'en a pas : `src/network/` porte les charges qu'il ne sait pas lire
comme des `Vec<u8>` opaques (`network/common.rs`, `common::bytes`), précisément
parce que le `FriendlyByteBuf` d'une autre classe n'est pas décodable ici.

Repli : NBT seulement. `Controller::write` / `read` / `write_list` / `read_list`
couvrent la sauvegarde, qui est ce dont les data stores ont besoin. Un appelant
réseau doit encoder l'enveloppe et la transporter telle quelle.

Ce qu'il faudrait concrètement : un `ByteWriter`/`ByteReader` (`writeVarInt`,
`writeShort`, `writeUtf`, `writeNbt`) dans le vocabulaire du SDK — puis les deux
méthodes sont une projection directe des quatre ci-dessus.

## M-2 — `Class.forName` : rien ne dit qu'un nom désigne une classe qui existe

`TypeTokenFactory.deserialize` fait
`TypeToken.of(Class.forName(nom.replace("coremod","core")))` et laisse remonter
`IllegalStateException` quand la classe est absente (`TypeTokenFactory.java:52-62`).
C'est la seule chose que `Class.forName` apportait : un nom sauvegardé est
**vérifié** contre l'ensemble des classes chargées.

Ce qu'il faudrait : un registre des types existants, interrogeable par nom. Un
invité WebAssembly n'a ni chargeur de classes ni réflexion ; les types d'un crate
Rust n'ont pas de nom à l'exécution.

Repli : `TypeNameFactory::checked(Hierarchy)` refuse un nom que l'univers du
contrôleur ne contient pas (`Refusal::UnknownTypeName`), et
`TypeNameFactory::new()` accepte tout nom non vide en le disant
(`an_unknown_name_is_still_accepted_when_no_universe_was_given`). La différence
est dans le code, pas cachée.

Ce qu'il faudrait concrètement : que chaque module qui connaît un type l'inscrive
dans la `Hierarchy` de la colonie. La table existe et marche ; c'est son contenu
qui dépend des autres modules, pas son API.

## M-3 — Les arguments de type d'un `TypeToken` générique

`ReflectionUtils.getSuperClasses` part de `token.getTypes()`
(`ReflectionUtils.java:44`), ce qui, pour un `TypeToken<List<String>>`, rend
`List<String>`, `List`, `Collection<String>`, `Collection`, `Object`… Java sait
donc nommer un type **paramétré**.

`TypeTokenFactory.serialize` écrit `getRawType().getName()` (`:45`), donc un
`List<String>` est déjà sauvegardé comme `java.util.List` — l'information est
perdue à l'écriture, en Java comme ici. La différence est dans la **recherche** :
Java peut retrouver une fabrique déclarée pour `List<String>` et pas pour
`List<Integer>`.

Ce qu'il faudrait : une syntaxe de nom paramétré (`java.util.List<java.lang.String>`)
et un analyseur qui la décompose. Rien dans le SDK ne fournit de type paramétré à
l'exécution, et aucun des 59 noms de `DECLARED` n'en utilise : la perte est
théorique pour ce registre-ci.

Repli : `TypeName` est un nom **brut**. `Hierarchy::supertypes` remonte les
parents déclarés, jamais les arguments de type. C'est dit ici parce qu'un lecteur
qui chercherait `getTypes()` dans le port ne le trouvera pas.

## Ce qui n'est **pas** un manque d'API, et qui est nommé ailleurs

- **Les 52 fabriques que ce module n'installe pas.** Elles existent en Java
  (`DECLARED`) et appartiennent à des modules qui ne sont pas écrits :
  localisations, requestables, resolveurs, data stores, réglages.
  `install_in_scope` les rend par leur nom dans `Report::absent` — 52 au dernier
  passage. Ce n'est pas une API manquante, c'est du travail qui n'est pas fait, et
  le registre refuse de faire semblant. `RecipeStorageFactory` en fait partie :
  `crafting_api::recipes` n'a aucun aller-retour de compound pour elle.
- **Les ids.** Les 59 sont mesurés et distincts (`VERIFIED_IDS`) ; la méthode
  d'extraction et le piège qu'elle a révélé sont écrits au-dessus de la constante.
- **Le journal.** Java écrit `Log.getLogger().error(...)` quand une
  désérialisation échoue et continue (`StandardFactoryController.java:309`,
  `:343`). Le port ne journalise pas : il rend le refus et laisse l'appelant
  décider. Ce n'est pas une perte d'API, c'est un choix, et il est testé.
