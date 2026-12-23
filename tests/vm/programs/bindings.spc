// expect: cat.x = 33, cat.y = -7, cat.a = 3, cat.b = 5, cat.c = 1024, cat.d = 3, cat.e = 12
//// sprite cat
on started {
    move_to(1, 2);
    move_steps(10);
    move_steps(20);
    set_direction(180);
    move_steps(9);
    change_x_by(2);
    num a = round(round(2.6));
    num b = floor(5.9);
    num c = pow(2, 10);
    num d = sqrt(abs(-9));
    num e = apply_mathop("abs", -4) * ceil(2.1);
}
