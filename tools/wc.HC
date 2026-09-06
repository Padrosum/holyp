if (argc < 1) {
  "usage: holyp tools/wc.HC -- file\n";
} else {
  U8 *s = FileRead(argv[0]);
  I64 n = 0, i = 0;
  if (!s)
    Print("cannot read %s\n", argv[0]);
  else {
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
