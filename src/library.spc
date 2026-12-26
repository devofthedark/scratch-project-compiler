// The functions that every script can use. The compiler checks this file before the script.
//
// Functions with [stdcall] become the Scratch block itself. The others become custom blocks, and only in the scripts
// that use them. A function in a script hides one from here with the same name and parameter types.

// Motion

fn move_steps(num steps) [stdcall] {
    __scratch_stdcall_hook_void("motion_movesteps", "STEPS", steps);
}

fn turn_right_by(num angle) [stdcall] {
    __scratch_stdcall_hook_void("motion_turnright", "DEGREES", angle);
}

fn turn_left_by(num angle) [stdcall] {
    __scratch_stdcall_hook_void("motion_turnleft", "DEGREES", angle);
}

fn move_to(num x, num y) [stdcall] {
    __scratch_stdcall_hook_void("motion_gotoxy", "X", x, "Y", y);
}

fn move_to(str sprite) [stdcall] {
    __scratch_stdcall_hook_void("motion_goto", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_goto_menu", "TO", sprite);
}

fn move_to_random() [stdcall] {
    __scratch_stdcall_hook_void("motion_goto", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_goto_menu", "TO", "_random_");
}

fn move_to_mouse() [stdcall] {
    __scratch_stdcall_hook_void("motion_goto", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_goto_menu", "TO", "_mouse_");
}

fn glide_to(num x, num y, num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glidesecstoxy", "X", x, "Y", y, "SECS", time);
}

fn glide_to(str sprite, num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glideto", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_glideto_menu", "TO", sprite, "SECS", time);
}

fn glide_to_random(num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glideto", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_glideto_menu", "TO", "_random_", "SECS", time);
}

fn glide_to_mouse(num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glideto", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_glideto_menu", "TO", "_mouse_", "SECS", time);
}

fn set_direction(num angle) [stdcall] {
    __scratch_stdcall_hook_void("motion_pointindirection", "DIRECTION", angle);
}

