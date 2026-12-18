use crate::blackjack::{hand::Hand, rack::Rack};

#[derive(Clone)]
pub struct Ai {
    hand: Hand,
    rem: [u8; 10],
}

impl Ai {
    pub fn new() -> Self {
        Self {
            hand: Hand::new(),
            rem: [4, 4, 4, 4, 4, 4, 4, 4, 4, 16],
        }
    }

    pub fn hand(&self) -> &Hand {
        &self.hand
    }

    pub fn new_hand(&mut self) {
        self.hand = Hand::new();
    }

    pub fn show(&mut self, card: u8) {
        if self.rem[usize::from(card) - 1] == 0 {
            self.rem = [4, 4, 4, 4, 4, 4, 4, 4, 4, 16]
        }

        self.rem[usize::from(card) - 1] -= 1;
    }

    pub fn hit(&mut self, rack: &mut Rack) {
        let new_card = self.hand.hit(rack);
        self.show(new_card)
    }

    pub fn should_hit(&self) -> bool {
        let mut survive_total = 0;
        let mut bust_total = 0;

        for (dig, &count) in self.rem.iter().enumerate() {
            let pos_score = self.hand.best_score_if(dig as u8);
            if pos_score > 21 {
                bust_total += count;
            } else {
                survive_total += count;
            }
        }

        survive_total >= bust_total
    }
}
