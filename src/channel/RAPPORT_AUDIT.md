# Audit de fidélité — `src/channel` contre `core/network/`

Périmètre : `src/channel/{mod,registry,route,split}.rs` contre
`com/minecolonies/core/network/` dans `/home/zaccou/opencode-server/workspace/minecolonies-src`.
**Aucune compilation lancée** (consigne) : la commande est en fin de rapport.

Le module n'avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md` : sa documentation de référence est
l'en-tête de `mod.rs`. C'est donc elle, plus `MANQUANT.md`, que j'ai pris pour liste
d'affirmations à vérifier — chaque ligne ci-dessous en conteste une, preuve Java à l'appui.

**Ce qui tient, et que j'ai mesuré plutôt que relu.** Les 139 lignes du registre sont
exactes : les 138 classes de `registerMessage(++idx, …)` (`NetworkChannel.java:114-279`)
sortent, dans l'ordre, identiques au tableau (`diff` des deux listes), `SplitPacketMessage`
est bien sur `0` (`:284`), et chacun des 139 `file` existe sur le disque. Les 86 / 41 / 12 du
sens et les 38 / 7 / 94 de la portée sont exacts aussi : j'ai calculé, pour chaque classe
enregistrée, son `getExecutionSide()` effectif (surcharge, sinon
`AbstractColonyServerMessage:110-113` en `final`, sinon `null`) et sa portée effective
(`extends AbstractBuildingServerMessage` ou `implements IRangeRestrictedPacket`), et les deux
totaux tombent sur ceux du tableau. Les 132 types `module::Type` se raccordent un à un au
census de `src/network` (`(file, Type)` présent, zéro écart) ; `windows::OpenBuildWindow` est
le seul type du census sans ligne, ce qui est l'arithmétique annoncée.

---

## 1. La portée : `getMaxRange()` n'est appelé par personne, la porte Java est 15

**Ce que le module affirmait.** `route.rs:257-260` : « Java:
`from.distSqr(to) <= getMaxRange() * getMaxRange()`, inclusive
(`IRangeRestrictedPacket.java:18-21`) », et `Routed::in_range` refusait donc au-delà de 5
blocs pour les 38 messages de bâtiment.

**Ce que dit le Java.** `IRangeRestrictedPacket.java:18-21` ne lit pas `getMaxRange()` :

```java
18:    default boolean isInRange(BlockPos from, BlockPos to)
19:    {
20:        return from.distSqr(to) <= DEFAULT_RANGE * DEFAULT_RANGE;   // DEFAULT_RANGE = 15, :13
21:    }
```

`getMaxRange()` (`:28-31`) est déclaré, surchargé une fois à `5`
(`AbstractBuildingServerMessage.java:71-74`) et **jamais appelé** : recherche sur tout
l'arbre, zéro occurrence hors sa déclaration et sa surcharge. Ce qui tourne, c'est
`isInRange`, méthode par défaut, et rien ne la surcharge. Ses neuf points d'appel
(`AbstractBuildingServerMessage.java:81`, `CreateColonyMessage.java:110`,
`GetColonyInfoMessage.java:75`, `ReactivateBuildingMessage.java:84`,
`PickUpTownhallMessage.java:76`, `TeleportToColonyMessage.java:73`,
`OpenInventoryMessage.java:145` et `:161`, `FarmFieldPlotResizeMessage.java:63`) donnent donc
**15 blocs à tout le monde**, message de bâtiment compris. Un port qui refuse à 5 jette des
messages que Java sert : une interaction de hut à dix blocs passe en Java et était refusée
ici.

**Correction appliquée.**
- `registry::Entry::enforced_range()` — la porte réellement appliquée : `Some(15)` dès que la
  ligne porte une portée, `None` sinon, avec les neuf sites en commentaire.
- `Entry::range` reste `getMaxRange()` : c'est un fait sur la classe, et les 38 × 5 valent
  d'être visibles. Sa doc dit maintenant « annoncé, pas appliqué ».