fn point_towards(str sprite) [stdcall] {
    __scratch_stdcall_hook_void("motion_pointtowards", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_pointtowards_menu", "TOWARDS", sprite);
}

fn point_towards_random() [stdcall] {
    __scratch_stdcall_hook_void("motion_pointtowards", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_pointtowards_menu", "TOWARDS", "_random_");
}

fn point_towards_mouse() [stdcall] {
    __scratch_stdcall_hook_void("motion_pointtowards", "FIELD_BEGIN", "FIELD_END", "inputs", "motion_pointtowards_menu", "TOWARDS", "_mouse_");
}

fn change_x_by(num dx) [stdcall] {
    __scratch_stdcall_hook_void("motion_changexby", "DX", dx);
}

fn change_y_by(num dy) [stdcall] {
    __scratch_stdcall_hook_void("motion_changeyby", "DY", dy);
}

fn set_xpos(num x) [stdcall] {
    __scratch_stdcall_hook_void("motion_setx", "X", x);
}

fn set_ypos(num y) [stdcall] {
    __scratch_stdcall_hook_void("motion_sety", "Y", y);
}

fn if_on_edge_bounce() [stdcall] {
    __scratch_stdcall_hook_void("motion_ifonedgebounce");
}

fn set_rotation_style(str style) [stdcall] {
    __scratch_stdcall_hook_void("motion_setrotationstyle", "FIELD_BEGIN", "left-right", "don't rotate", "all around", "FIELD_END", "fields", "STYLE", style);
}

fn xpos() -> num [stdcall] {
    return __scratch_stdcall_hook_return("motion_xposition");
}

fn ypos() -> num [stdcall] {
    return __scratch_stdcall_hook_return("motion_yposition");
}

fn direction() -> num [stdcall] {
    return __scratch_stdcall_hook_return("motion_direction");
}

// Looks

fn say(str message) [stdcall] {
    __scratch_stdcall_hook_void("looks_say", "MESSAGE", message);
}

fn say_for(str message, num time) [stdcall] {
    __scratch_stdcall_hook_void("looks_sayforsecs", "MESSAGE", message, "SECS", time);
}

fn think(str message) [stdcall] {
    __scratch_stdcall_hook_void("looks_think", "MESSAGE", message);
}

fn think_for(str message, num time) [stdcall] {
    __scratch_stdcall_hook_void("looks_thinkforsecs", "MESSAGE", message, "SECS", time);
}

fn say(num message) [stdcall] {
    __scratch_stdcall_hook_void("looks_say", "MESSAGE", message);
}

fn say_for(num message, num time) [stdcall] {
    __scratch_stdcall_hook_void("looks_sayforsecs", "MESSAGE", message, "SECS", time);
}

fn think(num message) [stdcall] {
    __scratch_stdcall_hook_void("looks_think", "MESSAGE", message);
}

fn think_for(num message, num time) [stdcall] {
    __scratch_stdcall_hook_void("looks_thinkforsecs", "MESSAGE", message, "SECS", time);
}

fn switch_costume(str name) [stdcall] {
    __scratch_stdcall_hook_void("looks_switchcostumeto", "FIELD_BEGIN", "FIELD_END", "inputs", "looks_costume", "COSTUME", name);
}

fn switch_costume(num number) [stdcall] {
    __scratch_stdcall_hook_void("looks_switchcostumeto", "FIELD_BEGIN", "FIELD_END", "inputs", "looks_costume", "COSTUME", number);
}

fn switch_to_next_costume() [stdcall] {
    __scratch_stdcall_hook_void("looks_nextcostume");
}

fn costume_number() -> num [stdcall] {
    return __scratch_stdcall_hook_return("looks_costumenumbername", "FIELD_BEGIN", "number", "FIELD_END", "fields", "NUMBER_NAME", "number");
}

fn costume_name() -> str [stdcall] {
    return __scratch_stdcall_hook_return("looks_costumenumbername", "FIELD_BEGIN", "name", "FIELD_END", "fields", "NUMBER_NAME", "name");
}

fn switch_backdrop(str name) [stdcall] {
    __scratch_stdcall_hook_void("looks_switchbackdropto", "FIELD_BEGIN", "FIELD_END", "inputs", "looks_backdrops", "BACKDROP", name);
}

fn switch_backdrop(num number) [stdcall] {
    __scratch_stdcall_hook_void("looks_switchbackdropto", "FIELD_BEGIN", "FIELD_END", "inputs", "looks_backdrops", "BACKDROP", number);
}

fn switch_backdrop_and_wait(str name) [stdcall] {
    __scratch_stdcall_hook_void("looks_switchbackdroptoandwait", "FIELD_BEGIN", "FIELD_END", "inputs", "looks_backdrops", "BACKDROP", name);
}

fn switch_backdrop_and_wait(num number) [stdcall] {
    __scratch_stdcall_hook_void("looks_switchbackdroptoandwait", "FIELD_BEGIN", "FIELD_END", "inputs", "looks_backdrops", "BACKDROP", number);
}

fn switch_to_next_backdrop() [stdcall] {
    __scratch_stdcall_hook_void("looks_nextbackdrop");
}

fn backdrop_number() -> num [stdcall] {
    return __scratch_stdcall_hook_return("looks_backdropnumbername", "FIELD_BEGIN", "number", "FIELD_END", "fields", "NUMBER_NAME", "number");
}

fn backdrop_name() -> str [stdcall] {
    return __scratch_stdcall_hook_return("looks_backdropnumbername", "FIELD_BEGIN", "name", "FIELD_END", "fields", "NUMBER_NAME", "name");
}

fn change_size_by(num dsize) [stdcall] {
    __scratch_stdcall_hook_void("looks_changesizeby", "CHANGE", dsize);
}

fn set_size(num new_size) [stdcall] {
    __scratch_stdcall_hook_void("looks_setsizeto", "SIZE", new_size);
}

fn size() -> num [stdcall] {
    return __scratch_stdcall_hook_return("looks_size");
}

fn change_visual_effect_by(str effect, num delta) [stdcall] {
    __scratch_stdcall_hook_void("looks_changeeffectby", "FIELD_BEGIN", "COLOR", "FISHEYE", "WHIRL", "PIXELATE", "MOSAIC", "BRIGHTNESS", "GHOST", "FIELD_END", "fields", "EFFECT", effect, "CHANGE", delta);
}

fn set_visual_effect_to(str effect, num strength) [stdcall] {
    __scratch_stdcall_hook_void("looks_seteffectto", "FIELD_BEGIN", "COLOR", "FISHEYE", "WHIRL", "PIXELATE", "MOSAIC", "BRIGHTNESS", "GHOST", "FIELD_END", "fields", "EFFECT", effect, "VALUE", strength);
}

fn clear_visual_effects() [stdcall] {
    __scratch_stdcall_hook_void("looks_cleargraphiceffects");
}

fn show_sprite() [stdcall] {
    __scratch_stdcall_hook_void("looks_show");
}

fn hide_sprite() [stdcall] {
    __scratch_stdcall_hook_void("looks_hide");
}

fn go_to_front() [stdcall] {
    __scratch_stdcall_hook_void("looks_gotofrontback", "FIELD_BEGIN", "front", "FIELD_END", "fields", "FRONT_BACK", "front");
}

fn go_to_back() [stdcall] {
    __scratch_stdcall_hook_void("looks_gotofrontback", "FIELD_BEGIN", "back", "FIELD_END", "fields", "FRONT_BACK", "back");
}

fn go_forward(num layers) [stdcall] {
    __scratch_stdcall_hook_void("looks_goforwardbackwardlayers", "FIELD_BEGIN", "forward", "FIELD_END", "fields", "FORWARD_BACKWARD", "forward", "NUM", layers);
}

fn go_backward(num layers) [stdcall] {
    __scratch_stdcall_hook_void("looks_goforwardbackwardlayers", "FIELD_BEGIN", "backward", "FIELD_END", "fields", "FORWARD_BACKWARD", "backward", "NUM", layers);
}

// Pen

fn pen_down() [stdcall] {
    __scratch_stdcall_hook_void("pen_penDown");
}

fn pen_up() [stdcall] {
    __scratch_stdcall_hook_void("pen_penUp");
}

fn stamp() [stdcall] {
    __scratch_stdcall_hook_void("pen_stamp");
}

fn erase_all() [stdcall] {
    __scratch_stdcall_hook_void("pen_clear");
}

fn set_pen_color(str color) [stdcall] {
    __scratch_stdcall_hook_void("pen_setPenColorToColor", "COLOR", color);
}

fn set_pen_effect_to(str effect, num value) [stdcall] {
    __scratch_stdcall_hook_void("pen_setPenColorParamTo", "FIELD_BEGIN", "color", "saturation", "brightness", "transparency", "FIELD_END", "inputs", "pen_menu_colorParam", "COLOR_PARAM", effect, "VALUE", value);
}

fn change_pen_effect_by(str effect, num delta) [stdcall] {
    __scratch_stdcall_hook_void("pen_changePenColorParamBy", "FIELD_BEGIN", "color", "saturation", "brightness", "transparency", "FIELD_END", "inputs", "pen_menu_colorParam", "COLOR_PARAM", effect, "VALUE", delta);
}

fn set_pen_size(num size) [stdcall] {
    __scratch_stdcall_hook_void("pen_setPenSizeTo", "SIZE", size);
}

fn change_pen_size_by(num delta) [stdcall] {
    __scratch_stdcall_hook_void("pen_changePenSizeBy", "SIZE", delta);
}

// Sound

fn play_sound(str name) [stdcall] {
    __scratch_stdcall_hook_void("sound_play", "FIELD_BEGIN", "FIELD_END", "inputs", "sound_sounds_menu", "SOUND_MENU", name);
}

fn play_sound(num number) [stdcall] {
    __scratch_stdcall_hook_void("sound_play", "FIELD_BEGIN", "FIELD_END", "inputs", "sound_sounds_menu", "SOUND_MENU", number);
}

fn play_sound_and_wait(str name) [stdcall] {
    __scratch_stdcall_hook_void("sound_playuntildone", "FIELD_BEGIN", "FIELD_END", "inputs", "sound_sounds_menu", "SOUND_MENU", name);
}

fn play_sound_and_wait(num number) [stdcall] {
    __scratch_stdcall_hook_void("sound_playuntildone", "FIELD_BEGIN", "FIELD_END", "inputs", "sound_sounds_menu", "SOUND_MENU", number);
}

fn stop_all_sounds() [stdcall] {
    __scratch_stdcall_hook_void("sound_stopallsounds");
}

fn change_sound_effect_by(str effect, num delta) [stdcall] {
    __scratch_stdcall_hook_void("sound_changeeffectby", "FIELD_BEGIN", "PITCH", "PAN", "FIELD_END", "fields", "EFFECT", effect, "VALUE", delta);
}

fn set_sound_effect_to(str effect, num value) [stdcall] {
    __scratch_stdcall_hook_void("sound_seteffectto", "FIELD_BEGIN", "PITCH", "PAN", "FIELD_END", "fields", "EFFECT", effect, "VALUE", value);
}

fn clear_sound_effects() [stdcall] {
    __scratch_stdcall_hook_void("sound_cleareffects");
}

fn change_volume_by(num volume) [stdcall] {
    __scratch_stdcall_hook_void("sound_changevolumeby", "VOLUME", volume);
}

fn set_volume(num volume) [stdcall] {
    __scratch_stdcall_hook_void("sound_setvolumeto", "VOLUME", volume);
}

fn volume() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sound_volume");
}

// Music

fn play_note(num note, num beats) [stdcall] {
    __scratch_stdcall_hook_void("music_playNoteForBeats", "FIELD_BEGIN", "FIELD_END", "inputs", "note", "NOTE", note, "BEATS", beats);
}

fn play_drum(num drum, num beats) [stdcall] {
    __scratch_stdcall_hook_void("music_playDrumForBeats", "FIELD_BEGIN", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "FIELD_END", "inputs", "music_menu_DRUM", "DRUM", drum, "BEATS", beats);
}

fn rest(num beats) [stdcall] {
    __scratch_stdcall_hook_void("music_restForBeats", "BEATS", beats);
}

fn set_instrument(num instrument) [stdcall] {
    __scratch_stdcall_hook_void("music_setInstrument", "FIELD_BEGIN", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "FIELD_END", "inputs", "music_menu_INSTRUMENT", "INSTRUMENT", instrument);
}

fn set_tempo(num tempo) [stdcall] {
    __scratch_stdcall_hook_void("music_setTempo", "TEMPO", tempo);
}

fn change_tempo_by(num delta) [stdcall] {
    __scratch_stdcall_hook_void("music_changeTempo", "TEMPO", delta);
}

fn tempo() -> num [stdcall] {
    return __scratch_stdcall_hook_return("music_getTempo");
}

// Speech and languages

fn speak(str words) [stdcall] {
    __scratch_stdcall_hook_void("text2speech_speakAndWait", "WORDS", words);
}

fn speak(num words) [stdcall] {
    __scratch_stdcall_hook_void("text2speech_speakAndWait", "WORDS", words);
}

fn set_voice(str voice) [stdcall] {
    __scratch_stdcall_hook_void("text2speech_setVoice", "FIELD_BEGIN", "ALTO", "TENOR", "SQUEAK", "GIANT", "KITTEN", "FIELD_END", "inputs", "text2speech_menu_voices", "VOICE", voice);
}

fn set_speech_language(str language) [stdcall] {
    __scratch_stdcall_hook_void("text2speech_setLanguage", "FIELD_BEGIN", "ar", "zh-cn", "da", "nl", "en", "fr", "de", "hi", "is", "it", "ja", "ko", "nb", "pl", "pt-br", "pt", "ro", "ru", "es", "es-419", "sv", "tr", "cy", "FIELD_END", "inputs", "text2speech_menu_languages", "LANGUAGE", language);
}

fn translate(str words, str language) -> str [stdcall] {
    return __scratch_stdcall_hook_return("translate_getTranslate", "WORDS", words, "FIELD_BEGIN", "am", "ar", "az", "eu", "bg", "ca", "zh-cn", "zh-tw", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "gl", "de", "el", "he", "hu", "is", "id", "ga", "it", "ja", "ko", "ckb", "lv", "lt", "mi", "nb", "fa", "pl", "pt", "ro", "ru", "gd", "sr", "sk", "sl", "es", "sv", "th", "tr", "uk", "vi", "cy", "zu", "FIELD_END", "inputs", "translate_menu_languages", "LANGUAGE", language);
}

fn viewer_language() -> str [stdcall] {
    return __scratch_stdcall_hook_return("translate_getViewerLanguage");
}

// Video

fn turn_video(str state) [stdcall] {
    __scratch_stdcall_hook_void("videoSensing_videoToggle", "FIELD_BEGIN", "on", "off", "on-flipped", "FIELD_END", "inputs", "videoSensing_menu_VIDEO_STATE", "VIDEO_STATE", state);
}

fn set_video_transparency(num percent) [stdcall] {
    __scratch_stdcall_hook_void("videoSensing_setVideoTransparency", "TRANSPARENCY", percent);
}

fn video_motion() -> num [stdcall] {
    return __scratch_stdcall_hook_return("videoSensing_videoOn", "FIELD_BEGIN", "motion", "direction", "FIELD_END", "inputs", "videoSensing_menu_ATTRIBUTE", "ATTRIBUTE", "motion", "FIELD_BEGIN", "this sprite", "Stage", "FIELD_END", "inputs", "videoSensing_menu_SUBJECT", "SUBJECT", "this sprite");
}

fn video_direction() -> num [stdcall] {
    return __scratch_stdcall_hook_return("videoSensing_videoOn", "FIELD_BEGIN", "motion", "direction", "FIELD_END", "inputs", "videoSensing_menu_ATTRIBUTE", "ATTRIBUTE", "direction", "FIELD_BEGIN", "this sprite", "Stage", "FIELD_END", "inputs", "videoSensing_menu_SUBJECT", "SUBJECT", "this sprite");
}

fn video_motion_on_stage() -> num [stdcall] {
    return __scratch_stdcall_hook_return("videoSensing_videoOn", "FIELD_BEGIN", "motion", "direction", "FIELD_END", "inputs", "videoSensing_menu_ATTRIBUTE", "ATTRIBUTE", "motion", "FIELD_BEGIN", "this sprite", "Stage", "FIELD_END", "inputs", "videoSensing_menu_SUBJECT", "SUBJECT", "Stage");
}

fn video_direction_on_stage() -> num [stdcall] {
    return __scratch_stdcall_hook_return("videoSensing_videoOn", "FIELD_BEGIN", "motion", "direction", "FIELD_END", "inputs", "videoSensing_menu_ATTRIBUTE", "ATTRIBUTE", "direction", "FIELD_BEGIN", "this sprite", "Stage", "FIELD_END", "inputs", "videoSensing_menu_SUBJECT", "SUBJECT", "Stage");
}

// Control

fn sleep(num secs) [stdcall] {
    __scratch_stdcall_hook_void("control_wait", "DURATION", secs);
}

fn create_clone() [stdcall] {
    __scratch_stdcall_hook_void("control_create_clone_of", "FIELD_BEGIN", "FIELD_END", "inputs", "control_create_clone_of_menu", "CLONE_OPTION", "_myself_");
}

fn create_clone_of(str sprite) [stdcall] {
    __scratch_stdcall_hook_void("control_create_clone_of", "FIELD_BEGIN", "FIELD_END", "inputs", "control_create_clone_of_menu", "CLONE_OPTION", sprite);
}

fn delete_clone() [stdcall] {
    __scratch_stdcall_hook_void("control_delete_this_clone");
}

fn stop_all() [stdcall] {
    __scratch_stdcall_hook_void("control_stop", "FIELD_BEGIN", "all", "FIELD_END", "fields", "STOP_OPTION", "all");
}

fn stop_other_scripts() [stdcall] {
    __scratch_stdcall_hook_void("control_stop", "FIELD_BEGIN", "other scripts in sprite", "FIELD_END", "fields", "STOP_OPTION", "other scripts in sprite");
}

// Messages

fn send(str message) [stdcall] {
    __scratch_stdcall_hook_void("event_broadcast", "BROADCAST_INPUT", message);
}

fn send_and_wait(str message) [stdcall] {
    __scratch_stdcall_hook_void("event_broadcastandwait", "BROADCAST_INPUT", message);
}

// Sensing

fn touching(str sprite) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_touchingobject", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_touchingobjectmenu", "TOUCHINGOBJECTMENU", sprite);
}

