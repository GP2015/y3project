pub const DECK: [u8; 52] = {
    let suit = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 10, 10];

    let mut deck = [0; _];
    let mut idx = 0;

    while idx < 52 {
        deck[idx] = suit[idx / 4];
        idx += 1;
    }

    deck
};
