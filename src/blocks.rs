//! The Scratch blocks that a script can use by name.
//!
//! Scratch ignores blocks and inputs it does not know, so a misspelled name would do nothing without saying why.

/// What goes into a slot of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotShape {
    Value,
    /// A value that shows a color picker when it is written out.
    Color,
    /// A menu built into the block.
    Field,
    /// A menu that is a block of its own, with this opcode.
    Menu(&'static str),
    /// The name of a message, which has to be known when the project is built.
    Message,
}

#[derive(Debug)]
pub struct BlockInfo {
    pub returns_value: bool,
    /// The stage does not have these blocks.
    pub sprite_only: bool,
    pub slots: Vec<(&'static str, SlotShape)>,
}

/// Each line is an opcode and its slots. After `=` comes `color`, `field`, `message` or the opcode of a
/// menu block.
///
/// Blocks that start a script or hold others are missing, because they cannot be used like a statement or a value.
/// So are the ones for variables and lists, which only work on ones that the project has.
const COMMANDS: &str = "
control_create_clone_of CLONE_OPTION=control_create_clone_of_menu
control_stop STOP_OPTION=field
control_wait DURATION
control_wait_until CONDITION
event_broadcast BROADCAST_INPUT=message
event_broadcastandwait BROADCAST_INPUT=message
looks_changeeffectby EFFECT=field CHANGE
looks_cleargraphiceffects
looks_nextbackdrop
looks_seteffectto EFFECT=field VALUE
looks_switchbackdropto BACKDROP=looks_backdrops
looks_switchbackdroptoandwait BACKDROP=looks_backdrops
music_changeTempo TEMPO
music_midiPlayDrumForBeats DRUM=music_menu_DRUM BEATS
music_midiSetInstrument INSTRUMENT
music_playDrumForBeats DRUM=music_menu_DRUM BEATS
music_playNoteForBeats NOTE=note BEATS
music_restForBeats BEATS
music_setInstrument INSTRUMENT=music_menu_INSTRUMENT
music_setTempo TEMPO
pen_changePenHueBy HUE
pen_changePenShadeBy SHADE
pen_clear
pen_setPenHueToNumber HUE
pen_setPenShadeToNumber SHADE
sensing_askandwait QUESTION
sensing_resettimer
sound_changeeffectby EFFECT=field VALUE
sound_changevolumeby VOLUME
sound_cleareffects
sound_play SOUND_MENU=sound_sounds_menu
sound_playuntildone SOUND_MENU=sound_sounds_menu
sound_seteffectto EFFECT=field VALUE
sound_setvolumeto VOLUME
sound_stopallsounds
text2speech_setLanguage LANGUAGE=text2speech_menu_languages
text2speech_setVoice VOICE=text2speech_menu_voices
text2speech_speakAndWait WORDS
videoSensing_setVideoTransparency TRANSPARENCY
videoSensing_videoToggle VIDEO_STATE=videoSensing_menu_VIDEO_STATE
";

const VALUES: &str = "
looks_backdropnumbername NUMBER_NAME=field
music_getTempo
operator_add NUM1 NUM2
operator_and OPERAND1 OPERAND2
operator_contains STRING1 STRING2
operator_divide NUM1 NUM2
operator_equals OPERAND1 OPERAND2
operator_gt OPERAND1 OPERAND2
operator_join STRING1 STRING2
operator_length STRING
operator_letter_of LETTER STRING
operator_lt OPERAND1 OPERAND2
operator_mathop OPERATOR=field NUM
operator_mod NUM1 NUM2
operator_multiply NUM1 NUM2
operator_not OPERAND
operator_or OPERAND1 OPERAND2
operator_random FROM TO
operator_round NUM
operator_subtract NUM1 NUM2
sensing_answer
sensing_current CURRENTMENU=field
sensing_dayssince2000
sensing_keypressed KEY_OPTION=sensing_keyoptions
sensing_loudness
sensing_mousedown
sensing_mousex
sensing_mousey
sensing_of PROPERTY=field OBJECT=sensing_of_object_menu
sensing_timer
sensing_username
sound_volume
translate_getTranslate WORDS LANGUAGE=translate_menu_languages
translate_getViewerLanguage
videoSensing_videoOn ATTRIBUTE=videoSensing_menu_ATTRIBUTE SUBJECT=videoSensing_menu_SUBJECT
";

const SPRITE_COMMANDS: &str = "
control_delete_this_clone
looks_changesizeby CHANGE
looks_goforwardbackwardlayers FORWARD_BACKWARD=field NUM
looks_gotofrontback FRONT_BACK=field
looks_hide
looks_nextcostume
looks_say MESSAGE
looks_sayforsecs MESSAGE SECS
looks_setsizeto SIZE
looks_show
looks_switchcostumeto COSTUME=looks_costume
looks_think MESSAGE
looks_thinkforsecs MESSAGE SECS
motion_changexby DX
motion_changeyby DY
motion_glidesecstoxy SECS X Y
motion_glideto SECS TO=motion_glideto_menu
motion_goto TO=motion_goto_menu
motion_gotoxy X Y
motion_ifonedgebounce
motion_movesteps STEPS
motion_pointindirection DIRECTION
motion_pointtowards TOWARDS=motion_pointtowards_menu
motion_setrotationstyle STYLE=field
motion_setx X
motion_sety Y
motion_turnleft DEGREES
motion_turnright DEGREES
pen_changePenColorParamBy COLOR_PARAM=pen_menu_colorParam VALUE
pen_changePenSizeBy SIZE
pen_penDown
pen_penUp
pen_setPenColorParamTo COLOR_PARAM=pen_menu_colorParam VALUE
pen_setPenColorToColor COLOR=color
pen_setPenSizeTo SIZE
pen_stamp
sensing_setdragmode DRAG_MODE=field
";

const SPRITE_VALUES: &str = "
looks_costumenumbername NUMBER_NAME=field
looks_size
motion_direction
motion_xposition
motion_yposition
sensing_coloristouchingcolor COLOR=color COLOR2=color
sensing_distanceto DISTANCETOMENU=sensing_distancetomenu
sensing_touchingcolor COLOR=color
sensing_touchingobject TOUCHINGOBJECTMENU=sensing_touchingobjectmenu
";

/// The blocks of extensions that start a script.
const HATS: &str = "
makeymakey_whenCodePressed SEQUENCE=makeymakey_menu_SEQUENCE
makeymakey_whenMakeyKeyPressed KEY=makeymakey_menu_KEY
videoSensing_whenMotionGreaterThan REFERENCE
";

/// The beginnings of opcodes that belong to extensions, such as `music_setTempo`.
const EXTENSIONS: [&str; 11] = [
    "boost",
    "ev3",
    "gdxfor",
    "makeymakey",
    "microbit",
    "music",
    "pen",
    "text2speech",
    "translate",
    "videoSensing",
    "wedo2",
];

/// The ones whose blocks are all listed here.
const LISTED_EXTENSIONS: [&str; 6] =
    ["makeymakey", "music", "pen", "text2speech", "translate", "videoSensing"];

/// The blocks that wait by checking again and again whether they are done. Without screen refresh, Scratch does that
/// without letting anything else run in between, so the whole project freezes.
const CHECKS_AGAIN: [&str; 10] = [
    "control_wait",
    "control_wait_until",
    "event_broadcastandwait",
    "looks_switchbackdroptoandwait",
    "motion_glidesecstoxy",
    "motion_glideto",
    "music_midiPlayDrumForBeats",
    "music_playDrumForBeats",
    "music_playNoteForBeats",
    "music_restForBeats",
];

/// The other blocks after which other scripts may run before this one goes on.
const PAUSES: [&str; 10] = [
    "looks_sayforsecs",
    "looks_thinkforsecs",
    "sensing_askandwait",
    "sound_changeeffectby",
    "sound_changevolumeby",
    "sound_playuntildone",
    "sound_seteffectto",
    "sound_setvolumeto",
    "text2speech_speakAndWait",
    "translate_getTranslate",
];

/// The menus that take the name or the number of something.
pub const NAME_MENUS: [&str; 3] = ["looks_backdrops", "looks_costume", "sound_sounds_menu"];

/// Whether other scripts can run in the middle of this block. Extensions could do anything.
pub fn pauses(opcode: &str) -> bool {
    PAUSES.contains(&opcode) || needs_refresh(opcode) || is_unchecked(opcode)
}

/// Whether this block freezes the project in a function that runs without screen refresh.
pub fn needs_refresh(opcode: &str) -> bool {
    CHECKS_AGAIN.contains(&opcode)
}

/// Whether this block changes something that is visible, so that Scratch updates the screen.
pub fn redraws(opcode: &str) -> bool {
    matches!(opcode, "pen_clear" | "pen_stamp")
        || (opcode.starts_with("motion_") || opcode.starts_with("looks_"))
            && find(opcode).is_some_and(|block| !block.returns_value)
}

/// The extension that a block belongs to.
pub fn extension(opcode: &str) -> Option<&str> {
    let (extension, _) = opcode.split_once('_')?;
    EXTENSIONS.contains(&extension).then_some(extension)
}

/// Whether a block belongs to an extension whose blocks are not listed here.
pub fn is_unchecked(opcode: &str) -> bool {
    extension(opcode).is_some_and(|extension| !LISTED_EXTENSIONS.contains(&extension))
}

pub fn find(opcode: &str) -> Option<BlockInfo> {
    let lists = [
        (COMMANDS, false, false),
        (VALUES, true, false),
        (SPRITE_COMMANDS, false, true),
        (SPRITE_VALUES, true, true),
    ];
    lists.into_iter().find_map(|(list, returns_value, sprite_only)| {
        Some(BlockInfo { returns_value, sprite_only, slots: slots(list, opcode)? })
    })
}

/// The same for a block that starts a script.
pub fn find_hat(opcode: &str) -> Option<BlockInfo> {
    Some(BlockInfo { returns_value: false, sprite_only: false, slots: slots(HATS, opcode)? })
}

/// What a menu shows under a value that is worked out, if the first of its options is not a good choice or not known.
pub fn default_choice(menu: &str) -> Option<&'static str> {
    match menu {
        "note" => Some("60"),
        "text2speech_menu_languages" | "translate_menu_languages" => Some("en"),
        _ => None,
    }
}

fn slots(list: &'static str, opcode: &str) -> Option<Vec<(&'static str, SlotShape)>> {
    let mut lines = list.lines().map(str::split_ascii_whitespace);
    let words = lines.find_map(|mut words| (words.next() == Some(opcode)).then_some(words))?;
    Some(words.map(slot).collect())
}

fn slot(text: &'static str) -> (&'static str, SlotShape) {
    match text.split_once('=') {
        None => (text, SlotShape::Value),
        Some((key, "color")) => (key, SlotShape::Color),
        Some((key, "field")) => (key, SlotShape::Field),
        Some((key, "message")) => (key, SlotShape::Message),
        Some((key, menu)) => (key, SlotShape::Menu(menu)),
    }
}
