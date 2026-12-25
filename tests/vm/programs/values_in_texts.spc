// Values of every type in a text, also with calls, other texts and conditions in them.
// expect: r = 2-5-Bo-B-true, nested = [in Bo!], plain = ${n} $5 $, one = 2, calls = many, point = 1-q
struct P { num x; str s; }
enum K { A, B }
let r = "";
let nested = "";
let plain = "";
let one = "";
let calls = "";
let point = "";
fn f() -> num { return 3; }
on started {
    let n = 2;
    let name = "Bo";
    let p = P(1, "q");
    r = "${n}-${n + f()}-${name}-${K.B}-${n > 1}";
    nested = "[${"in ${name}!"}]";
    plain = "\${n} $5 $";
    one = "${n}";
    calls = "${f() > 1 ? "many" : "one"}";
    point = "${p.x}-${p.s}";
}
