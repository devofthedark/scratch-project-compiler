// Texts are only equal if they have the same characters, also in a list. Case does not matter, as with `==`.
// expect: a = 2, b = 0, c = -1, d = true, e = false, f = true, g = 1, h = 3, i = false, j = 400, k = 401
str[] codes = ["07", "x", "7", "7.0"];
str[] many = [];
fn find(str text) -> num { return index_of(codes, text); }
on started {
    let a = find("7");
    let b = index_of(codes, "07");
    let c = index_of(codes, "007");
    let d = contains(codes, "X");
    let e = contains(codes, join("0", ".7"));
    let f = contains(codes, codes[2]);
    let g = index_of(codes, "X");
    let h = index_of(codes, join("7", ".0"));
    let i = contains(codes, "nothing") || contains(codes, "70");
    let n = 0;
    while (n < 400) { add(many, "07"); n = n + 1; }
    add(many, "7");
    add(many, "7.");
    send("filled");
    let j = index_of(many, "7");
}
on received("filled") { let k = index_of(many, "7."); }
