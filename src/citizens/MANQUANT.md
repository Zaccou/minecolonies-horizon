# Ce qui manque au module `citizens`, et ce que je voulais faire

Périmètre de cet audit : fidélité de `src/citizens` au Java, pas ajout de fonctionnalité. Rien de ce
qui suit n'est du code fictif : les `.rs` ne contiennent aucun appel inventé. Ce fichier liste les
endroits où **une règle du module attend une valeur qu'aucun producteur ne fournit encore**, et les
deux trous de règle que l'audit a trouvés et laissés (avec leur raison).

Le détail du bonheur (coût du NBT, tirages aléatoires, pile d'objets, traductions, hôpital) est dans
`happiness/MANQUANT.md`, qui reste valable.

---

## 1. `Advance::colony_active` — la règle existe, l'état non

Ajouté par l'audit (divergence D1) : `CitizenData.java:1164-1171` place tout le corps de
`decreaseSaturation` sous `if (colony != null && colony.isActive())`. Un citoyen d'une colonie
`INACTIVE` ne brûle pas de saturation et garde `justAte`.

Le module sait maintenant l'appliquer (`needs.rs::decrease`), mais **personne ne peut calculer le
booléen** : `crate::colony::Colony` n'a aucun état de cycle de vie. Java le tient dans
`colonyStateMachine.getState() != INACTIVE` (`Colony.java:1903-1906`), alimenté par `updateState()`
(`:419-430`) qui rend `INACTIVE` quand le monde est absent ou quand plus aucun joueur n'est proche.

Ce que je voulais écrire : `Colony::is_active(&self) -> bool` et, dans le hook de tick, un
`Advance { colony_active: colony.is_active(), .. }`. Le champ et sa règle sont testés ; c'est la
**source** qui manque, et elle vit dans `crate::colony` — hors de mon dossier.

`happiness::disease::Gate::colony_active` a exactement le même trou, et le même producteur manquant
(`CitizenDiseaseHandler.java:142`).

---

## 2. `Threat` — le hook de dégâts existe, son événement typé est introuvable ici

Ajouté par l'audit (divergence D3) : `EntityCitizen.java:1440-1465` ne pousse `FLEE` que pour un
attaquant **vivant** et un citoyen **non garde**. Le module prend donc un `Threat`, et refuse le
reste par `NoFlee`.

Le hook qui porterait l'information existe côté SDK :
`crates/horizon-mod-vocab/src/hooks/living_damage_pre.rs` (NeoForge `LivingDamageEvent.Pre`), et sa
documentation dit qu'il nomme `source` et, pour `living_knockback`, l'id de l'attaquant. En revanche
je n'ai **pas trouvé** dans `.horizon/sdk/api/crates/horizon-mod-api/` l'événement typé correspondant
(le dossier `generated/` de ce snapshot ne contient que des fixtures). Je ne peux donc pas affirmer
quel champ porte « l'attaquant est une entité vivante ».

Ce que je voulais écrire : dans un hook `living_damage_pre`, `Threat::Living` si l'attaquant est une
entité du monde, `Threat::Environmental` sinon (source de type chute / feu / cactus). Tant que le
champ n'est pas confirmé, le module ne le devine pas : il reçoit la réponse en paramètre.

Note de méthode : `entity_mobs/GAP_RAIDS.md:384` retient déjà `living_damage_pre` pour intercepter
les dégâts subis, donc la couture est identifiée ailleurs dans le port ; c'est bien le **contrat de
l'événement** qui reste à vérifier, pas l'existence du hook.

---

## 3. `Needs::heal_amount` plafonne sur une constante

`EntityCitizen.java:891` compare à `getMaxHealth()`, l'attribut de l'entité. Le port n'a pas de
système d'attributs et utilise `MAX_HEALTH` (`CitizenData.java:83`, `20.0F`). L'écart n'apparaît que
si un modificateur d'attribut est posé sur le citoyen ; il est nommé dans `needs.rs` et laissé tel
quel.

Ce que je voulais écrire : `Advance::max_health: f32` alimenté par `entity.max_health(&host)`. Je ne
l'ai pas fait parce qu'aucune primitive d'attribut n'est utilisée ailleurs dans le port : ajouter un
champ sans producteur aurait été le second trou de cette liste, pas une correction.

---

## 4. Ce que l'audit n'a **pas** corrigé, volontairement

- **`isFull()` avant `assignTo`** (`WorkerBuildingModule.java:101` puis `:112`) : le port doit nommer
  le module avant de pouvoir demander s'il est plein, et le nom du module **est** `(hut, job)`. Le
  compromis est écrit dans le doc de `Posting::assign` et listé en §5 du rapport d'audit. Le corriger
  demanderait de changer la signature pour recevoir le module, ce qui appartient à `crate::jobs`.
- **`setVisibleStatus` contre `setVisibleStatusIfNone`** : le port n'a pas de magasin d'icônes ; il
  rend l'icône demandée et laisse l'appelant décider, comme le dit `state.rs`.
