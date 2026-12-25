on started {
    set_pen_color(rgb(red: 255, green: 0, blue: xpos()));
    if (touching_color(rgb(0, 0, 0)) || starts_with(answer(), "a")) { say(letter_from_code(65)); }
    set_xpos(round(xpos(), 1));
    set_ypos(clamp(ypos(), lowest: -100, highest: 100));
}
