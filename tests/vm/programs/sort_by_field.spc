// `sort(list.field)` sorts all of the list, and `sum` and others can look at one field.
// expect: by_hp = Di 1 false 9 Bo 5 true 2 Al 7 true 8 cy 12 false 3, by_name = Al Bo cy Di, by_place = 2 3 8 9, by_text = 10 9 A b, in_function = 1 2 3, copy_only = 3 1 2, in_struct = 1a 2b, once = 4, many_ok = true, total = 25, lowest = 1, highest = 12, names = Al/Bo/cy/Di, places = 22, gold = 9, cat.from_sprite = 1
struct Point { num x; num y; }
struct Enemy { str name; num hp; bool awake; Point pos; }
struct Item { str id; num n; }
struct Bag { num gold; Item[] items; }
Enemy[] enemies = [
    Enemy("Al", 7, true, Point(0, 8)),
    Enemy("cy", 12, false, Point(0, 3)),
    Enemy("Di", 1, false, Point(0, 9)),
    Enemy("Bo", 5, true, Point(0, 2))
];
Item[] codes = [Item("b", 1), Item("9", 2), Item("A", 3), Item("10", 4)];
Bag bag = Bag(4, [Item("b", 2), Item("a", 1)]);
Bag[] bags = [Bag(4, []), Bag(5, [Item("c", 1)])];
Item[] many = [];
Item[] single = [Item("x", 4)];
Item[] none = [];
let by_hp = ""; let by_name = ""; let by_place = ""; let by_text = ""; let in_function = ""; let copy_only = "";
let in_struct = ""; let once = 0; let many_ok = true; let total = 0; let lowest = 0; let highest = 0; let names = "";
let places = 0; let gold = 0;

fn sorted(Item[] list) -> Item[] {
    let result = list;
    result.n.sort();
    return result;
}
fn numbers(Item[] list) -> str { return join(list.n, " "); }

on started {
    sort(enemies.hp);
    for (let e in enemies) { by_hp += e.name + " " + str(e.hp) + " " + str(e.awake) + " " + str(e.pos.y) + " "; }
    by_hp = trim(by_hp);
    sort(enemies.name);
    by_name = join(enemies.name, " ");
    names = join(enemies.name, "/");
    sort(enemies.pos.y);
    by_place = join(enemies.pos.y, " ");
    sort(codes.id);
    by_text = join(codes.id, " ");
    Item[] some = [Item("c", 3), Item("a", 1), Item("b", 2)];
    in_function = numbers(sorted(some));
    copy_only = numbers(some);
    sort(bag.items.n);
    for (let item in bag.items) { in_struct += str(item.n) + item.id + " "; }
    in_struct = trim(in_struct);
    sort(single.n);
    sort(none.id);
    once = single[0].n + length(none);
    for (let i = 0; i < 90; i++) { add(many, Item("n" + str(i * 37 % 90), i * 37 % 90)); }
    sort(many.n);
    for (let i = 0; i < 90; i++) {
        if (many[i].n != i || many[i].id != "n" + str(i)) { many_ok = false; }
    }
    total = sum(enemies.hp);
    lowest = min(enemies.hp);
    highest = enemies.hp.max();
    places = sum(enemies.pos.y);
    gold = sum(bags.gold);
    send("next");
}
//// sprite cat
let from_sprite = 0;
on received("next") {
    sort(enemies.hp);
    from_sprite = enemies[0].hp;
}