fn touching_mouse() -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_touchingobject", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_touchingobjectmenu", "TOUCHINGOBJECTMENU", "_mouse_");
}

fn touching_edge() -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_touchingobject", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_touchingobjectmenu", "TOUCHINGOBJECTMENU", "_edge_");
}

fn touching_color(str color) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_touchingcolor", "COLOR", color);
}

fn color_touching_color(str own, str other) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_coloristouchingcolor", "COLOR", own, "COLOR2", other);
}

fn distance_to(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_distanceto", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_distancetomenu", "DISTANCETOMENU", sprite);
}

fn distance_to_mouse() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_distanceto", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_distancetomenu", "DISTANCETOMENU", "_mouse_");
}

fn ask_wait(str question) [stdcall] {
    __scratch_stdcall_hook_void("sensing_askandwait", "QUESTION", question);
}

fn answer() -> str [stdcall] {
    return __scratch_stdcall_hook_return("sensing_answer");
}

// Asks again until the answer is a number.
fn ask_number(str question) -> num {
    ask_wait(question);
    while (!is_num(answer())) {
        ask_wait(question);
    }
    return num(answer());
}

fn key_pressed(str key) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_keypressed", "FIELD_BEGIN", "space", "up arrow", "down arrow", "right arrow", "left arrow", "enter", "any", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "FIELD_END", "inputs", "sensing_keyoptions", "KEY_OPTION", key);
}

