// Arguments with names can come in any order, and leave out any that have a value of their own.
// expect: r = 1x7boxB|2x7boxB|3x7nB|4x7boxA|, moved = 7, items = 2z, changed = 7, found = true, cat.far = 118, cat.x = 6, cat.y = 5
const HIGH = 7;
struct P { num x; num y; }
enum K { A, B }
let r = "";
let moved = 0;
let items = "";
let changed = 1;
let found = false;
fn box(num w, num h = HIGH, str name = "box", K k = K.B) -> str { return "${w}x${h}${name}${k}|"; }
fn move(P p, num by, num times = 1) -> P { return P(p.x + by * times, p.y); }
fn first<T>(T[] list, T other, num at = 0) -> T { return length(list) > at ? list[at] : other; }
fn change(ref num n, num by = 1) { n += by; }
fn away(num secs, num to = 4) -> num { return secs * 10 + to * 2; }
on started {
    r = box(1) + box(w: 2) + box(name: "n", w: 3) + box(4, k: K.A);
    let p = P(1, 1).move(times: 3, by: 2);
    moved = p.x;
    items = str(first([1, 2], other: 9, at: 1)) + first(other: "z", at: 5, list: ["a"]);
    change(by: 5, n: changed);
    change(n: changed);
    found = contains(text: "Hello", part: "ell");
}
//// sprite cat
let far = 0;
let x = 0;
let y = 0;
on started { far = away(to: 4, secs: 1) + away(to: 10, secs: 8); glide_to(time: 0, y: 5, x: 6); x = xpos(); y = ypos(); }
