num g = 3;
fn f(num p, str s) { if (p >= g) { g = p; } g = g + p; }
on started {
    f(4, "x");
}
