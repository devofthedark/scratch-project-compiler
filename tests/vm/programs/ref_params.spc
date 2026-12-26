// Functions that change what they are given, and calls written with a dot.
// expect: boss_hp = 7, hurt_item = 5 2, moved = 11 2, score = 6, text = abc, item = 1|9|3, swapped = 2 1, items_swapped = 3|9|1, twice = 4 4, chained = 11, own = 3 0, count = 3, deep = 0 3, saved = 3 2 1, loop = 4, replaced = Cy 4 1 1, both = 8 3, mixed = 2 7 5, length_of = 3, method = Point(3; 2), last = 30, other = 8, aliased = 6 6, sum = 6, self_set = 2 1, notes = 246, cat.hp = 95, cat.lives = 8
struct Point { num x; num y; }
struct Enemy { str name; num hp; Point pos = Point(1, 1); }
Enemy boss = Enemy("Al", 10);
Enemy[] enemies = [Enemy("Bo", 6), Enemy("Cy", 5)];
Enemy shared = Enemy("Di", 100);
num shared_lives = 9;
num[] numbers = [1, 2, 3];
num score = 1;
str text = "a";
num boss_hp = 0; str hurt_item = ""; str moved = ""; str item = ""; str swapped = ""; str items_swapped = "";
str twice = ""; num chained = 0; str own = ""; num count = 0; str deep = ""; str saved = ""; num loop = 0;
str replaced = ""; str both = ""; str mixed = ""; num length_of = 0; str method = ""; num last = 0; num other = 0;
str aliased = ""; num sum = 0; str self_set = ""; str notes = "";

fn hurt(ref Enemy e, num n) { e.hp -= n; }
fn move(ref Point p, num dx) { p.x += dx; p.y++; }
fn move(ref Enemy e, num dx) { e.pos.move(dx); }
fn step(ref num n) { n++; }
fn append(ref str s, str end) { s += end; }
fn swap(ref num a, ref num b) { let kept = a; a = b; b = kept; }
fn next(ref num n) -> num { n++; return n; }
fn joined(num[] list) -> str {
    let result = "";
    for (let i = 0; i < length(list); i++) { if (i > 0) { result += "|"; } result += str(list[i]); }
    return result;
}
// Counts down in the variable of whoever calls it.
fn down(ref num n, ref num calls) {
    if (n == 0) { return; }
    n -= 1;
    calls++;
    down(n, calls);
}
// Its own variable has to survive the call to itself, though only another function changes it.
fn save(num n) -> str {
    if (n == 0) { return ""; }
    let mine = 0;
    while (mine < n) { step(mine); }
    let rest = save(n - 1);
    return str(mine) + " " + rest;
}
// Only another function reads this variable after the call.
fn note(ref num n) { notes += str(n); }
fn save_for_other(num n) {
    if (n == 0) { return; }
    let mine = n * 2;
    save_for_other(n - 1);
    note(mine);
}
fn replace(ref Enemy e) { e = Enemy("Cy", e.hp - 1, e.pos); }
fn mix(num a, ref Enemy e, num b, ref num n, Point p) { e.hp = a; n = b; e.pos = p; }
fn moved_by(Point p, num dx) -> Point { let q = p; move(q, dx); q.y = p.y; return q; }
fn turn(ref Point p) { p = Point(p.y, p.x); }
fn lose(ref num n) { n -= 1; }
fn add_twice(ref num a, ref num b) { a += 1; b += 1; }
fn without_end(str s) -> str {
    let result = "";
    for (let i = 0; i < length(s) - 1; i++) { result += letter_of(i, s); }
    return result;
}
fn semicolon(str s) -> str {
    let result = "";
    for (let i = 0; i < length(s); i++) {
        if (letter_of(i, s) == ",") { result += ";"; } else { result += letter_of(i, s); }
    }
    return result;
}
fn choose(bool b, num yes, num no) -> num { if (b) { return yes; } return no; }
fn total(Point p) -> num { return p.x + p.y; }
on started {
    boss.hurt(2); hurt(boss, 1);
    boss_hp = boss.hp;
    num[] indexes = [0];
    enemies[indexes.length() - 1].hurt(1);
    hurt(enemies[next(score) - 1], 3);
    hurt_item = str(enemies[0].hp) + " " + str(enemies[1].hp);
    boss.move(10);
    moved = str(boss.pos.x) + " " + str(boss.pos.y);
    score = 5; step(score);
    append(text, "b"); text.append("c");
    numbers[1] = 8; step(numbers[1]);
    item = joined(numbers);
    let a = 1; let b = 2;
    swap(a, b);
    swapped = str(a) + " " + str(b);
    swap(numbers[0], numbers[2]);
    items_swapped = joined(numbers);
    let same = 3;
    let t = same; step(t);
    twice = str(t) + " " + str(next(same));
    chained = Point(1, 1).moved_by(4).moved_by(5).total();
    let n = 3; let calls = 0;
    down(n, calls);
    own = str(calls) + " " + str(n);
    for (let i = 0; i < 5; i++) { step(i); count++; }
    num[] deep_list = [3, 0];
    down(deep_list[0], deep_list[1]);
    deep = str(deep_list[0]) + " " + str(deep_list[1]);
    saved = save(3).without_end();
    save_for_other(3);
    let rounds = 0;
    for (let i = 0; i < 4; i++) { let k = i; step(k); if (k > i) { rounds++; } }
    loop = rounds;
    enemies[0].hp = 5;
    enemies[0].replace();
    replaced = enemies[0].name + " " + str(enemies[0].hp) + " " + str(enemies[0].pos.x) + " " + str(enemies[0].pos.y);
    // The calls run first, so both read the new value.
    let v = 3; let w = 7;
    both = str(next(w)) + " " + str(v);
    mix(2, enemies[1], 7, v, Point(5, 5));
    mixed = str(enemies[1].hp) + " " + str(v) + " " + str(enemies[1].pos.x);
    length_of = numbers.length();
    let q = Point(2, 3); q.turn();
    method = str(q).semicolon();
    numbers[2] = 29; numbers[numbers.length() - 1].step();
    last = numbers[2];
    other = next(w) - 1;
    let z = 4; add_twice(z, z);
    aliased = str(z) + " " + str(z);
    sum = numbers.contains(30).choose(6, 0);
    let r = Point(1, 2); turn(r);
    self_set = str(r.x) + " " + str(r.y);
}
//// sprite cat
num hp = 0; num lives = 0;
on started { shared.hurt(5); hp = shared.hp; shared_lives.lose(); lives = shared_lives; }
