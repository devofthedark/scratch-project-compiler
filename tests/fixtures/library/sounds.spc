// A menu shows the sound that is written out, and keeps an empty one under anything else.
fn play(str name) { play_sound(name); }
on started {
    play_sound("pop");
    play_sound(random(1, 3));
    play_sound_and_wait("pop");
    play_sound_and_wait(2);
    play("pop");
}
