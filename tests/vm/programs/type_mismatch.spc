// Values of different types are never equal, but calls in the comparison still run, unless && or || skips them.
// expect: a = false, b = true, c = false, d = true, e = false, f = false, g = true, calls = 3, h = true, i = true

let calls = 0;
fn next() -> num { calls = calls + 1; return calls; }
fn same(num n, str s) -> bool { return n == s; }
fn is_one(num n) -> bool [stdcall] { return __scratch_stdcall_hook_return("operator_equals", "OPERAND1", n, "OPERAND2", 1); }
on started {
    let one = 1;
    let text = "1";
    let yes = true;
    let word = "true";
    let a = one == text;
    let b = one != text;
    let c = one == yes;
    let d = yes != word;
    let e = same(1, "1");
    let f = next() == "1";
    let g = next() != next();
    if (false && next() == "3") { }
    let h = __scratch_stdcall_hook_return("operator_join", "STRING1", "a", "STRING2", "b") == "ab";
    let i = is_one(one) == yes;
}
