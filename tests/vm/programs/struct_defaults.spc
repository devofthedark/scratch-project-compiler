// Fields that are left out, and values with the name of their field.
// expect: plain = bat 10 0 0 true, some = rat 5 0 0 true, named = cat 7 1 2 false, all = 3 4, order = 1 2, listed = ant 10|bee 2, kept = 10, text = 2 1, returned = 9
// actions: flag, wait, flag
struct Point { num x = 3; num y = 4; }
struct Enemy { str name; num hp = 10; Point pos = Point(0, 0); bool awake = true; }
Enemy first = Enemy("dog");
Enemy[] listed_ones = [Enemy("ant"), Enemy(hp: 2, name: "bee")];
str plain = ""; str some = ""; str named = ""; str all = ""; str order = ""; str listed = ""; str text = "";
num calls = 0; num returned = 0; num kept = 0;
fn show(Enemy e) -> str { return e.name + " " + str(e.hp) + " " + str(e.pos.x) + " " + str(e.pos.y) + " " + str(e.awake); }
fn next() -> num { calls++; return calls; }
fn made(num hp) -> Enemy { return Enemy("x", hp: hp); }
on started {
    plain = show(Enemy("bat"));
    some = show(Enemy("rat", hp: 5));
    named = show(Enemy(awake: false, pos: Point(y: 2, x: 1), hp: 7, name: "cat"));
    let p = Point();
    all = str(p.x) + " " + str(p.y);
    // The calls run in the order in which they are written.
    let q = Point(y: next(), x: next());
    text = str(q.x) + " " + str(q.y);
    calls = 0;
    let r = Point(next(), y: next());
    order = str(r.x) + " " + str(r.y);
    listed = listed_ones[0].name + " " + str(listed_ones[0].hp) + "|" + listed_ones[1].name + " " + str(listed_ones[1].hp);
    first.hp += 1; kept = first.hp - 1;
    returned = made(9).hp;
}
