// Things the stage and sprites get from the library.
// expect: hour_ok = true, back = 1, cat.x = 40, cat.y = 5, cat.costume = costume1, cat.number = 1, cat.dog_x = 40, cat.far = 0, cat.key = false, cat.down = false, cat.near = false, cat.word = b, dog.loud = 30, dog.said = 1, cat.mine = 99
on started {
    let hour_ok = get_hour() >= 0 && get_hour() < 24;
    let back = backdrop_number();
}
//// sprite dog
on started {
    move_to(40, 5);
    set_volume(20);
    change_volume_by(10);
    let loud = volume();
    say_for("hi", 0);
    let said = 1;
}
//// sprite cat
fn floor(num n) -> num { return 99; }
on started {
    sleep(0);
    let who = "dog";
    move_to(who);
    let dog_x = x_of(who);
    let far = distance_to("dog");
    let costume = costume_name();
    switch_costume(1);
    switch_costume("costume1");
    let number = costume_number();
    let key = key_pressed("space");
    let down = mouse_down();
    let near = touching("dog");
    let word = letter_of(1, "abc");
    let mine = floor(1.5);
    think(number);
    go_to_front();
    go_backward(1);
    point_towards("dog");
    clear_visual_effects();
}
