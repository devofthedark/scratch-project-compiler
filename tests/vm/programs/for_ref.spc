// expect: scores = 2|4|6, names = a!|b!, hp = 9|4, moved = 1|1, grid = 0-5-0-5-, rows = 2|3, bags = 11:3-12:1-, slots = 9 9 9-9-, swapped = 9|8, given = 7|7, first = 1, states = on|on, picked = 10|2|3, broke = 0|2|3, both = 0|10
struct Point { num x; num y; }
struct Enemy { str name; num hp; Point pos; }
struct Bag { num gold; num[] slots; }
struct Slot { str key; num count; }
struct Box { Slot[] slots; }
enum Light { off, on_now }
let list = [1, 2, 3];
let words = ["a", "b"];
let enemies = [Enemy("Ann", 10, Point(0, 0)), Enemy("Bo", 5, Point(0, 0))];
let board = [[1, 1], [1, 1]];
let all = [Bag(1, [1, 2]), Bag(2, [])];
let scores = "";
let names = "";
let hp = "";
let moved = "";
let grid = "";
let rows = "";
let bags = "";
let slots = "";
let swapped = "";
let given = "";
let first = 0;
let states = "";
let picked = "";
let broke = "";
let both = "";

fn hurt(ref Enemy enemy, num damage) { enemy.hp -= damage; }
fn swap(ref num a, ref num b) { let old = a; a = b; b = old; }
fn set_to(ref num value, num to) { value = to; }
fn all_to(num[] values, num to) { for (ref value in values) { set_to(value, to); } }
fn fill_up(ref Bag bag) { bag.gold += 5; add(bag.slots, 0); }

on started {
    for (ref score in list) { score *= 2; }
    scores = join(list, "|");
    for (ref word in words) { word += "!"; }
    names = join(words, "|");
    for (ref enemy in enemies) {
        hurt(enemy, 1);
        enemy.pos.x = 1;
        if (enemy.name == "Ann" && enemy.pos == Point(1, 0)) { first = enemy.pos.x; }
    }
    hp = join(enemies.hp, "|");
    moved = str(enemies[0].pos.x) + "|" + str(enemies[1].pos.x);
    for (let y, ref row in board) {
        for (let x, ref cell in row) { cell = x == 1 ? 5 : 0; }
    }
    for (let row in board) { for (let cell in row) { grid += str(cell) + "-"; } }
    for (let i, ref row in board) { if (i == 1) { add(row, 8); row[0] = 1; } }
    rows = str(length(board[0])) + "|" + str(length(board[1]));
    for (ref bag in all) {
        bag.gold += 5;
        fill_up(bag);
        for (ref slot in bag.slots) { slot = 9; }
        slots += join(bag.slots, " ") + "-";
    }
    for (let bag in all) { bags += str(bag.gold) + ":" + str(length(bag.slots)) + "-"; }
    let pair = [8, 9];
    for (let i, ref a in pair) { if (i == 0) { swap(a, pair[1]); } }
    swapped = join(pair, "|");
    all_to(pair, 7);
    given = join(pair, "|");
    let lights = [Light.off, Light.off];
    for (ref light in lights) { light = Light.on_now; }
    states = lights[0] == Light.on_now && lights[1] == Light.on_now ? "on|on" : "off";
    let own = [1, 2, 3];
    let k = 0;
    for (ref one in own) { one = 10; break; }
    picked = join(own, "|");
    for (ref one in own) { if (one != 10) { continue; } one = 0; }
    broke = join(own, "|");
    let boxes = [Box([Slot("a", 1), Slot("b", 2)])];
    for (ref box in boxes) {
        for (ref slot in box.slots) { if (slot.key == "a") { slot.count = 0; } else { slot.count *= 5; } }
    }
    both = str(boxes[0].slots[0].count) + "|" + str(boxes[0].slots[1].count);
}
