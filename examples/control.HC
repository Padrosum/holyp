I64 n = 0;
while (n < 3) {
  Print("while %d\n", n);
  n++;
}

n = 0;
do {
  Print("do %d\n", n);
  n++;
} while (n < 2);

I64 i;
for (i = 0; i < 5; i++) {
  if (i == 2)
    goto skip;
  Print("for %d\n", i);
  goto done_iter;
skip:
  "skip 2\n";
done_iter:
}

if (1)
  "then\n";
else
  "else\n";
