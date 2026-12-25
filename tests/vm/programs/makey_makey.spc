// The events of a Makey Makey. Its keys repeat while they are down, so the number of times is not checked.
// actions: hold ArrowUp, hold g, hold ArrowLeft, hold ArrowRight, hold a
// expect: up = true, g = true, space = false, code = true, other = false
let up = false;
let g = false;
let space = false;
let code = false;
let other = false;

on makey_key_pressed("up arrow") { up = true; }
on makey_key_pressed("g") { g = true; }
on makey_key_pressed("space") { space = true; }
on makey_code_pressed("left right a") { code = true; }
on makey_code_pressed("left right b") { other = true; }
