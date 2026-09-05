I64 i, s = 0;
for (i = 0; i < 50000; i++)
  s += i * (i & 3);
Print("%d\n", s);
