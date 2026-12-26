// expect: label = b, kept = 1x, count = 3, cond = 5, moved = 0|9, dog.v = 6, dog.text = zx, dog.is_same = true
// expect: dog.cloned = 2q, dog.deepest = 7, dog.steps = 3, dog.top = 3, dog.right = 4, dog.held = z, dog.looked = true, popped = Bo!, picked = 2, longest = 2, name = Zed3, inner = 1, plain = 4
// prints: Holder("a", 10, Color.green, P2(1))
// prints: Pair(1, P2(2))
// prints: [Pair(1, 2), Pair(3, 4)]
import "boxes.spc";

const N = 5;
enum Color { red, green }
struct P2 { num z; }
struct Pair<A, B> { A first; B second; }
struct Box<T> { T value; }
struct Stack<T> { T[] items; }
struct Deep { Pair<num, Box<str>> pair; Stack<num>[] stacks; }
struct Holder<T> { T value; num n = N * 2; Color color = Color.green; P2 point = P2(1); }
struct Many<T> { Box<T>[] all = []; }

str[] people = ["Ann", "Bo"];
Deep deep = Deep(Pair(5, Box("z")), [Stack([1])]);

fn make<A, B>(A a, B b) -> Pair<A, Pair<B, A>> { return Pair(a, Pair(b, a)); }
fn make(bool a) -> Box<bool> { return Box(a); }
fn count<T>(ref Stack<T> stack) -> num { return length(stack.items); }
fn as_text(num a) -> str { return "t" + str(a); }
fn as_text(str a) -> num { return length(a); }

fn seen() -> bool { return cat.mine == Pair(6, Box("z")) && cat.NESTED.value == Box(7); }

let label = "";
let kept = "";
let count = 0;
let cond = 0;
num[] moved = [];
let popped = "";
let picked = 0;
let longest = 0;
let name = "";
let inner = 0;
let plain = 0;

on started {
    let holder = Holder("a");
    print(holder);
    print(Pair(1, P2(2)));
    let pairs = [Pair(1, 2)];
    add(pairs, Pair(3, 4));
    print(pairs);

    let made = make(1, "x");
    label = make(true).value ? "b" : "c";
    kept = str(made.second.second) + made.second.first;
    add(deep.stacks, Stack([]));
    deep.stacks[1] = Stack([7, 8, 9]);
    count = count(deep.stacks[1]);
    while (Pair(cond, 1) != Pair(5, 1)) { cond++; }
    for (ref Pair<num, num> pair in pairs) { pair.first = pair.second - 2; }
    pairs[1] = Pair(9, 9);
    moved = [pairs[0].first, pairs[1].first];
    popped = Box(pop(people)).value + "!";
    let choice = cond > 9 ? Box(1) : Box(2);
    picked = choice.value;
    longest = Box(as_text("ab")).value;
    let found = lookup(3);
    name = found.key + str(found.entry);
    inner = found.box.value;
    let own = switch (picked) { case 2 { Box(4) } else { Box(0) } };
    Many<num> many;
    add(many.all, Box(own.value));
    plain = many.all[0].value;
}

//// file boxes.spc
private struct Box<T> { T value; }
struct Entry<K, E> { K key; E entry; Box<num> box = Box(1); }
fn lookup(num entry) -> Entry<str, num> { return Entry("Zed", entry); }

//// sprite cat
let mine = Pair(6, Box("z"));
const FIXED = Pair(P2(1), true);
const NESTED = Box(Box(7));
const CORNER = Pair(Pair(3, 4), 5);
on started { mine.second = Box("z"); }

//// sprite dog
let v = 0;
let text = "";
let is_same = false;
let cloned = "";
let deepest = 0;
let steps = 0;
let top = 0;
let right = 0;
let held = "";
let looked = false;
on started {
    sleep(0);
    v = cat.mine.first;
    let box = cat.mine.second;
    text = box.value + "x";
    is_same = cat.FIXED == Pair(P2(1), true) && deep.pair == Pair(5, Box("z"));
    deepest = cat.NESTED.value.value;
    for (let i in 0..cat.CORNER.first.first) { steps++; }
    top = cat.CORNER.first.first;
    right = cat.CORNER.first.second;
    let whole = cat.mine;
    whole = cat.mine;
    held = whole.second.value;
    looked = seen();
    create_clone(Pair(2, "q"));
}
on cloned(Pair<num, str> pair) { cloned = str(pair.first) + pair.second; }
