fn f(num a) { }
on cloned(num id) { f(id); } on started { create_clone("a"); }
