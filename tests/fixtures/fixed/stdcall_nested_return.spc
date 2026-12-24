fn round(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_round", "NUM", n); }
on started {
    num n = 1.5;
    num a = round(round(n) + 0.25);
}
