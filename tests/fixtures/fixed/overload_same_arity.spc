num x = 0;
num y = 0;
fn f(num a) { x = 1; }
fn f(str a) { y = 2; }
on started {
    f(1);
    f("s");
}
