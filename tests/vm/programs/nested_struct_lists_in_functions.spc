// expect: r = 12|108|24|4622|11|49|25|111, s = 2256212|17|332, i = 2
struct E { num hp; num[] l; }
struct World { E[] es; str name; }
const DEFAULT = [E(3, [1, 2]), E(4, [])];
let r = "";
let s = "";
num i = 0;
E[] g = [];
let w = World([E(1, [5])], "w");

fn heal(ref E e, num by) { e.hp += by; add(e.l, by); }
fn total(ref E e) -> num {
    let sum = e.hp;
    for (let x in e.l) { sum += x; }
    return sum;
}
fn one(num i) -> E { return E(i, [i, i * 2]); }
fn make(num n) -> E[] {
    E[] out = [];
    for (let i = 0; i < n; i++) { add(out, one(i)); }
    return out;
}
fn sum(E[] list) -> num {
    let s = 0;
    for (let e in list) { s += total(e); }
    return s;
}
fn grow(E[] list) {
    for (let i = 0; i < length(list); i++) { heal(list[i], 10); }
    add(list, one(9));
}
fn inc(ref num n) { n++; }
fn next() -> num { i++; return i - 1; }
fn deep(num d) -> num {
    let es = [E(d, [d, d])];
    if (d > 0) { add(es, E(deep(d - 1), [1])); }
    let sum = 0;
    for (let e in es) { sum += e.hp + length(e.l); }
    return sum;
}
fn pass(E[] es, num d) {
    let own = es;
    if (d > 0) {
        add(own, E(d, [d]));
        pass(own, d - 1);
        s += str(length(own));
        add(es, E(0, []));
    }
}
on started {
    g = make(3);
    r = str(sum(g));
    grow(g);
    r += "|" + str(sum(g)) + "|" + str(total(g[1])) + "|";
    r += str(length(make(4))) + str(make(4)[3].l[1]) + str(make(4)[2].hp) + str(length(make(4)[2].l));
    inc(g[0].hp);
    r += "|" + str(g[0].hp);
    let v = g[2];
    let list = [v, one(5), E(1, [])];
    r += "|" + str(sum(list)) + "|" + str(sum([one(1), g[0]]));
    // The number is only worked out once.
    heal(g[next()], 1);
    g[next()] = g[1];
    r += "|" + str(sum(g));

    s = str(DEFAULT[0].l[1]) + str(length(DEFAULT)) + str(w.es[0].l[0]);
    add(w.es, DEFAULT[0]);
    w.es[1].hp *= 2;
    s += str(w.es[1].hp) + str(length(w.es));
    let copy = w;
    add(copy.es[0].l, 3);
    s += str(length(w.es[0].l)) + str(length(copy.es[0].l)) + "|" + str(deep(3)) + "|";
    let a = [E(1, [])];
    pass(a, 2);
    s += str(length(a));
}
