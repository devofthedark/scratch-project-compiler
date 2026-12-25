// Sprites share code that moves them through the functions of the stage. Each call moves the sprite that makes it.
// expect: cat.at = 13, dog.at = 26, dog.turned = 135, cat.copies = 1
fn walk(num steps) { move_steps(steps); }
fn walk_twice(num steps) { walk(steps); walk(steps); }
fn place(ref num x) { change_x_by(1); x = xpos(); }
fn split(ref num count) { create_clone(); count++; }
//// sprite cat
let at = 0;
let copies = 0;
on started { move_to(0, 0); set_direction(90); walk_twice(6); place(at); split(copies); }
//// sprite dog
let at = 0;
let turned = 0;
on started { move_to(5, 0); set_direction(90); walk_twice(10); place(at); turn_right_by(45); turned = direction(); }
