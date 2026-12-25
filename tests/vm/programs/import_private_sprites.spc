// Sprites check the functions of the stage again, which can use what is private in the stage's files.
// expect: total = 0, stage = 12 30 a-b 3, cat.out = 12 12 30 30 a-b a-b 4, cat.own = 1 7 cat 2 7, cat.lists = 1 2 3|9|5 6, cat.text = Pair(3) 8, dog.out = 12 30 5, dog.lists = 1 2 3 4 5
import "a.spc";
import "b.spc";
num total = 0;
let stage = "";
on started {
    stage = str(scaled(times: 2)) + " " + str(Box().size) + " " + joined() + " " + str(push(3));
    send_and_wait("cat");
    send("dog");
}
//// file a.spc
private const FACTOR = 6;
private const NAMES = ["a", "b"];
private num[] items = [1, 2];
private struct Pair { num x = FACTOR; }
fn scaled(num by = FACTOR, num times = 1) -> num { return by * times; }
fn twice() -> num { return scaled(times: 2); }
fn joined() -> str { return join(NAMES, "-"); }
fn push(num item) -> num { add(items, item); return length(items); }
fn all() -> str { return join(items, " "); }
fn pair(num x = 3) -> Pair { return Pair(x: x); }
private fn helper(num x) -> num { return x + 1; }
fn helped(num x) -> num { return helper(x: x); }
//// file b.spc
private const FACTOR = 30;
private const NAMES = [9];
private num[] items = [5];
struct Box { num size = FACTOR; }
fn push_b(num item) { add(items, item); }
fn all_b() -> str { return join(items, " "); }
fn names_b() -> str { return join(NAMES, " "); }
//// sprite cat
private const FACTOR = 1;
private num[] items = [7];
private num total = 5;
private enum Pair { cat }
private fn helper(num y) -> num { return 0; }
private fn scaled(num by) -> num { return by * 2; }
let out = ""; let own = ""; let lists = ""; let text = "";
fn joined() -> str { return "a-b"; }
on received("cat") {
    let box = Box();
    out = str(twice()) + " " + str(scaled(6)) + " " + str(Box().size) + " " + str(box.size) + " " + joined() + " a-b "
        + str(push(4));
    own = str(FACTOR) + " " + str(items[0]) + " " + str(Pair.cat) + " " + str(scaled(FACTOR));
    push_b(6);
    lists = join([1, 2, 3], " ") + "|" + names_b() + "|" + all_b();
    total += 2;
    own += " " + str(total);
    let p = pair();
    text = str(p) + " " + str(helped(7));
    p.x += helper(y: 1);
    text = str(p) + " " + str(helped(p.x + 4));
}
//// sprite dog
let out = ""; let lists = "";
on received("dog") {
    out = str(scaled(times: 2)) + " " + str(Box().size) + " " + str(push(5));
    lists = all();
}
