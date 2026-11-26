//! `GraveManagerView` : la copie **en lecture seule** que le client garde des
//! tombes d'une colonie.
//!
//! Référence Java : `core/colony/GraveManagerView.java` (99 lignes), remplie par
//! `ColonyView.java:379-382` — le serveur écrit son gestionnaire dans un
//! compound et l'envoie, le client le relit ici.
//!
//! **Une classe qui ne fait qu'une chose, et huit fois rien.** `read` (`:32-47`)
//! est la seule méthode qui écrit quelque chose : les huit autres répondent la
//! valeur neutre de leur signature et **ne touchent pas la carte** (`:49-98`).
//! C'est ce qui rend la vue sûre : un client qui appellerait `reserveGrave` ne
//! réserve rien, et un paquet de vue ne peut pas réécrire une tombe.
//!
//! **Le port n'écrit pas un second lecteur.** `GraveManager.read`
//! (`GraveManager.java:70-82`) et `GraveManagerView.read` (`:32-47`) sont le même
//! texte : deux clés obligatoires, une position, un booléen, et un enregistrement
//! incomplet est **ignoré** sans un mot. Le port réutilise donc
//! `crate::manager_05::graves::Graves` pour la lecture et transporte le résultat
//! dans une carte immuable — là où Java recopie le `for`, le port ne recopie que
//! la donnée. Un test compare les deux faces sur le même compound.
//!
//! **Ce qui n'est pas ici** : `getGraves` rend une `Map` que
//! `GraveyardManagementModule.serializeToView` lit (`:136`), et c'est cette
//! lecture-là que `crate::graves::module::GraveyardModule::view` prend en
//! paramètre. La vue ne connaît ni module ni bâtiment.

use std::collections::BTreeMap;

use mod_api::Compound;

use crate::manager_05::graves::{Graves, KEY_GRAVE, KEY_POS, KEY_RESERVED};

use super::module::Pos;
use super::nbt;

/// La classe Java.
pub const JAVA: &str = "GraveManagerView";
/// Ce que la vue remplace : la classe serveur dont elle copie la seule lecture.
pub const COPIES: &str = "GraveManager";

/// Les tombes telles qu'un client les connaît : `pos → réservée`, rien de plus.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : une carte immuable, comme le `ImmutableMap` de Java (`:24`)
pub struct GraveView {
    graves: BTreeMap<Pos, bool>,
}

impl GraveView {
    /// La vue d'une colonie dont la liste est vide — l'état d'un client qui
    /// n'a encore rien reçu.
    pub fn new() -> GraveView {
        GraveView::default()
    }

    /// `read` (`:32-47`) : le même compound que le serveur écrit sous
    /// `graveManager` (`Colony.java:945-946`).
    ///
    /// Une entrée sans `pos` **ou** sans `reserved` est ignorée (`:40-43`) : ce
    /// n'est pas une tombe avec une valeur par défaut, c'est une entrée absente.
    /// [`Graves::read`] applique déjà cette règle, donc la vue la tient de lui.
    pub fn read(data: &Compound) -> GraveView {
        let mut server = Graves::new();
        server.read(data);
        let mut graves = BTreeMap::new();
        for at in server.positions() {
            if let Some(reserved) = server.is_reserved(at) {
                graves.insert(at, reserved);
            }
        }
        GraveView { graves }
    }

    /// `getGraves` (`:82-87`), en lecture seule : Java rend son `ImmutableMap`,
    /// le port une référence partagée.
    pub fn graves(&self) -> &BTreeMap<Pos, bool> {
        &self.graves
    }

    /// Le nombre de tombes que le client connaît.
    pub fn len(&self) -> usize {
        self.graves.len()
    }

    pub fn is_empty(&self) -> bool {
        self.graves.is_empty()
    }

    /// L'état d'une tombe, `None` quand le client ne la connaît pas.
    pub fn is_reserved(&self, at: Pos) -> Option<bool> {
        self.graves.get(&at).copied()
    }

    /// `write` (`:49-52`) : **vide**. La vue ne produit jamais de sauvegarde.
    pub fn write(&self, _data: &mut Compound) {}

    /// `onColonyTick` (`:54-57`) : **vide**. Aucune tombe ne pourrit côté client.
    pub fn tick(&mut self) {}

