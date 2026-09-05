I64 Fact(I64 n)
{
  if (n <= 1)
    return 1;
  return n * Fact(n - 1);
}

Print("5! = %d\n", Fact(5));
