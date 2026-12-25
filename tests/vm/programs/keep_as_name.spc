// `keep` and `cloud` are only special in front of a declaration.
// expect: keep = 3, got = 5, total = 8
struct keep_all { num a; }
let keep = 1;
let total = 0;
let got = 0;
fn cloud(num a) -> num { return a + 1; }
num[] list = [];
on started { keep = 3; cloud(1); let c = cloud(4); total = keep + c; got = c; list.add(c); }