fn mouse_down() -> bool [stdcall] {
    return __scratch_stdcall_hook_return("sensing_mousedown");
}

fn mouse_x() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_mousex");
}

fn mouse_y() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_mousey");
}

fn set_drag_mode(str mode) [stdcall] {
    __scratch_stdcall_hook_void("sensing_setdragmode", "FIELD_BEGIN", "draggable", "not draggable", "FIELD_END", "fields", "DRAG_MODE", mode);
}

fn set_draggable() [stdcall] {
    __scratch_stdcall_hook_void("sensing_setdragmode", "FIELD_BEGIN", "draggable", "FIELD_END", "fields", "DRAG_MODE", "draggable");
}

fn set_not_draggable() [stdcall] {
    __scratch_stdcall_hook_void("sensing_setdragmode", "FIELD_BEGIN", "not draggable", "FIELD_END", "fields", "DRAG_MODE", "not draggable");
}

fn loudness() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_loudness");
}

fn timer_time() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_timer");
}

fn reset_timer() [stdcall] {
    __scratch_stdcall_hook_void("sensing_resettimer");
}

fn x_of(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "x position", "FIELD_END", "fields", "PROPERTY", "x position", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn y_of(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "y position", "FIELD_END", "fields", "PROPERTY", "y position", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn direction_of(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "direction", "FIELD_END", "fields", "PROPERTY", "direction", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn size_of(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "size", "FIELD_END", "fields", "PROPERTY", "size", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn volume_of(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "volume", "FIELD_END", "fields", "PROPERTY", "volume", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn costume_number_of(str sprite) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "costume #", "FIELD_END", "fields", "PROPERTY", "costume #", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn costume_name_of(str sprite) -> str [stdcall] {
    return __scratch_stdcall_hook_return("sensing_of", "FIELD_BEGIN", "costume name", "FIELD_END", "fields", "PROPERTY", "costume name", "FIELD_BEGIN", "FIELD_END", "inputs", "sensing_of_object_menu", "OBJECT", sprite);
}

fn get_time_property(str property) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "YEAR", "MONTH", "DATE", "DAYOFWEEK", "HOUR", "MINUTE", "SECOND", "FIELD_END", "fields", "CURRENTMENU", property);
}

fn get_year() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "YEAR", "FIELD_END", "fields", "CURRENTMENU", "YEAR");
}

fn get_month() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "MONTH", "FIELD_END", "fields", "CURRENTMENU", "MONTH");
}

