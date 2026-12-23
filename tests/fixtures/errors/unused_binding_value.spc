fn r() -> num [stdcall] { return __scratch_stdcall_hook_return("operator_random", "FROM", 1, "TO", 2); }
on started {
    r();
}
