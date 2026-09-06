I64 DirLineCnt(U8 *listing)
{
  I64 n = 0, i = 0;
  if (!listing || !listing[0])
    return 0;
  n = 1;
  while (listing[i]) {
    if (listing[i] == '\n' && listing[i + 1])
      n++;
    i++;
  }
  return n;
}
