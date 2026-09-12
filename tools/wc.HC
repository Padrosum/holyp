I64 n = 0;
U8 *s;
if (argc < 1) {
  s = GetS;
  while (s) {
    n++;
    s = GetS;
  }
  Print("%d\n", n);
} else {
  I64 i;
  s = FileRead(argv[0]);
  if (!s)
    Print("cannot read %s\n", argv[0]);
  else {
    i = 0;
    if (s[0])
      n = 1;
    while (s[i]) {
      if (s[i] == '\n' && s[i + 1])
        n++;
      i++;
    }
    Print("%d\n", n);
  }
}
