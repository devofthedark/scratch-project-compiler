// A function of the stage does not know the ones of the sprite.
// expect: total = 7, r = a47own, q = stagestagegownowng, d = stagestage
let total = 5;
let r = "";
let q = "";
let d = "";
fn helper(num a) -> str { return "stage"; }
fn tag<T>(T a) -> str { return "stageg"; }
fn both<T>(T a) -> str { return "stage"; }
fn first<T>(T[] list) -> T { total++; return list[0]; }
fn describe<T>(T a) -> str { return helper(1) + tag(a); }
//// sprite cat
fn helper(num a) -> str { return "own"; }
fn tag<T>(T a) -> str { return "owng"; }
fn both<T>(T a) -> str { return "own"; }
on started {
    r = first(["a"]) + str(first([4])) + str(total) + both(1);
    q = describe(1) + helper(1) + tag(2);
}
//// sprite dog
on started { d = both(1) + both("a"); }
