//! Entites de raid de MineColonies (poste 1 de `GAP_CODE.md`).
//!
//! T1 : les 38 constantes de `RaiderConstants` et la couche arithmetique qui en
//! tire les PV, l'armure, les degats, la portee de poursuite et la vitesse.
//! T2 : les 36 types de raider et leur equipement (`types`, `equipment`).
//! T3 : faire apparaitre un raider (`spawn`), et l'etat qu'il garde (`state`).
//! T4 : le tick, les degats, le despawn, la mort, l'enregistrement (`life`, `damage`).
//! Les tranches T5-T9 (combat, marche, camps, mercenaire) viendront dans les modules
//! voisins, pas ici.

pub mod constants;
pub mod damage;
pub mod e2e;
pub mod equipment;
pub mod life;
pub mod spawn;
pub mod stats;
pub mod state;
pub mod types;

#[cfg(test)]
mod tests;
