use crate::card::{CardType, Domain, Rarity, Tag};
pub struct Card {
    pub domains: Vec<Domain>,
    pub card_type: CardType,
    pub tags: Vec<Tag>,
    pub rarity: Rarity,
    pub abilities: Vec<String>,
    pub artist: String,
    pub set: String,
}