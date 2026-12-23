// expect: a = true, b = false, c = false, d = false, e = true, f = true, g = false, h = 0, i = true
fn half(str t) -> str { return join(t, "0"); }
on started {
    let a = is_num("12.5");
    let b = is_num("dog");
    let c = is_num("");
    let d = is_num("  ");
    let e = is_num(-3);
    let f = is_num(half("4"));
    let g = is_num(join("4", "x"));
    let h = num("dog");
    let i = is_num(join(1, join(2, 3)));
}
