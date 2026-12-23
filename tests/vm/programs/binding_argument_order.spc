// Values are read after every call in the statement, and a parameter has one value.
// expect: a = 20, b = 20, c = 2, d = 2, e = 20, rounds = 3
num g = 1;
fn bump() -> num { g = 10; return 0; }
fn bump(num n) -> num { g = 10; return n; }
fn same(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", n, "NUM2", 0); }
fn double(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", n, "NUM2", n); }
fn twice(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", bump(n), "NUM2", n); }
fn keep(num n) -> num { return n; }
on started {
    num a = double(same(g)) + bump();
    g = 1;
    num b = double(g) + bump();
    g = 1;
    num c = twice(g);
    g = 1;
    num d = twice(same(g));
    g = 1;
    num e = bump() + keep(double(same(g)));
    num rounds = 0;
    while (double(same(rounds)) + bump() < 5) { rounds = rounds + 1; }
}
