I64 Gcd(I64 a, I64 b)
{
  I64 t;
  while (b) {
    t = a % b;
    a = b;
    b = t;
  }
  if (a < 0)
    return -a;
  return a;
}

Print("gcd(48, 18) = %d\n", Gcd(48, 18));
Print("gcd(17, 13) = %d\n", Gcd(17, 13));
