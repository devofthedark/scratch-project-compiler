// The functions for lists that sum up, cut, fill, mix or join them.
// expect: total = 16, lowest = -3, highest = 10, nothing = 0/, all = 1 2 3 1 2 3 4 5, twice = 1 2 1 2, row = 1 2 9 8, kinds = won menu, zeros = 0 0 0, copies = Dot(1) Dot(1), from_item = 5 5, no_items = 0, backwards = 3 2 1, backwards_even = d c b a, backwards_dots = Dot(2) Dot(1), empties = true false true false true true false, first_two = 1 2, rest = 3 4, middle = 2 3, outside = 1 2|, sliced_kinds = playing won, own_list = 4, kept = 1 2 3 4, one_line = 7, same_items = true, was_mixed = true, mixed_pairs = true, calls = 2 b, grown = 100
struct Dot { num x; }
struct Pair { num n; num square; }
struct Bag { num[] items; }
enum State { menu, playing, won }
let total = 0; let lowest = 0; let highest = 0; let nothing = ""; let all = ""; let twice = ""; let row = ""; let kinds = "";
let zeros = ""; let copies = ""; let from_item = ""; let no_items = 1; let backwards = ""; let backwards_even = "";
let backwards_dots = ""; let empties = ""; let first_two = ""; let rest = ""; let middle = ""; let outside = "";
let sliced_kinds = ""; let own_list = 0; let kept = ""; let one_line = 0; let same_items = false; let was_mixed = false;
let mixed_pairs = true; let calls = ""; let grown = 0;
num[] scores = [5, -3, 10, 4];
num[] empty = [];
num[] numbers = [1, 2, 3, 4];
num[][] board = [[1, 2], [9, 8]];
num[][] no_rows = [];
Bag[] bags = [Bag([])];

fn middle_of<T>(T[] list) -> T {
    let part = slice(list, 1, 2);
    return part[0];
}
fn grow(num[] list, num size) { if (length(list) < size) { add_all(list, list); grow(list, size); } }

on started {
    total = sum(scores);
    lowest = min(scores);
    highest = max(scores);
    nothing = str(sum(empty)) + "/" + str(max(empty));

    let list = [1, 2, 3];
    add_all(list, [1, 2, 3]);
    list.add_all(slice([4, 5, 6], 0, 2));
    all = join(list, " ");
    let own = [1, 2];
    add_all(own, own);
    twice = join(own, " ");
    let cells = board[0];
    add_all(cells, board[1]);
    row = join(cells, " ");
    let states = [State.won];
    add_all(states, [State.menu]);
    kinds = join(states, " ");

    let filled = [1, 2, 3, 4, 5];
    fill(filled, 0, 3);
    zeros = join(filled, " ");
    Dot[] dots = [];
    dots.fill(Dot(1), 2);
    copies = join(dots, " ");
    let fives = [5, 6];
    fill(fives, fives[0], 2);
    from_item = join(fives, " ");
    fill(fives, 1, 0);
    no_items = length(fives);

    let three = [1, 2, 3];
    reverse(three);
    backwards = join(three, " ");
    let letters = ["a", "b", "c", "d"];
    letters.reverse();
    backwards_even = join(letters, " ");
    let two = [Dot(1), Dot(2)];
    reverse(two);
    reverse(empty);
    backwards_dots = join(two, " ");

    empties = str(is_empty(empty)) + " " + str(scores.is_empty()) + " " + str(is_empty(no_rows)) + " " + str(is_empty(board))
        + " " + str(is_empty(bags[0].items)) + " " + str(is_empty(split("", "")));
    if (is_empty(bags)) { empties += " true"; } else { empties += " false"; }

    let part = slice(numbers, 0, 2);
    first_two = join(part, " ");
    add(part, 9);
    rest = join(slice(numbers, 2), " ");
    middle = join(numbers.slice(1, 3), " ");
    outside = join(slice(numbers, -5, 2), " ") + "|" + join(slice(numbers, 3, 1), " ");
    sliced_kinds = join(slice([State.menu, State.playing, State.won], 1), " ");
    own_list = length(numbers);
    kept = join(numbers, " ");
    for (let n in slice(numbers, 2)) { one_line += n; }

    num[] deck = [];
    Pair[] pairs = [];
    for (let i = 0; i < 60; i++) { add(deck, i); add(pairs, Pair(i, i * i)); }
    shuffle(deck);
    for (let i = 0; i < 60; i++) { if (deck[i] != i) { was_mixed = true; } }
    sort(deck);
    same_items = length(deck) == 60;
    for (let i = 0; i < 60; i++) { if (deck[i] != i) { same_items = false; } }
    pairs.shuffle();
    for (let pair in pairs) { if (pair.square != pair.n * pair.n) { mixed_pairs = false; } }
    if (sum(pairs.n) != 1770) { mixed_pairs = false; }

    calls = str(middle_of(numbers)) + " " + middle_of(["a", "b"]);
    num[] many = [1];
    grow(many, 100);
    grown = length(slice(many, 0, 100));
}
