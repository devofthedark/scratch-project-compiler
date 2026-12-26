fn both(bool a, bool b) { say(str(a) + str(b)); }
on started { let a = 1; let b = 2; both(a < b, b > (1)); }
