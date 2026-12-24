// Functions that no `on` block gets to are left out, with their variables and everything that only they need.
str[] words = [];
fn forgotten(num n) -> num { let i = n; while (i > 9) { i -= abs(i); } return i; }
fn only_from_forgotten() { let i = forgotten(1); }
fn endless(num n) { let kept = n; endless(n + 1); add(words, str(kept)); }
fn search() { if (contains(words, "07")) { only_from_forgotten(); } }
// These are needed, but only the second one through a call.
fn small(num n) -> num { return n + 1; }
fn deepest() { let i = 5; add(words, str(i)); }
fn middle() { for (let i = 0; i < 2; i++) { if (length(words) < 9) { deepest(); } else { } } }
on started {
    let i = small(2);
    while (i > 0) { i--; middle(); }
}
