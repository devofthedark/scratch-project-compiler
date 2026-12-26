// expect: debug output = script.spc:7: assert(n > 1) failed
// The function of the stage is in another file than the script of the sprite.
//
//
fn check_big(num n) {
    // A comment.
    assert(n   >
        1);
}

//// sprite cat
on started { check_big(2); check_big(1); }
