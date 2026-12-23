// expect: t = 3, total = 13
num total = 0;
fn f(num total2) { num t = 1; total = total + t; }
fn g() { num t = 2; total = total + t; }
num t = 3;
on started {
    f(100);
    g();
    total = total + 10;
}
