// expect: r = 17
fn add(num a, num b) -> num { return a + b; }
fn h(num x) -> num { return add(add(x, 1), 2); }
on started {
    num r = h(1) + h(10);
}
