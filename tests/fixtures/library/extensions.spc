// Blocks of extensions, with values that are written out and ones that are worked out.
let number = 3;
let language = "fr";
on started {
    play_note(60, 0.5);
    play_note(number, 0.5);
    play_drum(number + 1, 1);
    set_instrument(2 * 2);
    change_tempo_by(-10);
    speak(number);
    set_voice("KITTEN");
    set_speech_language(language);
    language = translate("hello", language);
    turn_video("off");
    number = video_motion() + video_direction_on_stage();
    switch_backdrop_and_wait("backdrop1");
    switch_backdrop_and_wait(number);
}
