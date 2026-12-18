use crate::blackjack::deck;
use fastrand::Rng;

#[derive(Clone)]
pub struct Rack {
    cards: [u8; 52],
    idx: usize,
}

impl Rack {
    pub fn new(rng: &mut Rng) -> Self {
        let mut cards = deck::DECK;
        rng.shuffle(cards.as_mut_slice());
        Self { cards, idx: 0 }
    }

    pub fn peek(&self) -> u8 {
        self.cards[self.idx]
    }

    pub fn pull(&mut self) -> u8 {
        let card = self.cards[self.idx];
        self.idx = (self.idx + 1) % 52;
        card
    }
}
