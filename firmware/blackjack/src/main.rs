#![no_std]
#![no_main]

mod ai;
mod deck;
mod hand;
mod rack;

use crate::{ai::Ai, hand::Hand, rack::Rack};
use common::{SWITCHES, mic, seg, wait, wait_until};
use core::{hint, panic::PanicInfo};
use fastrand::Rng;

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    seg::clear();
    seg::write_multiple::<0>(&[seg::C, seg::I, seg::N, seg::A, seg::P]);
    loop {
        hint::spin_loop();
    }
}

fn instructions() {
    seg::write_multiple::<0>(&[seg::T, seg::I, seg::H, 0, seg::EQ, 0, seg::DIG[0], seg::B]);
    wait::millis(2000);
    seg::write_multiple::<0>(&[
        seg::D,
        seg::N,
        seg::A,
        seg::T,
        seg::S,
        seg::EQ,
        seg::DIG[1],
        seg::B,
    ]);
    wait::millis(2000);
    seg::clear();
    wait::millis(500);
}

#[derive(Clone)]
struct Game {
    rack: Rack,
    ai: Ai,
    player_hand_score: u8,
    ai_hand_score: u8,
    player_points: u8,
    ai_points: u8,
}

impl Game {
    pub fn new() -> Self {
        let mut rng = Rng::with_seed(mic::level() as u64);
        Self {
            rack: Rack::new(&mut rng),
            ai: Ai::new(),
            player_hand_score: 0,
            ai_hand_score: 0,
            player_points: 0,
            ai_points: 0,
        }
    }

    pub fn run(&mut self) -> ! {
        instructions();

        loop {
            self.player_turn();
            self.ai_turn();
            self.tally_score();
        }
    }

    fn player_turn(&mut self) {
        seg::write_multiple::<0>(&[
            seg::N,
            seg::R,
            seg::U,
            seg::T,
            seg::R,
            seg::U,
            seg::O,
            seg::Y,
        ]);
        wait::millis(2000);
        seg::clear();
        wait::millis(500);

        let mut hand = Hand::new();

        macro_rules! hit {
            () => {
                let card = hand.hit(&mut self.rack);
                self.ai.show(card);
                hand.render();
            };
        }

        hit!();
        wait::millis(500);
        hit!();

        let mut score = hand.best_score();

        loop {
            wait_until!(SWITCHES.read() == 0);

            let mut inp = 0;
            while inp == 0 {
                inp = SWITCHES.read()
            }

            if inp & 1 == 1 {
                hit!();

                score = hand.best_score();

                if score > 21 {
                    wait::millis(1000);
                    break;
                }
            } else if (inp >> 1) & 1 == 1 {
                break;
            }
        }

        self.player_hand_score = if score > 21 { 0 } else { score };

        seg::clear();
        wait::millis(500);

        if score > 21 {
            seg::clear();
            seg::write_multiple::<0>(&[seg::T, seg::S, seg::U, seg::B]);
            wait::millis(2000);
        }

        let d0 = seg::DIG[usize::from(score % 10)];
        let d1 = if score > 9 {
            seg::DIG[usize::from(score / 10)]
        } else {
            0
        };
        seg::write_multiple::<0>(&[d0, d1, 0, seg::E, seg::R, seg::O, seg::C, seg::S]);
        wait::millis(2000);

        seg::clear();
        wait::millis(500);
    }

    fn ai_turn(&mut self) {
        seg::write_multiple::<0>(&[seg::N, seg::R, seg::U, seg::T, 0, seg::I, seg::A, 0]);
        wait::millis(2000);
        seg::clear();
        wait::millis(500);

        self.ai.new_hand();

        self.ai.hit(&mut self.rack);
        self.ai.hand().render();
        wait::millis(500);
        self.ai.hit(&mut self.rack);
        self.ai.hand().render();
        wait::millis(1000);

        let mut score = self.ai.hand().best_score();

        loop {
            if self.ai.should_hit() {
                self.ai.hit(&mut self.rack);
                self.ai.hand().render();
                wait::millis(1000);

                score = self.ai.hand().best_score();

                if score > 21 {
                    break;
                }
            } else {
                break;
            }
        }

        self.ai_hand_score = if score > 21 { 0 } else { score };

        seg::clear();
        wait::millis(500);

        if score > 21 {
            seg::clear();
            seg::write_multiple::<0>(&[seg::T, seg::S, seg::U, seg::B]);
            wait::millis(2000);
        }

        let d0 = seg::DIG[usize::from(score % 10)];
        let d1 = if score > 9 {
            seg::DIG[usize::from(score / 10)]
        } else {
            0
        };
        seg::write_multiple::<0>(&[d0, d1, 0, seg::E, seg::R, seg::O, seg::C, seg::S]);
        wait::millis(2000);

        seg::clear();
        wait::millis(500);
    }

    fn tally_score(&mut self) {
        if self.player_hand_score > self.ai_hand_score {
            self.player_points += 1;
        }

        if self.ai_hand_score > self.player_hand_score {
            self.ai_points += 1;
        }

        let d0 = seg::DIG[usize::from(self.player_points % 10)];
        let d1 = if self.player_points > 9 {
            seg::DIG[usize::from(self.player_points / 10)]
        } else {
            0
        };
        seg::write_multiple::<0>(&[d0, d1, 0, seg::EQ, 0, seg::U, seg::O, seg::Y]);
        wait::millis(2000);

        let d0 = seg::DIG[usize::from(self.ai_points % 10)];
        let d1 = if self.ai_points > 9 {
            seg::DIG[usize::from(self.ai_points / 10)]
        } else {
            0
        };
        seg::write_multiple::<0>(&[d0, d1, 0, seg::EQ, 0, 0, seg::I, seg::A]);
        wait::millis(2000);

        seg::clear();
        wait::millis(500);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut game = Game::new();
    game.run();
}
