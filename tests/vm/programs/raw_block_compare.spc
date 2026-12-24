// A raw Scratch block can be compared with any type. If that is not text, only digits have to match.
// expect: a = true, b = true, c = false, d = true, e = false, f = true
fn is_one(num n) -> bool [stdcall] { return __scratch_stdcall_hook_return("operator_equals", "OPERAND1", n, "OPERAND2", 1); }
on started {
    let one = 1;
    let yes = true;
    let a = __scratch_stdcall_hook_return("operator_join", "STRING1", "a", "STRING2", "b") == "ab";
    let b = is_one(one) == yes;
    let c = __scratch_stdcall_hook_return("operator_join", "STRING1", "a", "STRING2", "b") == "aB";
    let d = __scratch_stdcall_hook_return("operator_join", "STRING1", "1", "STRING2", "2") == 12;
    let e = 13 == __scratch_stdcall_hook_return("operator_join", "STRING1", "1", "STRING2", "2");
    let f = __scratch_stdcall_hook_return("operator_join", "STRING1", "tr", "STRING2", "ue") == yes;
}