- `Routed::in_range` lit `enforced_range()`, donc 15, comme `:20`.
- Doc de module (`registry.rs`), doc de `Refusal::OutOfRange` (`mod.rs`) et §2 de
  `MANQUANT.md` réécrites sur cette distinction.

**Tests.** `the_gate_is_fifteen_for_every_ranged_row_and_the_announcement_is_not` (45 lignes
portent une portée : 38 annoncent 5, toutes sont gated à 15) ; et
`the_range_gate_is_inclusive_and_is_the_fifteen_java_applies` — l'attente de l'ancien test
(`refus à 6`) était fausse au regard de `:20`, elle est tranchée contre le Java : accepté à
10, accepté à 15, refusé à 16. **Aucun test supprimé.**

---

## 2. « L'autre côté ne vérifie le sens que pour un message découpé » — faux

**Ce que le module affirmait** (déviation 1, et `route.rs` la répétait) : Java testerait
`packetOrigin.equals(message.getExecutionSide())` « *only for a message that arrived
split* », donc « a small message on the wrong side is executed without a word ».

**Ce que dit le Java.** La seule chose enregistrée sur le canal est `SplitPacketMessage`, sur
l'id 0 (`NetworkChannel.java:284`) ; `registerMessage` (`:304-308`) ne remplit que deux
`Map`, il n'enregistre rien. Et tous les chemins d'envoi sauf `sendToDimension`
(`:356-359`, **zéro appelant** dans l'arbre) passent par `handleSplitting` (`:434-479`), qui
enveloppe systématiquement dans un `SplitPacketMessage` — même un corps de trois octets. Donc
tout message reçu par MineColonies traverse `SplitPacketMessage.onExecute`, et le test de
`:131-136` tourne pour **tous** les messages. Il n'existe pas de « small message » qui y
échappe.

**Correction appliquée.** Déviation 1 réécrite : le test Java tourne partout, et la vraie
déviation du port est l'autre moitié — `handleSplitting` n'a **aucun** contrôle de sens à
l'envoi, alors que `Channel::send` ajoute le miroir du test de réception. Doc de `receive`
alignée. Le code ne change pas : il était fidèle, c'est sa justification qui était fausse.

**Et une deuxième erreur dans la même phrase, corrigée.** `Channel::send` justifiait son
contrôle par « which Java would deliver to the server and then execute with the wrong
state ». Faux aussi : le récepteur Java refuse. `SplitPacketMessage.java:131-136` journalise
`"Receving {} at wrong side!"` et **retourne** avant `ctxIn.enqueueWork` — le message est lu,
décodé, puis jeté. La déviation réelle est donc plus petite et plus honnête : le port pose la
question au départ, où la réponse est un refus nommé, au lieu d'un message qui traverse le
réseau pour finir en ligne de log.

---

## 3. « Sept façons d'envoyer » pour neuf méthodes listées

`MANQUANT.md` §2 : « Java a sept façons d'envoyer » puis énumère `sendToServer`,
`sendToPlayer`, `sendToOrigin`, `sendToDimension`, `sendToPosition`, `sendToEveryone`,
`sendToTrackingEntity`, `sendToTrackingEntityAndSelf`, `sendToTrackingChunk` — **neuf**
méthodes publiques, `NetworkChannel.java:315-426`. Corrigé en « neuf » (les six
« distributeurs » de `route.rs:122` restaient justes : ce sont les six autres que
`sendToServer` / `sendToPlayer` / `sendToDimension`).

---

## 4. « Les dix qui ne surchargent rien » — il y en a douze

`registry.rs` (note de module) : « the ten that override nothing are `Bidirectional` here and
were `null` there ». Le tableau porte **douze** lignes `Bidirectional`, et j'ai vérifié
qu'elles surchargent bien toutes pas `getExecutionSide()` : id 0, 15, 17, 18, 19 (les quatre
messages de permission non-`View`, dont les surcharges sont à `PermissionsMessage.java:85`,
`:151`, `:248`, `:393`, `:545` — soit cinq sur neuf classes), 71, 118, 120, 121, 122, 130,
138. Corrigé en « twelve ». Test ajouté sur les onze lignes non nulles :
`a_row_that_overrides_no_side_accepts_both_origins` (les deux origines acceptées, réception
et envoi), qui fixe aussi le compte à douze avec l'id 0.

