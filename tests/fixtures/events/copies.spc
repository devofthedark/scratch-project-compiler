// Only functions that can pause need a copy for each script, and only if several scripts use them. Those that no script
// uses are left out.
fn double(num n) -> num { let t = n * 2; return t; }
fn count(num n) -> num { let i = 0; while (i < n) { i = i + double(1); } return i; }
fn once() { while (mouse_down()) { } }
fn unused() { let c = count(1); }
on started { let a = double(1) + count(2); once(); }
on received("50% done!") { let a = count(3) + count(double(4)); }
on received("50 done") { count(5); }
