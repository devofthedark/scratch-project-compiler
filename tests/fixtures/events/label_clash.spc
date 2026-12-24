// The function and the second script have the same label, but must not share the variable for the first result.
let n = 0;
fn next() -> num { n++; return n; }
fn clicked() -> num { let sum = next() + next(); sleep(1); return next() - next() * sum; }
on started { let a = clicked(); }
on clicked { sleep(1); let b = next() - next(); }
