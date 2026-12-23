// These names mean something to JavaScript, which Scratch is written in.
// expect: a = 7, constructor = 1, valueOf = 2, hasOwnProperty = 3

num valueOf = 2;
num a = 0;
fn toString() -> num { num isPrototypeOf = 7; return isPrototypeOf; }
fn valueOf() { a = toString(); }
on started {
    num constructor = 1;
    num hasOwnProperty = 3;
    valueOf();
}
