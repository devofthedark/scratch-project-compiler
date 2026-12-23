fn b0(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_round", "NUM", x); }
fn b1(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b0(x), "NUM2", b0(x)); }
fn b2(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b1(x), "NUM2", b1(x)); }
fn b3(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b2(x), "NUM2", b2(x)); }
fn b4(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b3(x), "NUM2", b3(x)); }
fn b5(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b4(x), "NUM2", b4(x)); }
fn b6(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b5(x), "NUM2", b5(x)); }
fn b7(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b6(x), "NUM2", b6(x)); }
fn b8(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b7(x), "NUM2", b7(x)); }
fn b9(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b8(x), "NUM2", b8(x)); }
fn b10(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b9(x), "NUM2", b9(x)); }
fn b11(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b10(x), "NUM2", b10(x)); }
fn b12(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b11(x), "NUM2", b11(x)); }
fn b13(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b12(x), "NUM2", b12(x)); }
fn b14(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b13(x), "NUM2", b13(x)); }
fn b15(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b14(x), "NUM2", b14(x)); }
fn b16(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b15(x), "NUM2", b15(x)); }
fn b17(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b16(x), "NUM2", b16(x)); }
fn b18(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b17(x), "NUM2", b17(x)); }
fn b19(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b18(x), "NUM2", b18(x)); }
fn b20(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b19(x), "NUM2", b19(x)); }
fn b21(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b20(x), "NUM2", b20(x)); }
fn b22(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b21(x), "NUM2", b21(x)); }
fn b23(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b22(x), "NUM2", b22(x)); }
fn b24(num x) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", b23(x), "NUM2", b23(x)); }
on started {
    num a = b24(1);
    num b = b0(1);
}
