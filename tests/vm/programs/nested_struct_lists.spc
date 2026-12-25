// Lists whose items are structs with lists in them.
// expect: a = 5(sword;bow;)12[x;]3a/7()34[]4b/, b = 22bowP(3; 4)4
// expect: c = 5(SWORD;bow;)12[x;y;]4b/4(z;axe;)94[]4b/, d = 4(z;axe;)94[]4b/4(z;axe;)94[]4b/1(n;)00[q;w;]1a
// expect: e = 100(n;m;)00[q;w;]1a/4(only;)88[b1;]50b/1(n;)00[q;w;]1a/, f = true1true
// expect: g = 100(n;m;)00[q;w;]1a/4(only;)88[b1;]50b/1(n;)00[q;w;]1a/, h = 0100(n;m;)00[q;w;]1a
struct P { num x; num y; }
struct Bag { str[] things; num gold; }
enum K { a, b }
struct Enemy { num hp; str[] items; P pos; Bag bag; K kind; }
let a = "";
let b = "";
let c = "";
let d = "";
let e = "";
let f = "";
let g = "";
let h = "";
Enemy[] all = [
    Enemy(5, ["sword", "bow"], P(1, 2), Bag(["x"], 3), K.a),
    Enemy(7, [], P(3, 4), Bag([], 4), K.b),
];
fn dump(Enemy[] list) -> str {
    let t = "";
    for (let e in list) {
        t += str(e.hp) + "(";
        for (let i in e.items) { t += i + ";"; }
        t += ")" + str(e.pos.x) + str(e.pos.y) + "[";
        for (let i in e.bag.things) { t += i + ";"; }
        t += "]" + str(e.bag.gold) + str(e.kind) + "/";
    }
    return t;
}
on started {
    a = dump(all);
    let pos = all[1].pos;
    b = str(length(all)) + str(length(all[0].items)) + all[0].items[1];
    b += "P(" + str(pos.x) + "; " + str(pos.y) + ")" + str(all[1].bag.gold);
    all[1].hp -= 3;
    all[1].pos.x = 9;
    add(all[1].items, "axe");
    add(all[0].bag.things, "y");
    all[0].items[0] = "SWORD";
    all[0].bag.gold++;
    insert(all[1].items, 0, "z");
    all[0].kind = K.b;
    c = dump(all);
    add(all, Enemy(1, ["n"], P(0, 0), Bag(["q", "w"], 1), K.a));
    insert(all, 0, all[1]);
    remove(all, 1);
    d = dump(all);
    let e2 = all[2];
    e2.hp = 100;
    add(e2.items, "m");
    all[0] = e2;
    all[1].items = ["only"];
    all[1].bag = Bag(["b1"], 50);
    all[1].pos = P(8, 8);
    e = dump(all);
    f = str(contains(all[1].items, "only")) + str(index_of(all[0].items, "m")) + str(contains(all.hp, 100));
    let copy = all;
    clear(all);
    g = dump(copy);
    Enemy[] none = [];
    h = str(length(all));
    add(none, e2);
    h += dump(none);
}
