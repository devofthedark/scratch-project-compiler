// The blocks of the music extension get the right numbers, from plain values and from ones that are worked out.
// expect: played = drum 3 0.05|drum 5 0.1|note 60 0.05|note 62.5 0.05|note 67 0.05, speed = 480, slowest = 20, fastest = 500
let speed = 0;
let slowest = 0;
let fastest = 0;

on started {
    set_tempo(400);
    change_tempo_by(80);
    speed = tempo();
    play_drum(3, 0.05);
    let next = 4;
    play_drum(next + 1, 0.1);
    rest(0.05);
    set_instrument(21);
    set_instrument(next);
    play_note(60, 0.05);
    play_note(62.5, 0.05);
    next = 67;
    play_note(next, 0.05);
    set_tempo(1);
    slowest = tempo();
    set_tempo(9999);
    fastest = tempo();
}
