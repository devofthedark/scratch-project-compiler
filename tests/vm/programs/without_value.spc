// expect: total = 0, name = , is_done = false, state = idle, x = 0, y = 7, count = 2, rows = 1, items = 0, rounds = 3, slots = 1, start = 5, in_t = 0|idle|, bags = 1
enum State { idle, running }
struct Point { num x; num y = 7; }
struct Player { str name; Point pos; State state; bool alive = true; }
struct Bag { num gold; num[] slots; Point at; num start = 5; }

num total;
str name;
bool is_done;
State state;
Point pos;
num[] list;
num[][] grid;
Bag shared;
Bag[] all_bags;
let x = -1;
let y = -1;
let count = 0;
let rows = 0;
let items = -1;
let rounds = 0;
let slots = 0;
let start = 0;
let in_t = "";
let bags = 0;

fn empty<T>(T like) -> str {
    T value;
    return str(value);
}

on started {
    x = pos.x;
    y = pos.y;
    add(list, 4);
    add(list, 5);
    count = length(list);
    add(grid, [1]);
    rows = length(grid);
    Player player;
    if (player.alive && player.state == State.idle && player.pos.y == 7) { items = length(shared.slots); }
    for (let i in 0..3) {
        num sum;
        num[] own;
        sum += 1;
        add(own, i);
        if (sum == 1 && length(own) == 1) { rounds++; }
    }
    Bag bag;
    add(bag.slots, 3);
    slots = length(bag.slots);
    start = bag.start + bag.gold + bag.at.x;
    in_t = empty(3) + "|" + empty(State.running) + "|" + empty("a");
    add(all_bags, bag);
    bags = length(all_bags);
}
