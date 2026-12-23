fn say(str m) [stdcall] { __scratch_stdcall_hook_void("looks_say", "MESSAGE", m); }
say("a\"b\\ \n\u00e9 é");