fn get_day() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "DATE", "FIELD_END", "fields", "CURRENTMENU", "DATE");
}

fn get_dayofweek() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "DAYOFWEEK", "FIELD_END", "fields", "CURRENTMENU", "DAYOFWEEK");
}

fn get_hour() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "HOUR", "FIELD_END", "fields", "CURRENTMENU", "HOUR");
}

fn get_minute() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "MINUTE", "FIELD_END", "fields", "CURRENTMENU", "MINUTE");
}

fn get_second() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "SECOND", "FIELD_END", "fields", "CURRENTMENU", "SECOND");
}

// Days since the start of 2000.
fn time() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_dayssince2000");
}

fn get_username() -> str [stdcall] {
    return __scratch_stdcall_hook_return("sensing_username");
}

// Operators

fn random(num a, num b) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_random", "FROM", a, "TO", b);
}

// Scratch gives a number with decimals if one of the limits is written with a `.`, but variables lose that.
fn random_decimal(num a, num b) -> num {
    return a + (b - a) * random(0.0, 1.0);
}

fn round(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_round", "NUM", n);
}

fn length(str text) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_length", "STRING", text);
}

// Scratch counts letters from 1, but everything in a script counts from 0.
fn letter_of(num position, str text) -> str [stdcall] {
    return __scratch_stdcall_hook_return("operator_letter_of", "LETTER", position + 1, "STRING", text);
}

