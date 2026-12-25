// expect: a = true, b = false, c = 55, d = 18, e = 7, f = 25
let a = false; let b = true; let c = 0; let d = 0; let e = 0; let f = 0;
num[] log = [];
on started {
    a = even(10);
    b = even(7);
    c = first(10);
    d = up(3);
    visit(log, 4);
    e = length(log);
    f = female(20) + male(20);
}
fn even(num n) -> bool { if (n == 0) { return true; } return odd(n - 1); }
fn odd(num n) -> bool { if (n == 0) { return false; } return even(n - 1); }
fn first(num n) -> num { if (n == 0) { return 0; } return n + second(n - 1); }
fn second(num n) -> num { if (n == 0) { return 0; } let rest = first(n - 1); return n + rest; }
fn up(num n) -> num { if (n == 0) { return 2; } let x = down(n - 1); let y = down(n - 1); return x + y - 2; }
fn down(num n) -> num { if (n == 0) { return 3; } let k = n; let x = up(n - 1); return x * 2 + k; }
fn visit(num[] to, num n) { add(to, n); if (n > 0) { visit_other(to, n - 1); visit_other(to, 0); } }
fn visit_other(num[] to, num n) { add(to, -n); if (n > 0) { visit(to, n - 1); } }
fn female(num n) -> num { if (n == 0) { return 1; } return n - male(female(n - 1)); }
fn male(num n) -> num { if (n == 0) { return 0; } return n - female(male(n - 1)); }
