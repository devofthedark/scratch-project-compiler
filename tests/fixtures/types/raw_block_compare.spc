// Nothing says which type a raw block has, so it can be compared with anything.
on started {
    let n = 4;
    let a = __scratch_stdcall_hook_return("sensing_answer") == "4";
    let b = __scratch_stdcall_hook_return("sensing_answer") == n;
    let c = __scratch_stdcall_hook_return("sensing_answer") != true;
}
