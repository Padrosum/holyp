// stdin: a\nb\nc
// expect: 3
I64 n = 0;
U8 *s = GetS;
while (s) {
  n++;
  s = GetS;
}
Print("%d\n", n);
