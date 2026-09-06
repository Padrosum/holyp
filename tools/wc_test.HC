// args: tests/fixtures/hello.HC
// expect: 1
I64 n = 0, i;
U8 *s = FileRead(argv[0]);
if (s[0])
  n = 1;
i = 0;
while (s[i]) {
  if (s[i] == '\n' && s[i + 1])
    n++;
  i++;
}
Print("%d\n", n);
