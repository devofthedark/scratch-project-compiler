// expect: r = 8|16|o|1-2|fasttrue|497truetrue!2, q = 1682
struct P { num x; num y; }
enum K { slow, fast }
let r = "";
let q = "";
fn hp_of_cat() -> num { return cat.hp * 2; }
on started {
    let hp = 77;
    sleep(0.1);
    r = str(cat.hp) + "|" + str(hp_of_cat()) + "|" + cat.name[1] + "|" + str(cat.at.x) + "-" + str(cat.at.y);
    r += "|" + str(cat.kind) + str(cat.kind == K.fast) + "|" + str(cat.own.deep.y) + str(cat.MAX);
    r += str(cat.SPOT.y) + str(cat.alive) + str(cat.name == "Tom");
    if (cat.alive && cat.hp > 1) { r += "!"; }
    let p = cat.at;
    p.x++;
    r += str(p.x);
    send("go");
}
//// sprite cat
struct O { P deep; bool b; num[] l; }
let hp = 5;
let name = "Tom";
let at = P(1, 2);
let kind = K.slow;
let own = O(P(3, 4), true, [1]);
let alive = false;
const MAX = 9;
const SPOT = P(6, 7);
on started { hp = 8; kind = K.fast; alive = true; create_clone(); }
// This changes the clone, and the others read the sprite itself.
on cloned { hp = 1000; }
//// sprite dog
on received("go") { wait_until(cat.hp < 9); q = str(hp_of_cat()) + str(cat.hp) + str(cat.at.y); }