// Scratch's own block for this ignores upper and lower case. The compiler uses it if one of the texts has neither.
fn contains(str text, str part) -> bool {
    let last = length(text) - length(part);
    for (let start = 0; start <= last; start++) {
        let same = 0;
        while (same < length(part) && letter_of(start + same, text) == letter_of(same, part)) {
            same++;
        }
        if (same == length(part)) {
            return true;
        }
    }
    return false;
}

fn contains_ignoring_case(str text, str part) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("operator_contains", "STRING1", text, "STRING2", part);
}

// Scratch takes "07" and "7" for the same number, but never takes text that starts with this letter for one.
fn equals_ignoring_case(str text, str other) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("operator_equals", "OPERAND1", "x" + text, "OPERAND2", "x" + other);
}

// Alphabetical order. With this letter in front, Scratch never compares the texts as numbers.
fn comes_before(str text, str other) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("operator_lt", "OPERAND1", "x" + text, "OPERAND2", "x" + other);
}

// Like `slice` for lists, without the letter at `end`.
fn substring(str text, num first, num end) -> str {
    let result = "";
    for (let i = first; i < end && i < length(text); i++) {
        result += letter_of(i, text);
    }
    return result;
}

fn position_of(str text, str part) -> num {
    let last = length(text) - length(part);
    for (let start = 0; start <= last; start++) {
        let same = 0;
        while (same < length(part) && letter_of(start + same, text) == letter_of(same, part)) {
            same++;
        }
        if (same == length(part)) {
            return start;
        }
    }
    return -1;
}

