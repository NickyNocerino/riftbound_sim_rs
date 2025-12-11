pub struct Player{
    pub deck: Vec<Card>,
    pub rune_deck: Vec<Rune>,
    pub trash: Vec<Card>,
    pub base: Vec<Card>,
    pub face_down_zone: Vec<Card>,
    pub hand: Vec<Card>,
    pub points: u8,
}