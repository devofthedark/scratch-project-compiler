// Calls in the condition have to run again before each check, which takes a loop.
let score = 0;
fn next() -> num { score++; return score; }
fn wait_for(num wanted) { wait_until(score >= wanted); }
on started {
    wait_until(score > 3 && mouse_down());
    wait_until(next() > 5);
    let done = false;
    wait_until(done);
    wait_until(!done);
    wait_for(2);
}
