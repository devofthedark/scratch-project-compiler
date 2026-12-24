struct Point { num x; num y; }
fn f(Point p) [stdcall] { __scratch_stdcall_hook_void("motion_movesteps", "STEPS", p.x); }