U0 Greet(U8 *name = "world")
{
  "Hello, %s!\n", name;
}

I64 Sum(...)
{
  I64 i, tot = 0;
  for (i = 0; i < argc; i++)
    tot += argv[i];
  return tot;
}

Greet;
Greet("Alihan");
Print("Sum = %d\n", Sum(1, 2, 3, 4, 5));

if (13 <= 16 < 20)
  "teen-ager range works\n";
