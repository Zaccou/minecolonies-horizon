//! La decision que rend un metier : l'etat suivant, la raison, et pour ceux qui commandent
//! des effets au passage, la liste de ces effets.
//!
//! Neuf metiers portaient chacun leur copie de ce type — memes champs, memes methodes, seules
//! les enumerations d'etat et de refus changeaient. Une definition generique, un alias par
//! module, et les sites d'appel restent identiques.

/// Aller dans un etat, rester, ou refuser — la forme que rend une passe de metier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision<S, R> {
    /// L'etat rendu ; `None` pour « reste dans l'etat courant », comme le `null` de Java.
    pub next: Option<S>,
    /// Pourquoi elle s'est arretee, quand elle s'est arretee.
    pub refusal: Option<R>,
}

impl<S, R> Default for Decision<S, R> {
    fn default() -> Self {
        Self { next: None, refusal: None }
    }
}

impl<S, R> Decision<S, R> {
    /// Aller dans `state`.
    pub fn go(state: S) -> Self {
        Self { next: Some(state), refusal: None }
    }

    /// `return getState()` : aucun changement d'etat, aucune plainte.
    pub fn stay() -> Self {
        Self::default()
    }

    /// `return getState()` avec la raison enregistree.
    pub fn refuse(refusal: R) -> Self {
        Self { next: None, refusal: Some(refusal) }
    }

    /// Aller dans `state` et dire pourquoi.
    pub fn go_after(state: S, refusal: R) -> Self {
        Self { next: Some(state), refusal: Some(refusal) }
    }

    /// Ajouter une raison a une decision qui n'en a pas : Java montre la premiere branche
    /// qui echoue, pas la derniere.
    pub fn because(mut self, refusal: R) -> Self {
        if self.refusal.is_none() {
            self.refusal = Some(refusal);
        }
        self
    }
}

/// La meme decision, avec les effets que l'appelant doit appliquer, dans l'ordre du Java.
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionWithEffects<S, R, E> {
    pub next: Option<S>,
    pub refusal: Option<R>,
    pub effects: Vec<E>,
}

impl<S, R, E> Default for DecisionWithEffects<S, R, E> {
    fn default() -> Self {
        Self { next: None, refusal: None, effects: Vec::new() }
    }
}

impl<S, R, E> DecisionWithEffects<S, R, E> {
    pub fn go(state: S) -> Self {
        Self { next: Some(state), refusal: None, effects: Vec::new() }
    }

    pub fn stay() -> Self {
        Self::default()
    }

    pub fn refuse(refusal: R) -> Self {
        Self { next: None, refusal: Some(refusal), effects: Vec::new() }
    }

    /// Aller dans `state` en gardant le refus et les effets deja enregistres.
    pub fn going(mut self, state: S) -> Self {
        self.next = Some(state);
        self
    }

    pub fn because(mut self, refusal: R) -> Self {
        if self.refusal.is_none() {
            self.refusal = Some(refusal);
        }
        self
    }

    /// Ajouter un ordre pour l'appelant.
    pub fn effect(mut self, effect: E) -> Self {
        self.effects.push(effect);
        self
    }
}
