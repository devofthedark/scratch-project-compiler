fn blink(num times) [no_refresh] {
    for (let i = 0; i < times; i++) {
        hide_sprite();
        sleep(0.1);
    }
}
