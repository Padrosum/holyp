I64 StrICmp(U8 *a, U8 *b)
{
  I64 i = 0, d;
  I64 ca, cb;
  while (TRUE) {
    ca = a[i];
    cb = b[i];
    if ('A' <= ca <= 'Z')
      ca += 32;
    if ('A' <= cb <= 'Z')
      cb += 32;
    d = ca - cb;
    if (d || !ca)
      return d;
    i++;
  }
  return 0;
}

Bool StrNCmp(U8 *a, U8 *b, I64 n)
{
  I64 i;
  for (i = 0; i < n; i++) {
    if (a[i] != b[i])
      return FALSE;
    if (!a[i])
      return TRUE;
  }
  return TRUE;
}
