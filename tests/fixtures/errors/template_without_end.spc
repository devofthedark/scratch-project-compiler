fn wrap<T>(T a) { wrap(Box(a)); }
struct Box<T> { T value; }
on started { wrap(1); }
