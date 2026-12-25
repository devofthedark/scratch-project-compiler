// The video blocks get the right options. Nothing here has a camera, so `vm.js` decides what they see.
// actions: flag, wait, motion 5, motion 30, wait, motion 0, motion 50
// expect: played = videoToggle on-flipped|setVideoTransparency 25|videoToggle off, seen = motion of Stage, turned = direction of this sprite, waves = 2, raw = 1
let seen = "";
let turned = "";
let waves = 0;
let raw = 0;
const LIMIT = 4 * 5;

on started {
    turn_video("on-flipped");
    set_video_transparency(25);
    let state = "off";
    turn_video(state);
    seen = "${video_motion_on_stage()}";
    turned = "${video_direction()}";
}

on video_motion_above(LIMIT) { waves += 1; }

// The same event, as a raw block.
on __scratch_hat_hook("videoSensing_whenMotionGreaterThan", "REFERENCE", 40) { raw += 1; }
