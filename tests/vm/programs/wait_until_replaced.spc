// The functions of the stage do not know the `wait_until` of a sprite, and still wait.
// expect: ready = true, cat.own = 2, cat.after = true
let ready = false;
fn hold() { wait_until(ready); }
on started { sleep(0.1); ready = true; }
//// sprite cat
let own = 0;
let after = false;
fn wait_until(num a) { own = a; }
on started { wait_until(2); hold(); after = ready; }
