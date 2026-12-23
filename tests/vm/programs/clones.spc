// Clones start with a copy of the sprite's variables, and change only their own.
// expect: total = 111, cat.id = 3, cat.kept_going = 1, gone = 3
let total = 0;
let gone = 0;
//// sprite cat
let id = 0;
let kept_going = 0;
fn count_to(num n) -> num { let i = 0; while (i < n) { i = i + 1; } return i; }
on started {
    while (id < 3) { id = id + 1; create_clone(); }
    // Does nothing in the sprite itself.
    delete_clone();
    kept_going = 1;
}
on cloned {
    let mine = 1;
    if (id == 2) { mine = 10; }
    if (id == 3) { mine = 100; }
    id = count_to(id * 5);
    total = total + mine * (id / id);
    gone = gone + 1;
    delete_clone();
    gone = 1000;
}
