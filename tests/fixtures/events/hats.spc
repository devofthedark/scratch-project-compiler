// Each event becomes a script of its own. Nothing needs an order here, so `on started` is the green flag.
let lives = 3;
let name = "cat";
let alive = true;
on key_pressed("space") { change_y_by(10); }
on clicked { let n = lives; lives = n - 1; }
on clicked { let n = 0; }
on received("game over") { alive = false; stop_other_scripts(); hide_sprite(); }
on backdrop("night") { say("Zzz"); }
on started { say(name); }
on cloned { delete_clone(); move_steps(1); }
on received("quit") { if (alive) { stop_all(); say("never"); } delete_clone(); }
on key_pressed("q") { send("quit"); send_and_wait("game over"); }
on received("empty") { }
