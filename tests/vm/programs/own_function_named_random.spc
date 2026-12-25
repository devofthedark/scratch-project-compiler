// The built-in functions still use the built-in ones.
// expect: r = 5-1
let r = "";
fn random(num a, num b) -> num { return 0 - 1; }
on started { let l = [5, 5]; r = str(random_item(l)) + str(random(1, 2)); }
