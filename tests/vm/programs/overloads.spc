// expect: a = 1, b = 2, c = 3
fn pick(num x) -> num { return 1; }
fn pick(str x) -> num { return 2; }
fn pick(num x, str y) -> num { return 3; }
on started {
    num a = pick(5);
    num b = pick("5");
    num c = pick(5, "5");
}
