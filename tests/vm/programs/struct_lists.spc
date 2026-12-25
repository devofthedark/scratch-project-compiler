// Lists inside structs. Copies are independent, and everything is read before anything changes.
// expect: start = rope|map 5, added = rope|map|key 3, found = true 1 -1, changed = lamp|map|key 6, copy = lamp|map|key 9 | lamp|map 9, from_self = 9|3|lamp 3, swapped = b1|b2 a1 2 1, self_same = b1|b2, field_list = x|y x|y|z, points = 1:2|3:4|5:6, moved = 11:2|3:4, copied_points = 1:2|3:4|5:6, search = 1 true false, by_ref = coin|coin 2, item_ref = 7, passed = 6, defaults = 0 1|2 none, cleared = 0, nested = p|q 1 hi, nested_copy = p|q|r p|q, numbers = 1|2|3|4, local = 1|2|3, twice = 3 1, before = 2, cat.seen = gem|gem, cat.own = 2
struct Point { num x; num y; }
struct Bag { str[] items; num gold; }
struct Path { Point[] points = []; str name = "none"; }
struct Stats { num start = 0; num[] rolls = [1, 2]; str note = "none"; }
struct Pair { Bag a; Bag b; }
struct World { Bag bag = Bag(["p", "q"], 1); Path path = Path(); str title = "hi"; }
Bag bag = Bag(["rope", "map"], 5);
Bag shared = Bag(["gem"], 0);
Pair pair = Pair(Bag(["a1"], 1), Bag(["b1", "b2"], 2));
World world = World();
str start = ""; str added = ""; str found = ""; str changed = ""; str copy = ""; str from_self = ""; str swapped = "";
str self_same = ""; str field_list = ""; str points = ""; str moved = ""; str copied_points = ""; str search = "";
str by_ref = ""; num item_ref = 0; num passed = 0; str defaults = ""; num cleared = 9; str nested = "";
str nested_copy = ""; str numbers = ""; str local = ""; str twice = ""; num before = 0;

fn joined(str[] list) -> str {
    let result = "";
    for (let i = 0; i < list.length(); i++) { if (i > 0) { result += "|"; } result += list[i]; }
    return result;
}
fn joined(num[] list) -> str {
    let result = "";
    for (let i = 0; i < list.length(); i++) { if (i > 0) { result += "|"; } result += str(list[i]); }
    return result;
}
fn joined(Point[] list) -> str {
    let result = "";
    for (let i = 0; i < list.length(); i++) {
        if (i > 0) { result += "|"; }
        result += str(list[i].x) + ":" + str(list[i].y);
    }
    return result;
}
fn pay(ref Bag b, num n) { for (let i = 0; i < n; i++) { b.items.add("coin"); b.gold++; } }
fn step(ref num n) { n++; }
fn total(num[] list) -> num { let sum = 0; for (let i = 0; i < length(list); i++) { sum += list[i]; } return sum; }
fn count_up() -> str {
    // Starts anew each time.
    let mine = Stats(rolls: []);
    for (let i = 1; i <= 3; i++) { mine.rolls.add(i); }
    let other = mine;
    clear(mine.rolls);
    return joined(other.rolls);
}
fn grow(ref Bag b) -> num { b.items.add("new"); return b.items.length(); }

on started {
    start = joined(bag.items) + " " + str(bag.gold);
    bag.items.add("key");
    added = joined(bag.items) + " " + str(length(bag.items));
    found = str(bag.items.contains("map")) + " " + str(index_of(bag.items, "map")) + " " + str(index_of(bag.items, "MAP"));
    bag.items[0] = "lamp"; bag.gold += 1;
    changed = joined(bag.items) + " " + str(bag.gold);
    let c = bag;
    c.gold = 9; c.items.remove(2);
    bag.gold = 9;
    copy = joined(bag.items) + " " + str(bag.gold) + " | " + joined(c.items) + " " + str(c.gold);
    // The new items are worked out before the old ones go.
    bag = Bag([str(bag.gold), str(length(bag.items)), bag.items[0]], length(bag.items));
    from_self = joined(bag.items) + " " + str(bag.gold);
    pair = Pair(pair.b, pair.a);
    swapped = joined(pair.a.items) + " " + joined(pair.b.items) + " " + str(pair.a.gold) + " " + str(pair.b.gold);
    pair.a = pair.a;
    self_same = joined(pair.a.items);
    str[] names = ["x", "y"];
    let d = Bag(names, 0);
    names.add("z");
    field_list = joined(d.items) + " " + joined(names);
    Path path = Path([Point(1, 2), Point(3, 4)]);
    path.points.add(Point(5, 6));
    points = joined(path.points);
    let q = path;
    q.points[0].x += 10; remove(q.points, 2);
    moved = joined(q.points); copied_points = joined(path.points);
    search = str(path.points.index_of(Point(3, 4))) + " " + str(path.points.x.contains(5)) + " " + str(path.points.y.contains(5));
    let e = Bag([], 0);
    e.pay(2);
    by_ref = joined(e.items) + " " + str(e.gold);
    Stats stats = Stats(rolls: [1, 6]);
    stats.rolls[1].step();
    item_ref = stats.rolls[1];
    stats.rolls[1] = 5;
    passed = total(stats.rolls);
    stats = Stats();
    defaults = str(stats.start) + " " + joined(stats.rolls) + " " + stats.note;
    clear(stats.rolls);
    cleared = stats.rolls.length();
    nested = joined(world.bag.items) + " " + str(world.bag.gold) + " " + world.title;
    let w = world;
    w.bag.items.add("r");
    nested_copy = joined(w.bag.items) + " " + joined(world.bag.items);
    num[] list = [3, 4];
    stats = Stats(0, [1, 2], "");
    for (let i = 0; i < 2; i++) { stats.rolls.add(list[i]); }
    numbers = joined(stats.rolls);
    local = count_up();
    local = count_up();
    let f = Bag([], 0);
    f = Bag(["a", str(f.grow()), "b"], f.grow());
    twice = str(length(f.items)) + " " + str(f.gold - 1);
    let g = Bag(["1", "2"], 0);
    g = Bag([], length(g.items));
    before = g.gold;
    shared.pay(0);
}
//// sprite cat
str seen = ""; num own = 0;
Bag mine = Bag(["gem"], 0);
on started {
    let l = shared;
    l.items.add("gem");
    seen = joined(l.items);
    mine.pay(1);
    own = mine.items.length();
}
