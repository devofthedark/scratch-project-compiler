// expect: a = 1, b = 0, c = 1, d = 0, e = 0, f = 0, g = 1, h = 1
fn check(bool ok) -> num { if (ok) { return 1; } return 0; }
on started {
    let four = "4";
    let word = "four";
    let a = check(four == "4");
    let b = check(word == "4");
    let c = check(word != "0");
    let d = check(word == "FOUR");
    let e = check("" == "0");
    let f = check("07" == "7");
    let g = check(num(four) == 4);
    let h = check(four == str(4));
}
