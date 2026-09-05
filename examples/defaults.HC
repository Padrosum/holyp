I64 Add(I64 a = 1, I64 b = 2)
{
  return a + b;
}

Print("Add = %d\n", Add);
Print("Add(10) = %d\n", Add(10));
Print("Add(, 8) = %d\n", Add(, 8));
Print("Add(3, 4) = %d\n", Add(3, 4));