---

## 5. « Un corps vide n'est jamais envoyé par Java » — faux, et la vraie raison est le padding

`split.rs` (déviation 1, et le commentaire du test du corps vide) : `handleSplitting`'s
`while (currentIndex < data.length)` (`:461`) « never runs for a message that serialized to
zero bytes, so the message is silently *not sent* ».

**Ce que dit le Java.** `data` n'est pas la tranche écrite, c'est le tableau de support du
tampon : `final byte[] data = buffer.array();` (`:447`) sur `Unpooled.buffer()` (`:444`), dont
la capacité initiale par défaut de Netty est 256. `array()` rend la capacité entière, pas
`writerIndex` : `data.length` ne vaut jamais 0, et un message de 3 octets est envoyé avec
253 octets de zéro en trop (que `fromBytes` ignore). Java ne perd donc pas le message : il le
rembourre.

**Correction appliquée.** Le commentaire et l'en-tête disent maintenant ce fait, et la
déviation du port est nommée pour ce qu'elle est : le corps du port est exactement les octets
écrits, donc pas de rembourrage, et un corps vide est un unique fragment terminal vide. Le
comportement du code est conservé (il est sain), l'assertion du test aussi ; seule la
justification change.

---

## 6. Le découpeur pouvait couper un message que son propre lecteur refusait

`Splitter` imite `AtomicInteger.getAndIncrement()` et **enveloppe** à 2^31
(`NetworkChannel.java:458`) ; le test `each_message_spends_one_communication_id_and_the_counter_wraps`
l'affirme (`peek() == i32::MIN`). Mais `Fragment::from_compound` refusait
`communication < 0` : le fragment écrit par le découpeur au 2 147 483 648^e message était donc
rejeté par le lecteur du même module. Incohérence interne, sur une valeur que Java accepte :
`writeVarInt` (`SplitPacketMessage.java:67`) ne borne rien, `fromBytes` (`:77`) ne vérifie
rien, et le pair met en cache sous cette clé comme n'importe quelle autre (`:92`).

**Correction appliquée.** `communicationId` est lu sur tout `i32` (c'est un varint Java, et
le `-1` de `:26` est l'état d'un champ jamais rempli, pas une contrainte de fil). Le refus
d'index est conservé : il ne compte que vers le haut, depuis 0 (`NetworkChannel.java:456`,
`:471`). Doc de `Refusal::BadFragment` (`mod.rs`) corrigée en conséquence.

