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

I64 Str2I64(U8 *s)
{
  I64 n = 0, i = 0, sign = 1;
  if (!s)
    return 0;
  if (s[0] == '-') {
    sign = -1;
    i++;
  }
  while ('0' <= s[i] <= '9') {
    n = n * 10 + s[i] - '0';
    i++;
  }
  return sign * n;
}

I64 StrScanI64(U8 *s, I64 *out)
{
  I64 i = 0;
  if (!s || !out)
    return 0;
  while (s[i] == ' ' || s[i] == '\t')
    i++;
  *out = Str2I64(s + i);
  while ('0' <= s[i] <= '9' || s[i] == '-')
    i++;
  return i;
}
