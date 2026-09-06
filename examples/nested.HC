I64 F(I64 x)
{
  I64 G()
  {
    return x * 2;
  }
  Print("nested %d\n", G);
}

F(21);
