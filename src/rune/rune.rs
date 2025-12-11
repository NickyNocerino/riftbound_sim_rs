use crate::card::{Domain, Rarity};

pub struct Rune{
    pub domain: Domain,
    pub rarity: Rarity,
    pub ready: bool,
}