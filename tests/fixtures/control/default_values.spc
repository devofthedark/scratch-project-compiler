const STEPS = 10;
fn walk(num steps = STEPS, str text = "Hi " + str(STEPS)) { move_steps(steps); say(text); move_steps(steps); }
on started { walk(); walk(3); walk(3, "x"); }
