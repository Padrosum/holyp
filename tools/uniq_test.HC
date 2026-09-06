// stdin: a\na\nb
U8 *s;
U8 *prev = "";
I64 first = 1;
s = GetS;
while (s) {
  if (first || StrCmp(s, prev)) {
    Print("%s\n", s);
    prev = StrNew(s);
    first = 0;
  }
  s = GetS;
}
