if (argc < 1) {
  U8 *s = GetS;
  while (s) {
    Print("%s\n", s);
    s = GetS;
  }
} else {
  I64 i;
  for (i = 0; i < argc; i++) {
    U8 *s = FileRead(argv[i]);
    if (!s)
      Print("cannot read %s\n", argv[i]);
    else
      Print("%s", s);
  }
}
