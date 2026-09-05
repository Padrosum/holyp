try {
  throw 7;
} catch {
  Print("caught except_ch=%d\n", Fs->except_ch);
}

I64 i;
for (i = 0; i < 2; i++)
  switch (i) {
  start:
    "go ";
    case 0: "zero "; break;
    case 1: "one ";
  end:
    "end\n";
  }

I64 Add(I64 a, I64 b)
{
  return a + b;
}

I64 fp = &Add;
Print("fp(2, 40) = %d\n", fp(2, 40));

I64 a[1];
a[0] = 9;
Print("postfix %d then %d\n", a[0]++, a[0]);
