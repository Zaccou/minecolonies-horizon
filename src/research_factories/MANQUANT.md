# Ce que ces trois fabriques ne peuvent pas porter

Les trois portes sont écrites : `research_factories::{global, local, effect}`, plus l'entrée unique
`read(Factory, &[Fact])`. Ce fichier dit **ce qui manque autour**, avec la ligne de Java ou du SDK qui le
dit. Chaque point est un choix, pas un oubli.

---

## 1. Le SDK n'a pas de composant de texte

`IGlobalResearchFactory` prend deux `TranslatableContents` (slots 3 et 4, `:42-50`), que
`GlobalResearchFactory` réduit à leur clé (`:74`, `:78`) et que le NBT relit comme deux chaînes
(`:128-129`). Le SDK (`/.horizon/sdk/api/crates/`) n'expose aucun type de texte : `Fact::Text` porte donc
la **clé**, et `Global::{name, subtitle}` la gardent brute.

**Conséquence.** Rien ne résout une clé : l'écran devra le faire, ou le port restera en clés. La table
`research::tree::TABLE` a déjà jeté `name` et `subtitle` (115 lignes du JSON portent un sous-titre), donc
`Global::of` les laisse vides et `Global::verify` ne les compare pas — une déclaration qui nomme une autre
clé passe la vérification et perd la sienne.

**Coût.** Un data pack qui renomme une recherche ne change rien à l'affichage, qui n'existe pas encore.

## 2. Il n'y a pas de registre de fabriques

`StandardFactoryController` tient les trois fabriques par identifiant de sérialisation
(`SerializationIdentifierConstants.java:36-37` : `GLOBAL_RESEARCH_ID` **28**,
`LOCAL_RESEARCH_ID` **29**) et les enveloppe sous `NType`/`Data` (`StandardFactoryController.java:29-31`).
Ce contrôleur n'existe pas dans le port : `research::progress` écrit déjà l'enveloppe à la main
(`progress.rs:144-151`) et garde `TYPE_LOCAL_RESEARCH = 29`.

**Conséquence.** `read` est appelé directement, avec la bonne `Factory` en argument : un appelant qui lit
un enregistrement doit savoir lequel il lit. Java le savait par l'identifiant.

**Coût.** Un mod ne peut pas ajouter une quatrième fabrique, et l'identifiant **28** n'a aucun domicile
dans le port (la recherche globale n'est jamais sérialisée : la table est compilée).

## 3. Rust n'a pas de `null` dans un tableau

`context` est un `Object[]` Java : n'importe quel slot peut valoir `null`, et seule la fabrique d'effet le
vérifie (`IResearchEffectFactory.java:30-33`). Le port a dû en faire une **valeur**, `Fact::Null`, que
l'appelant écrit explicitement.

**Conséquence.** Là où Java laisse passer un `null` dans un slot non contrôlé (les slots 1 et 3 de la
fabrique locale, qui ne sont jamais lus), le port le laisse passer aussi — mais il faut l'écrire.
Un `null` dans un slot contrôlé est un refus nommé, jamais un `NullPointerException`.

**Coût.** Un seul : `Global::of` doit émettre `Fact::Null` pour la racine, ce qui rend visible la
cinquième prémisse (une racine n'a pas de forme à douze slots).

## 4. Le `Object` de la fabrique d'effet est réduit à un `f64`

`IResearchEffectFactory` prend `(String id, Object obj)` et **n'a aucune implémentation** : rien dans
l'arbre ne dit ce que `obj` doit être. Le port choisit `f64`, parce que le seul effet existant,
`GlobalResearchEffect`, porte un `double` (`GlobalResearchEffect.java:60`) que ses deux lecteurs lisent
comme tel (`:93`, `:124-127`).

**Conséquence.** Une fabrique d'effet pour un autre type d'effet (un déverrouillage booléen, par exemple)
ne peut pas passer cette porte. Les déverrouillages livrés ne sont pas concernés : ils valent `1.0` dans
leur échelle (`research::effect::EFFECTS`).

**Coût.** Un `IResearchEffect` d'une autre forme demande sa propre porte, pas un `Object` fourre-tout.

## 5. Les deux `serialize(…, FriendlyByteBuf)` ne sont pas portés

La recherche globale et l'enregistrement local ont chacun une forme **paquet**
(`GlobalResearchFactory.java:158-199`, `LocalResearchFactory.java:75-83`). Le SDK n'expose aucun
tampon d'octets : il n'y a rien à écrire dedans.

**Conséquence.** Un enregistrement ne voyage que sous forme de compound NBT
(`progress::to_compound` / `from_compound`). C'est suffisant ici — un mod était sans client — mais un
paquet qui arriverait d'un serveur Java n'aurait pas de lecteur.

**Coût.** Nul tant qu'il n'y a pas de client ; nommé parce qu'un relecteur cherchera les deux méthodes.

## 6. Quatre branches, et pas une de plus

`GlobalResearchTree.addBranchData` accepte n'importe quel identifiant (`:132-136`) : un data pack peut
déclarer une cinquième branche. Le port en a quatre (`research::BRANCHES`) et refuse le reste
(`FactoryError::UnknownBranch`).

**Conséquence.** Une recherche d'une branche inconnue ne peut être ni déclarée ni vérifiée ici ; elle est
refusée par son nom au lieu d'être rangée dans une `HashMap` de plus.

**Coût.** Un data pack qui ajoute une branche demande une ligne dans `research::branch`, pas une
généralisation de ce module.

## 7. `verify` ne vérifie pas les deux clés de texte

La table ne porte ni `name` ni `subtitle`, donc `Global::verify` compare six champs (branche, parent,
profondeur, ordre, drapeaux — l'id étant la clé de la recherche) et **pas** les deux clés.

**Conséquence.** Une sauvegarde qui nomme une autre clé de traduction est acceptée et sa clé est perdue.

**Coût.** Le correctif est une colonne dans `research::tree::TABLE` (217 lignes) — donc le dossier d'un
autre agent, et un contenu que le port a explicitement décidé de ne pas garder.
