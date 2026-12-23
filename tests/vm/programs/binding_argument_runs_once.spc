// Both inputs must show the same random number.
// expect: same = 100
fn random(num a, num b) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_random", "FROM", a, "TO", b); }
fn difference(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_subtract", "NUM1", n, "NUM2", n); }
on started {
    num same = 0;
    num i = 0;
    while (i < 100) {
        if (difference(random(1, 1000000)) == 0) { same = same + 1; }
        i = i + 1;
    }
}
