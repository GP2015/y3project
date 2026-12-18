use arrayvec::ArrayVec;
use common::seg;

use crate::blackjack::rack::Rack;

fn card_pat(card: u8) -> u8 {
    match card {
        1 => seg::A,
        2..=9 => seg::DIG[card as usize],
        10 => seg::T,
        _ => unreachable!(),
    }
}

#[derive(Clone)]
pub struct Hand {
    cards: ArrayVec<u8, 32>,
}

impl Hand {
    pub fn new() -> Self {
        Self {
            cards: ArrayVec::new(),
        }
    }

    pub fn hit(&mut self, rack: &mut Rack) -> u8 {
        let new_card = rack.pull();
        self.cards.push(new_card);
        new_card
    }

    pub fn best_score_if(&self, next_card: u8) -> u8 {
        let min = next_card + self.cards.iter().sum::<u8>();

        if (self.cards.contains(&1) || next_card == 1) && min + 10 <= 21 {
            min + 10
        } else {
            min
        }
    }

    pub fn best_score(&self) -> u8 {
        let min = self.cards.iter().sum();

        if self.cards.contains(&1) && min + 10 <= 21 {
            min + 10
        } else {
            min
        }
    }

    pub fn render(&self) {
        seg::clear();

        let cards_as_pats: ArrayVec<_, 32> =
            self.cards.iter().map(|&card| card_pat(card)).collect();

        let hand_len = self.cards.len();

        if hand_len > 8 {
            seg::write_multiple::<0>(&cards_as_pats[hand_len - 8..]);
        } else {
            seg::write_multiple::<0>(&cards_as_pats);
        }
    }
}
