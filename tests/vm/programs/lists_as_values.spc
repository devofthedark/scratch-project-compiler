// expect: copy = 1|2|3, original = 1|2|3|4, evens = 2|4, joined = 1|2|2|4, sum1 = 6, sum2 = 15, sum3 = 6, size = 5, second = 4, has = true, where = 1, names = b|a, points = 3 4/1 2/, items = k|l, coins = 3, bagsize = 2, replaced = 9|8, sizes = 23, param = 1|2|3, swapped = 5|6, early = 7, reused = 1|2|3|1|2|3, plus = 5, gold = 13, kept = a|b, whole = 1234, last = c, i = 4, own = 1|2|3
struct Point { num x; num y; }
struct Bag { str[] items; num gold; }
struct Two { num[] first; num[] second; }
num[] original = [1, 2, 3];
num[] copy = []; num[] evens = []; num[] joined = []; num[] replaced = [0]; num[] param = []; num[] swapped = [];
num[] reused = []; num[] own = [];
str[] names = ["a", "b"]; str[] kept = [];
Point[] xs = [Point(1, 2), Point(3, 4)];
Bag bag = Bag([], 0);
Two w = Two([], []);
let sum1 = 0; let sum2 = 0; let sum3 = 0; let size = 0; let second = 0; let has = false; let where = 0; let bagsize = 0;
let sizes = 0; let early = 0; let plus = 0; let gold = 0; let last = ""; let i = 0;
let points = ""; str[] items = []; let coins = 0; let whole = 0;
fn only_even(num[] from) -> num[] {
    num[] found = [];
    for (let n in from) { if (n % 2 == 0) { add(found, n); } }
    return found;
}
fn sum(num[] all) -> num { let t = 0; for (let n in all) { t += n; } return t; }
fn both(num[] a, num[] b) -> num[] { let all = a; for (let n in b) { add(all, n); } return all; }
fn reversed(str[] all) -> str[] { str[] r = []; for (let s in all) { insert(r, 0, s); } return r; }
fn turned(Point[] all) -> Point[] { Point[] r = []; for (let p in all) { insert(r, 0, p); } return r; }
fn make(num gold) -> Bag { return Bag(["k", "l"], gold); }
fn early_or(num n) -> num[] { if (n > 0) { return [7, n]; } return []; }
fn three() -> num[] { return [1, 2, 3]; }
fn pick(num n) -> num { let l = three(); return l[n]; }
on started {
    copy = original;
    add(original, 4);
    evens = only_even(original);
    joined = both([1, 2], evens);
    sum1 = sum([1, 2, 3]);
    sum2 = sum(both(original, [5]));
    sum3 = sum(only_even(original));
    size = length([1, 2, 3, 4, 5]);
    second = only_even(original)[1];
    has = contains(only_even(original), 4);
    where = index_of(only_even([1, 6, 8]), 8);
    names = reversed(names);
    xs = turned(xs);
    for (let p in xs) { points += str(p.x) + " " + str(p.y) + "/"; }
    bag = make(3); items = bag.items; coins = bag.gold;
    bagsize = length(make(1).items);
    replaced = [9, 8];
    sizes = length(three()) * 10 / 1.5 + length(early_or(3)) + length([1]);
    let p = both(three(), []);
    param = p;
    swapped = [6, 5];
    swapped = [swapped[1], swapped[0]];
    early = early_or(5)[0] + length(early_or(0));
    reused = both(three(), three());
    plus = three()[0] + three()[pick(0)] + pick(1);
    gold = make(6).gold + make(7).gold;
    let b = make(4); b.items = ["a", "b"]; kept = b.items;
    w = Two([1, 2], [3, 4]);
    whole = w.first[0] * 1000 + w.first[1] * 100 + w.second[0] * 10 + w.second[1];
    last = reversed(["c", "d"])[1];
    i = [1, 4, 9][pick(0)];
    own = own_list();
}
fn own_list() -> num[] { let mine = three(); return mine; }
