// The stage plays its sounds one after the other. Then the sprite starts one, and does not wait for it to end.
// sounds: b.wav, a.mp3, cat/meow.wav, cat/purr.mp3
// expect: played = a|/a|b|/b|meow|purr|/meow|/purr|a|/a, cat.done = 1
on started {
    play_sound_and_wait("a");
    // Sounds also have numbers, in alphabetical order.
    play_sound_and_wait(2);
    send_and_wait("next");
    // This is a sound of the sprite, so the stage has none with this name.
    play_sound_and_wait("purr");
    play_sound_and_wait(join("", "a"));
}
//// sprite cat
let done = 0;
on received("next") {
    play_sound("meow");
    play_sound_and_wait("purr");
    done = 1;
}
