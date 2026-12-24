// Every copy of a function marked `[no_refresh]` runs at once. The ones it calls keep their own setting.
fn step() { move_steps(1); }
fn walk(num steps) [no_refresh] {
    for (let i = 0; i < steps; i++) { step(); }
}
fn double(num n) -> num [no_refresh] { let result = n * 2; return result; }
on started { walk(double(5)); }
on clicked { walk(3); }
