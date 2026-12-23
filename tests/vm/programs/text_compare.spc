// expect: a = 1, b = 0, c = 1, d = 1, e = 0, f = 1
fn check(bool ok) -> num { if (ok) { return 1; } return 0; }
let four = "4";
let word = "four";
let a = check(four == 4);
let b = check(word == 4);
let c = check(word != 0);
let d = check(word == "FOUR");
let e = check("" == 0);
let f = check("07" == "7");
