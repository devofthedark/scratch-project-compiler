// The functions that take a list of any type.
// expect: bat = bat 10, left = 1, last = 3, state = won, joined = 1; 2, states = menu/playing, enemies_text = Dot(5), nothing = , literal = 7-8, words = a_b, cells = 1 2, only = 5, chosen = true, empty_pop = [], total = 6, from_stage = 9, cat.taken = 8
struct Enemy { str name; num hp; }
struct Dot { num x; }
enum State { menu, playing, won }
Enemy[] enemies = [Enemy("rat", 5), Enemy("bat", 10)];
State[] history = [State.menu, State.playing, State.won];
num[] scores = [1, 2, 3];
num[] shared = [7, 8, 9];
num[] stack = [1, 2, 3];
str[] empty = [];
num[][] board = [[1, 2], [3]];
let bat = "";
let left = 0;
let last = 0;
let state = "";
let joined = "";
let states = "";
let enemies_text = "";
let nothing = "?";
let literal = "";
let words = "";
let cells = "";
let only = 0;
let chosen = true;
let empty_pop = "";
let total = 0;
let from_stage = 0;

fn take_shared() -> num {
    return pop(shared);
}

fn sum_of_stack() -> num {
    if (length(stack) == 0) { return 0; }
    let top = stack.pop();
    return top + sum_of_stack();
}

on started {
    let enemy = pop(enemies);
    bat = enemy.name + " " + str(enemy.hp);
    left = length(enemies);
    last = scores.pop();
    state = str(pop(history));
    joined = join(scores, "; ");
    states = history.join("/");
    enemies_text = join([Dot(5)], ", ");
    nothing = join(empty, ",");
    literal = join([7, 8], "-");
    words = join(split("a b", " "), "_");
    cells = join(board[0], " ");
    only = random_item(enemies).hp;
    repeat (20) {
        if (!contains(scores, random_item(scores))) { chosen = false; }
    }
    empty_pop = "[" + pop(empty) + "]";
    total = sum_of_stack();
    from_stage = take_shared();
    send("next");
}
//// sprite cat
let taken = 0;
on received("next") { taken = take_shared(); }