fn starts_with(str text, str part) -> bool {
    let same = 0;
    while (same < length(part) && letter_of(same, text) == letter_of(same, part)) {
        same++;
    }
    return same == length(part);
}

fn ends_with(str text, str part) -> bool {
    let start = length(text) - length(part);
    let same = 0;
    while (same < length(part) && letter_of(start + same, text) == letter_of(same, part)) {
        same++;
    }
    return same == length(part);
}

fn repeat_text(str text, num count) -> str {
    let result = "";
    repeat (count) {
        result += text;
    }
    return result;
}

fn replace(str text, str old, str new) -> str {
    let result = "";
    let i = 0;
    while (i < length(text)) {
        let same = 0;
        while (same < length(old) && letter_of(i + same, text) == letter_of(same, old)) {
            same++;
        }
        if (same > 0 && same == length(old)) {
            result += new;
            i += same;
        } else {
            result += letter_of(i, text);
            i++;
        }
    }
    return result;
}

// Without a separator, every letter is a part.
fn split(str text, str separator) -> str[] {
    str[] parts = [];
    let part = "";
    let i = 0;
    while (i < length(text)) {
        let same = 0;
        while (same < length(separator) && letter_of(i + same, text) == letter_of(same, separator)) {
            same++;
        }
        if (length(separator) == 0) {
            add(parts, letter_of(i, text));
            i++;
        } else if (same == length(separator)) {
            add(parts, part);
            part = "";
            i += same;
        } else {
            part += letter_of(i, text);
            i++;
        }
    }
    if (length(separator) > 0) {
        add(parts, part);
    }
    return parts;
}

fn trim(str text) -> str {
    let first = 0;
    let end = length(text);
    while (first < end && contains_ignoring_case(" \t\r\n", letter_of(first, text))) {
        first++;
    }
    while (end > first && contains_ignoring_case(" \t\r\n", letter_of(end - 1, text))) {
        end--;
    }
    return substring(text, first, end);
}

// Changes one letter after the other. The three functions with `__` read the lists that the compiler adds for this.
fn to_lowercase(str text) -> str {
    let result = "";
    for (let i = 0; i < length(text); i++) {
        let letter = letter_of(i, text);
        let place = __place_in_alphabet(letter);
        if (place > 0) {
            letter = __lower_letter(place);
        }
        result += letter;
    }
    return result;
}

fn to_uppercase(str text) -> str {
    let result = "";
    for (let i = 0; i < length(text); i++) {
        let letter = letter_of(i, text);
        let place = __place_in_alphabet(letter);
        if (place > 0) {
            letter = __upper_letter(place);
        }
        result += letter;
    }
    return result;
}

// Scratch has no block for these. The text has the letters with the codes 32 to 126, in that order.
fn letter_from_code(num code) -> str [stdcall] {
    return __scratch_stdcall_hook_return("operator_letter_of", "LETTER", code - 31, "STRING", " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~");
}

fn code_of(str letter) -> num {
    let first = letter_of(0, letter);
    for (let code = 32; code < 127; code++) {
        if (letter_from_code(code) == first) {
            return code;
        }
    }
    return 0;
}

fn min(num a, num b) -> num {
    if (a < b) {
        return a;
    }
    return b;
}

fn max(num a, num b) -> num {
    if (a > b) {
        return a;
    }
    return b;
}

fn clamp(num n, num lowest, num highest) -> num {
    if (n < lowest) {
        return lowest;
    }
    if (n > highest) {
        return highest;
    }
    return n;
}

fn sign(num n) -> num {
    if (n > 0) {
        return 1;
    }
    if (n < 0) {
        return -1;
    }
    return 0;
}

fn pi() -> num {
    return 3.141592653589793;
}

fn apply_mathop(str operator, num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "abs", "floor", "ceiling", "sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "e ^", "10 ^", "FIELD_END", "fields", "OPERATOR", operator, "NUM", n);
}

fn abs(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "abs", "FIELD_END", "fields", "OPERATOR", "abs", "NUM", n);
}

fn floor(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "floor", "FIELD_END", "fields", "OPERATOR", "floor", "NUM", n);
}

