use crate::legend::Legend;
use crate::card::Card;
use crate::battlefield::Battlefield;
use crate::rune::Rune;

pub struct Deck {
    pub legend: Legend,
    pub chosen_champion: Card,
    pub battlefield: Battlefield,
    pub rune_deck: Vec<Rune>,
    pub main_deck: Vec<Card>,

}