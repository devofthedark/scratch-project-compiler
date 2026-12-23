on started {
    let who = "dog";
    move_to(who);
    move_to("cat");
    move_to_mouse();
    switch_costume(2);
    let near = touching(join(who, 1));
    let key = key_pressed(who);
    let red = touching_color("#FF0000");
    let other = touching_color(who);
    say_for("hi", 2);
    think_for(3, 1);
    go_to_front();
    go_backward(2);
    let x = x_of("cat");
}