fn ceil(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "ceiling", "FIELD_END", "fields", "OPERATOR", "ceiling", "NUM", n);
}

fn sqrt(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "sqrt", "FIELD_END", "fields", "OPERATOR", "sqrt", "NUM", n);
}

fn sin(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "sin", "FIELD_END", "fields", "OPERATOR", "sin", "NUM", n);
}

fn cos(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "cos", "FIELD_END", "fields", "OPERATOR", "cos", "NUM", n);
}

fn tan(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "tan", "FIELD_END", "fields", "OPERATOR", "tan", "NUM", n);
}

fn asin(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "asin", "FIELD_END", "fields", "OPERATOR", "asin", "NUM", n);
}

fn acos(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "acos", "FIELD_END", "fields", "OPERATOR", "acos", "NUM", n);
}

fn atan(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "atan", "FIELD_END", "fields", "OPERATOR", "atan", "NUM", n);
}

fn ln(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "ln", "FIELD_END", "fields", "OPERATOR", "ln", "NUM", n);
}

fn log(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "log", "FIELD_END", "fields", "OPERATOR", "log", "NUM", n);
}

fn epow(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "e ^", "FIELD_END", "fields", "OPERATOR", "e ^", "NUM", n);
}

fn tenpow(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "10 ^", "FIELD_END", "fields", "OPERATOR", "10 ^", "NUM", n);
}

// Whole powers are multiplied out, which is exact. Scratch can only work out the others through e.
fn pow(num base, num power) -> num {
    if (floor(power) != power || abs(power) > 9007199254740991) {
        if (base < 0) {
            // Not a real number, such as the square root of -1.
            return 0 / 0;
        }
        return epow(power * ln(base));
    }
    let result = 1;
    let factor = base;
    let left = abs(power);
    while (left > 0) {
        if (left % 2 == 1) {
            result = result * factor;
        }
        factor = factor * factor;
        left = floor(left / 2);
    }
    if (power < 0) {
        return 1 / result;
    }
    return result;
}

// Dividing by 10, 100 and so on is more exact than multiplying with 0.1 or 0.01.
fn round(num n, num places) -> num {
    let scale = tenpow(abs(places));
    if (places < 0) {
        return round(n / scale) * scale;
    }
    return round(n * scale) / scale;
}

// The angle of the way from (0, 0) to a point. Unlike `atan(y / x)`, it knows on which side the point is.
fn atan2(num y, num x) -> num {
    if (x == 0) {
        return sign(y) * 90;
    }
    if (x > 0) {
        return atan(y / x);
    }
    if (y < 0) {
        return atan(y / x) - 180;
    }
    return atan(y / x) + 180;
}

// Color

// A color as the blocks for it take it, such as "#ff0000".
fn rgb(num red, num green, num blue) -> str {
    let left = round(clamp(red, 0, 255)) * 65536 + round(clamp(green, 0, 255)) * 256 + round(clamp(blue, 0, 255));
    let digits = "";
    repeat (6) {
        digits = letter_of(left % 16, "0123456789abcdef") + digits;
        left = floor(left / 16);
    }
    return "#" + digits;
}

// Lists. The ones that work for every type are in `lists.spc`.

fn sum(num[] list) -> num {
    let result = 0;
    for (let i = 0; i < length(list); i++) {
        result += list[i];
    }
    return result;
}

// These two give an empty item if there is none.
fn min(num[] list) -> num {
    let result = list[0];
    for (let i = 1; i < length(list); i++) {
        if (list[i] < result) {
            result = list[i];
        }
    }
    return result;
}

fn max(num[] list) -> num {
    let result = list[0];
    for (let i = 1; i < length(list); i++) {
        if (list[i] > result) {
            result = list[i];
        }
    }
    return result;
}

// Compares items that are far apart first, so that most of them only move a few times (Shell sort).
fn sort(num[] list) {
    let gap = floor(length(list) / 2);
    while (gap > 0) {
        for (let i = gap; i < length(list); i++) {
            let item = list[i];
            let place = i;
            while (place >= gap && list[place - gap] > item) {
                list[place] = list[place - gap];
                place -= gap;
            }
            list[place] = item;
        }
        gap = floor(gap / 2);
    }
}

fn sort(str[] list) {
    let gap = floor(length(list) / 2);
    while (gap > 0) {
        for (let i = gap; i < length(list); i++) {
            let item = list[i];
            let place = i;
            while (place >= gap && comes_before(item, list[place - gap])) {
                list[place] = list[place - gap];
                place -= gap;
            }
            list[place] = item;
        }
        gap = floor(gap / 2);
    }
}
