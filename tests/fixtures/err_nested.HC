// expect: 42
I64 Add1(I64 x)
{
  I64 Inc()
  {
    return x + 1;
  }
  return Inc;
}
Print("%d\n", Add1(41));
