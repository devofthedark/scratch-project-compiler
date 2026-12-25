// What is `private` only exists in its file, so several files can use the same names for different things.
// expect: a = 11, b = 22, own = 3, kinds = one two mine, structs = S(1) S(2) S("z"), made = 5, sizes = 1 2 3, texts = a-1 b-hi script, generic = A1 B1 S1, defaults = 10 20 30, named = 10 20 30, state = 2 1 7, points = 4 6, hidden = 1, loop = 6, cat.out = 11 22 2 1 4 6, cat.mine = cat, dog.read = 9 cat
import "a.spc";
import "b.spc";
private num value = 3;
private enum Kind { mine }
private struct S { str z; }
private const SIZE = 3;
private fn name(num x) -> str { return "script"; }
private fn wrap<T>(T x) -> str { return "S" + str(x); }
private const LATER = 1;
private struct Late { num n = LATER; }
let a = 0; let b = 0; let own = 0; let kinds = ""; let structs = ""; let made = 0; let sizes = ""; let texts = "";
let generic = ""; let defaults = ""; let named = ""; let state = ""; let points = ""; let hidden = 0; let loop = 0;
num count = 0;

on started {
    a = a_value();
    b = b_value();
    own = value;
    kinds = a_kind() + " " + b_kind() + " " + str(Kind.mine);
    structs = a_struct() + " " + b_struct() + " " + str(S("z"));
    let secret = a_make(5);
    made = secret.x;
    sizes = str(a_size()) + " " + str(b_size()) + " " + str(SIZE);
    texts = a_name(1) + " " + b_name("hi") + " " + name(1);
    generic = a_wrap(1) + " " + b_wrap(1) + " " + wrap(1);
    let box = Box();
    defaults = str(a_scaled()) + " " + str(b_scaled()) + " " + str(box.size);
    named = str(a_scaled(times: 1)) + " " + str(b_scaled(times: 1)) + " " + str(Box(name: "x").size);
    a_count(); a_count(); b_count();
    count = 7;
    state = str(a_counted()) + " " + str(b_counted()) + " " + str(count);
    a_point(3); b_point(5);
    points = str(a_position()) + " " + str(b_position());
    hidden = Late().n;
    for (let item in a_list()) { loop += item.x; }
    send("done");
}
//// file a.spc
private struct S { num x; }
private struct Point { num x; num y; }
private enum Kind { one, other }
private const SIZE = 1;
private const FACTOR = 10;
private num value = 11;
private num count = 0;
private Point at = Point(1, 0);
private fn name(num x) -> str { return "a-" + str(x); }
private fn wrap<T>(T x) -> str { return "A" + str(x); }
fn a_value() -> num { return value; }
fn a_kind() -> str { return str(Kind.one); }
fn a_struct() -> str { return str(S(1)); }
fn a_make(num x) -> S { return S(x); }
fn a_list() -> S[] { return [S(1), S(2), S(3)]; }
fn a_size() -> num { return SIZE; }
fn a_name(num x) -> str { return name(x); }
fn a_wrap<T>(T x) -> str { return wrap(x); }
fn a_scaled(num by = FACTOR, num times = 1) -> num { return by * times; }
fn a_count() { count++; }
fn a_counted() -> num { return count; }
fn a_point(num by) { at.x += by; }
fn a_position() -> num { return at.x; }
//// file b.spc
private struct S { num y; }
private struct Point { num y; num x; }
private enum Kind { two }
private const SIZE = 2;
private const FACTOR = 20;
private const BOX_SIZE = 30;
private num value = 22;
private num count = 0;
private Point at = Point(0, 1);
struct Box { num size = BOX_SIZE; str name = "box"; }
private fn name(str x) -> str { return "b-" + x; }
private fn wrap<T>(T x) -> str { return "B" + str(x); }
fn b_value() -> num { return value; }
fn b_kind() -> str { return str(Kind.two); }
fn b_struct() -> str { return str(S(2)); }
fn b_size() -> num { return SIZE; }
fn b_name(str x) -> str { return name(x); }
fn b_wrap<T>(T x) -> str { return wrap(x); }
fn b_scaled(num by = FACTOR, num times = 1) -> num { return by * times; }
fn b_count() { count++; }
fn b_counted() -> num { return count; }
fn b_point(num by) { at.x += by; }
fn b_position() -> num { return at.x; }
//// sprite cat
// These are only private in the files of the stage, so a sprite can use the names too.
let value = 9;
struct S { str cat; }
fn name(num x) -> str { return "cat"; }
let out = ""; let mine = "";
on received("done") {
    out = str(a_value()) + " " + str(b_value()) + " " + str(a_counted()) + " " + str(b_counted()) + " " + str(a_position())
        + " " + str(b_position());
    mine = name(1);
    send("read");
}
//// sprite dog
let read = "";
on received("read") { read = str(cat.value) + " " + cat.mine; }
