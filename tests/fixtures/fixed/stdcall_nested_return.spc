fn round(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_round", "NUM", n); }
on started {
    num a = round(round(1.5) + 0.25);
}
