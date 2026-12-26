// expect: first = 1, second = a, swapped = a1, kind = green, size = 3, top = 9, left = 7|8, text = Pair(1; "a"), nested = 5
// expect: same = true, other = false, start = 0, items = 1|2, names = Ann|Bo, biggest = 4, defaults = 3x, rows = 2, found = 1
// expect: cat.seen = 6, cat.label = hi, cat.whole = 6hi, cat.given = 12, cat.own = z
enum Color { red, green }
struct Pair<A, B> { A first; B second; }
struct Stack<T> { T[] items; num limit = 3; }
struct Box<T> { T value; }
struct Point { num x; num y; }
struct Tagged<T> { Box<T> box; str tag = "x"; }

fn swap<A, B>(Pair<A, B> pair) -> Pair<B, A> { return Pair(pair.second, pair.first); }
fn push<T>(ref Stack<T> stack, T item) {
    if (length(stack.items) < stack.limit) { add(stack.items, item); }
}
fn take<T>(ref Stack<T> stack) -> T { return pop(stack.items); }
fn unbox<T>(Box<T> box) -> T { return box.value; }
fn sum_of(Pair<num, num> pair) -> num { return pair.first + pair.second; }
fn wrap_all<T>(T[] list) -> Box<T>[] {
    Box<T>[] all = [];
    for (let item in list) { add(all, Box(item)); }
    return all;
}

let shared = Pair(6, "hi");
Pair<num, str> empty;
const FIXED = Stack([1, 2], 4);

let first = 0;
let second = "";
let swapped = "";
let kind = "";
let size = 0;
let top = 0;
num[] left = [];
let text = "";
let nested = 0;
let same = false;
let other = true;
let start = 5;
num[] items = [];
str[] names = [];
let biggest = 0;
let defaults = "";
let rows = 0;
let found = 0;

on started {
    Pair<num, str> p = Pair(1, "a");
    first = p.first;
    second = p.second;
    let s = swap(p);
    swapped = s.first + str(s.second);
    let color = Box(Color.green);
    kind = str(color.value);
    text = replace(str(p), ",", ";");

    Stack<num> stack = Stack([]);
    push(stack, 7);
    push(stack, 8);
    push(stack, 9);
    push(stack, 10);
    size = length(stack.items);
    top = take(stack);
    left = stack.items;

    let deep = Box(Box(Point(2, 3)));
    nested = deep.value.value.x + unbox(unbox(deep)).y;
    same = p == Pair(1, "a");
    other = Box(1) == Box(2);
    start = empty.first;
    items = FIXED.items;
    biggest = FIXED.limit;

    for (Box<str> box in wrap_all(["Ann", "Bo"])) { add(names, box.value); }
    let tagged = Tagged(Box(3));
    defaults = str(tagged.box.value) + tagged.tag;

    let stacks = [Stack([1]), Stack([])];
    push(stacks[1], 5);
    add(stacks, Stack([]));
    remove(stacks, 0);
    rows = length(stacks);
    Pair<num, num>[] pairs = [Pair(1, 2)];
    add(pairs, Pair(y_of(3), 4));
    found = index_of(pairs, Pair(3, 4));
    send("add", Pair(5, 7));
}
fn y_of(num y) -> num { return y; }

//// sprite cat
let seen = 0;
let label = "";
let whole = "";
let given = 0;
let own = "";
Pair<bool, bool> flags = Pair(true, false);
on started {
    seen = shared.first;
    label = shared.second;
    let copy = shared;
    whole = str(copy.first) + copy.second;
    let mine = Box<str>("z");
    own = unbox(mine);
}
on received("add", Pair<num, num> pair) { given = sum_of(pair); }
