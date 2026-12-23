fn r(num a, num b) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_random", "FROM", b, "TO", a); }
on started {
    num x = r(1, 2);
}
