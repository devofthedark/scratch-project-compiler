// expect: r = numanyany221truefalse, s = text1x
let s = "";
fn first<T>(T[] list) -> T { return list[0]; }
fn first(str[] list) -> str { return "text"; }
fn random_item(num[] list) -> num { return 77; }
let r = ""; let n = 0;
fn show_it<T>(T a) -> str { n++; return "any"; } fn show_it(num a) -> str { return "num"; }
fn last_of<T>(T[] l) -> T { return pop(l); } fn has<T>(T[] l, T x) -> bool { return contains(l, x) && index_of(l, x) >= 0; }
on started {
    s = first(["a"]) + str(first([1])) + random_item(["x"]); r = show_it(1) + show_it("a") + show_it(true) + str(n); let l = [1, 2]; r += str(last_of(l)) + str(length(l)) + str(has(l, 1)) + str(has(["a"], "b")); let y = show_it("x"); while (last_of(l) > 5) { } }
