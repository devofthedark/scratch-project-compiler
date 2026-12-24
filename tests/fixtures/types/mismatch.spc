fn four() -> num { let result = 4; return result; }
on started {
    let a = 4;
    let b = "4";
    let c = a == b;
    let d = a != b;
    let e = four() == "4";
    let f = __scratch_stdcall_hook_return("sensing_answer") == "4";
}
