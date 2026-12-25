// The stage can have a `wait_until` of its own, which its functions and the sprites then use.
// expect: seen = 11
let seen = 0;
fn wait_until(num a) { seen += a; }
fn hold() { wait_until(5); }
on received("go") { hold(); }
//// sprite cat
on started { wait_until(1); hold(); send_and_wait("go"); }