**Tests.** `a_wrapped_communication_id_is_a_legal_id_and_survives_the_round_trip` (le
fragment enveloppé traverse `to_compound`/`from_compound` puis se recompose), et
`an_index_the_sender_cannot_produce_is_refused_by_the_assembly_too` (le garde d'`accept`,
jusqu'ici non testé, sur index `-1` et `MAX_FRAGMENTS`). L'ancien cas `(-1, 0)` du test
`a_fragment_a_sender_cannot_legally_produce_is_refused` attendait un refus que le Java
n'autorise pas : il est retiré du test, pas désactivé, et les deux cas d'index restent.

**À trancher hors de mon périmètre.** `src/network/debug.rs:227` refuse encore
`communicationId < 0` pour **le même paquet** (`SplitPacket`, même cinq clés). Les deux
décodeurs d'un paquet ne disent donc plus la même chose ; c'est `channel::split::Fragment`
qui a la citation Java, et `debug::SplitPacket` qui devrait s'y raccorder. Voir §10.

---

## 7. `channel::split::Fragment` duplique `network::debug::SplitPacket`

Règle 6 : deux types, deux encodeurs, pour un seul paquet Java. `Fragment`
(`split.rs:88-134`) et `SplitPacket` (`network/debug.rs:214-234`) écrivent les mêmes cinq clés
(`communicationId`, `packetIndex`, `terminator`, `innerMessageId`, `payload`,
`SplitPacketMessage.java:65-72`) avec les mêmes noms, chacun de son côté. Un champ renommé
dans l'un ne bougerait pas dans l'autre, et le census range déjà `SplitPacket` dans
`network/debug.rs:245` — c'est donc le type « officiel » du message, doublé ici.

**Non corrigé, et pourquoi.** Fusionner demanderait d'écrire dans `src/network/debug.rs`,
hors de mon périmètre, et de réécrire les 16 tests de `split.rs`. Le raccordement propre
(le plus petit des deux délègue à l'autre) est décrit en §10 pour l'agent qui tient
`src/network`.

---

## 8. Citations fausses ou incomplètes, corrigées

| Où | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `route.rs` (3 endroits) | `core/Network.java:18` | `:21` | `new NetworkChannel("net-channel")` est à `:21` |
| `split.rs` en-tête | `toBytes`/`fromBytes` `:65-82` | `:64-82` | `@Override` à `:64`, `fromBytes` finit `:82` |
| `registry.rs` (test des constantes) | `IRangeRestrictedPacket.java:11` | `:13` | `DEFAULT_RANGE = 15` est à `:13`, `:11` est un commentaire |
| `registry.rs`, `mod.rs`, `MANQUANT.md` | `AbstractBuildingServerMessage.java:70-74` | `:71-74` | `getMaxRange` commence `:71` |
| `registry.rs` (test des permissions) | `PermissionsMessage.java:35-723` | `:35-724` | la classe ouvre `:35` et le fichier finit `:724` |
| `mod.rs` (`Refusal::UnknownId`) | `:437` seul | `:437` + `:440` | le `getOrDefault` et le `throw` sont deux lignes |
| `route.rs` (`in_range`) | `:18-21` = comparaison à `getMaxRange()` | `:18-21` + `:13` = `DEFAULT_RANGE` | §1 |

Compte de tests annoncé par `MANQUANT.md` : « 43 ». Le module en avait **45** (2 + 15 + 12 +
16 : le total oubliait `mod.rs`), et il en a **50** après cet audit. Tableau d'état et §2 mis
à jour.

---

## 9. Ce que j'ai ajouté (cinq tests) ou tranché (un test existant)

| Test | Ce qu'il fixe | Java |
| --- | --- | --- |
| `the_gate_is_fifteen_for_every_ranged_row_and_the_announcement_is_not` | 45 portées, toutes gated à 15, 38 annoncent 5 | `IRangeRestrictedPacket.java:13`, `:18-21` |
| `the_range_gate_is_inclusive_and_is_the_fifteen_java_applies` | accepté à 10 et 15, refusé à 16 | idem (attente de l'ancien test tranchée contre `:20`) |
| `a_row_that_overrides_no_side_accepts_both_origins` | 11 lignes sans surcharge + id 0 = 12, deux origines | `api/network/IMessage.java:27-36`, `:30` |
| `a_wrapped_communication_id_is_a_legal_id_and_survives_the_round_trip` | l'id enveloppé traverse le codec du module | `NetworkChannel.java:458`, `SplitPacketMessage.java:67`, `:92` |
| `the_chunk_size_is_java_s_number_and_it_is_ninety_percent_of_the_payload` | `MAX_CHUNK == 943_718` et « le plus grand ≤ 90 % » | `NetworkChannel.java:451-452` |
| `an_index_the_sender_cannot_produce_is_refused_by_the_assembly_too` | le garde d'index d'`accept`, jusqu'ici non testé | `NetworkChannel.java:456`, `:471` |

---

## 10. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé.** Consigne : deux compilations simultanées ont déjà gelé l'hôte.
   Commande que j'aurais lancée :
   ```sh
   ssh deb '/home/zaccou/bin/port-check channel'
   # équivalent direct, si le wrapper attend le crate entier :
   ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 channel::'
   ```
   Le filtre `channel::` ne joue que le module ; les tests ajoutés sont dans
   `channel::{registry,route,split}::tests`.
2. **`FriendlyByteBuf.readByteArray()` plafonne peut-être à 32 767 octets.** En 1.20.1 vanille
   la lecture sans argument passe un maximum, et je n'ai pas la source vanilla dans l'arbre
   pour dire lequel. Si c'est 32 767, les fragments de Java — 943 718 octets
   (`NetworkChannel.java:452`) — ne se relisent pas chez Java non plus, et `MAX_CHUNK` copie
   fidèlement un nombre qui ne marche pas des deux côtés. À vérifier avant de croire que la
   valeur est bonne *parce que* Java l'écrit.
3. **Constantes hors arbre** : capacité initiale par défaut de `Unpooled.buffer()` (256) et
   sémantique d'enveloppement d'`AtomicInteger.getAndIncrement()`. Ce sont des faits Netty/JDK,
   pas des lignes de ce dépôt ; mes commentaires les nomment sans les citer par ligne.
4. **`sendToDimension` « jamais appelé »** : mesuré par recherche sur l'arbre MineColonies
   (zéro appelant). Un autre mod ou un appel réflexif n'est pas exclu — mais dans ce dépôt,
   c'est du code mort qui contourne `handleSplitting` et enverrait un `IMessage` qu'aucun id
   n'enregistre (`:284` n'enregistre que l'id 0), donc une exception à l'envoi.
5. **Les champs de chaque message Rust** (132 types) ne sont pas audités ici : c'est
   `src/network`, un autre module. J'ai vérifié l'identité `(fichier, type)` et la direction,
   pas l'ordre de lecture des champs.
6. **Le comportement du moteur sur une déclaration `Bidirectional`** est lu dans la doc du SDK
   (`horizon-mod-vocab/src/payload.rs:57-73`), pas mesuré à l'exécution.
7. **`CHANNEL_VERSION` = version du manifeste.** Java épingle la version du mod
   (`NetworkChannel.java:100-101`) ; ici c'est `CARGO_PKG_VERSION`, et `horizon-mod.toml`
   déclare `0.1.0` comme `Cargo.toml` — les deux concordent aujourd'hui, mais rien dans le
   code ne les lie, et un test qui l'affirmerait casserait à chaque montée de version.
8. **Le plafond `MAX_PAYLOAD`** (1 048 576) est la limite documentée du moteur
   (`horizon-mod-vocab/src/payload.rs:148-157`), pas une mesure.
9. **Les autres modules disent encore la portée à 5 blocs** et devraient suivre la correction
   du §1 : `network/buildings.rs:11`, `network/common.rs:8` et `:73-77` (où
   `BUILDING_RANGE` n'a aucun appelant), `network/MANQUANT.md:158`, `network/RAPPORT.md:84`.
   Hors périmètre d'écriture.
10. **`network/debug.rs:227`** doit accepter le `communicationId` négatif du §6, ou
    `channel::split::Fragment` restera le seul des deux décodeurs du même paquet à être
    fidèle. Hors périmètre d'écriture.
11. Le test `a_body_past_the_fragment_bound_is_refused` alloue 60 Mo (`64 × MAX_CHUNK + 1`) ;
    il passait avant cet audit et je n'y ai pas touché, mais je ne l'ai pas ré-exécuté.
12. **Le raccordement `rust` ↔ census n'est pas garanti par un test, et ne peut pas l'être
    depuis mon dossier.** `src/network/mod.rs:101-102` déclare `#[cfg(test)] mod census;` — donc
    privé : un test de `channel` ne peut pas lire `census::all()`. Je l'ai vérifié en Python
    sur l'arbre (132 lignes `(file, Type)` toutes présentes dans le census, `SplitPacket`
    compris, plus `windows::OpenBuildWindow` qui est le seul type du census sans ligne), mais
    une faute de frappe dans une des 132 chaînes `module::Type` ne casserait aucun test
    aujourd'hui. Correctif hors périmètre : `pub(crate) mod census;` dans `src/network/mod.rs`,
    puis un test ici qui croise les deux tables.