    /// `reserveGrave` (`:59-63`) : `false`, et la carte ne bouge pas.
    pub fn reserve(&mut self, _at: Pos) -> bool {
        false
    }

    /// `unReserveGrave` (`:65-68`) : rien.
    pub fn unreserve(&mut self, _at: Pos) {}

    /// `reserveNextFreeGrave` (`:70-74`) : `null`.
    pub fn reserve_next_free(&mut self) -> Option<Pos> {
        None
    }

    /// `createCitizenGrave` (`:76-80`) : `null` — un client ne pose aucun tombeau.
    pub fn create_citizen_grave(&mut self) -> Option<Pos> {
        None
    }

    /// `addNewGrave` (`:89-93`) : `false`.
    pub fn add(&mut self, _at: Pos) -> bool {
        false
    }

    /// `removeGrave` (`:95-98`) : rien.
    pub fn remove(&mut self, _at: Pos) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager_05::graves::Graves;
    use mod_api::Tag;

    #[test]
    fn la_vue_lit_exactement_ce_que_le_serveur_ecrit() {
        let mut server = Graves::new();
        let _ = server.add([1, 70, 1], true);
        let _ = server.add([2, 70, 2], true);
        assert!(server.reserve([2, 70, 2]).is_ok());
        let mut compound = Compound::new();
        server.write(&mut compound);

        let view = GraveView::read(&compound);
        assert_eq!(view.len(), 2);
        assert_eq!(view.is_reserved([1, 70, 1]), Some(false));
        assert_eq!(view.is_reserved([2, 70, 2]), Some(true));
        assert_eq!(view.is_reserved([3, 70, 3]), None);
        // Les deux faces du même compound disent la même chose.
        let mut reread = Graves::new();
        reread.read(&compound);
        assert_eq!(reread.positions(), view.graves().keys().copied().collect::<Vec<_>>());
    }

    #[test]
    fn une_entree_incomplete_est_ignoree_sans_un_mot() {
        let data = Compound::from([(
            KEY_GRAVE.into(),
            Tag::List(vec![
                Tag::Compound(Compound::from([(KEY_POS.into(), nbt::position([1, 64, 1]))])),
                Tag::Compound(Compound::from([(
                    KEY_RESERVED.into(),
                    Tag::Byte(1),
                )])),
                Tag::String("pas un compound".into()),
            ]),
        )]);
        let view = GraveView::read(&data);
        assert!(
            view.is_empty(),
            "GraveManagerView.java:40-43 exige pos ET reserved"
        );
        assert_eq!(GraveView::new().len(), 0);
    }

    #[test]
    fn les_huit_mutateurs_ne_touchent_a_rien() {
        let mut server = Graves::new();
        let _ = server.add([1, 70, 1], true);
        let mut compound = Compound::new();
        server.write(&mut compound);
        let mut view = GraveView::read(&compound);
        let before = view.clone();

        assert!(!view.reserve([1, 70, 1]), ":60-63");
        view.unreserve([1, 70, 1]); // :65-68
        assert_eq!(view.reserve_next_free(), None, ":70-74");
        assert_eq!(view.create_citizen_grave(), None, ":76-80");
        assert!(!view.add([2, 70, 2]), ":89-93");
        view.remove([1, 70, 1]); // :95-98
        view.tick(); // :54-57
        let mut other = Compound::new();
        view.write(&mut other); // :49-52
        assert!(other.is_empty(), "la vue n'écrit rien");

        assert_eq!(view, before, "aucun des huit n'a changé la carte");
    }

    #[test]
    fn la_vue_ne_copie_que_la_lecture_du_serveur() {
        assert_eq!(JAVA, "GraveManagerView");
        assert_eq!(COPIES, "GraveManager");
        // Les trois clés sont celles de `manager_05::graves`, pas des copies.
        assert_eq!(KEY_GRAVE, "graves", "NbtTagConstants.java:29");
        assert_eq!(KEY_POS, "pos", "NbtTagConstants.java:51");
        assert_eq!(KEY_RESERVED, "reserved", "NbtTagConstants.java:95");
        assert_eq!(GraveView::read(&Compound::new()), GraveView::new());
    }
}
