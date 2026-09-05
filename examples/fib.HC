I64 Fib(I64 n)
{
  if (n <= 1)
    return n;
  return Fib(n - 1) + Fib(n - 2);
}

I64 i;
for (i = 0; i <= 12; i++)
  Print("Fib(%d) = %d\n", i, Fib(i));
