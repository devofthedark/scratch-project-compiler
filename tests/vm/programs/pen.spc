// The pen of each sprite: up or down, size, color, saturation, brightness and transparency. A copy has
// its own.
// expect: cat.pen = down 7 60 100 80 25, dog.pen = up 1 50 100 100 0, turtle.pen = down 1200 0 0 100 0
on started { }
//// sprite cat
on started {
    erase_all();
    set_pen_color("#ff0000");
    set_pen_effect_to("color", 50);
    change_pen_effect_by("color", 10);
    set_pen_effect_to("brightness", 80);
    let which = join("trans", "parency");
    change_pen_effect_by(which, 25);
    set_pen_size(5);
    change_pen_size_by(2);
    pen_down();
    move_steps(10);
    create_clone();
}
on cloned { pen_up(); set_pen_size(50); stamp(); }
//// sprite dog
on started { set_pen_color("#00ffff"); pen_down(); move_to(10, 20); pen_up(); }
//// sprite turtle
on started { set_pen_color("#ffffff"); set_pen_size(5000); pen_down(); }
