// A function with one of these names replaces it, but only for the scripts that know the function.
// expect: shown = score 4, seen = 9, cat.own = 2
let score = 4;
let seen = 0;
fn hide(num a) { seen = a; }
fn reveal() { show(score); }
on started { hide(9); }
//// sprite cat
let own = 0;
fn show(num a) { own = a; }
on started { reveal(); show(2); }
