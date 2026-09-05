try {
  throw 7;
} catch {
  Print("caught except_ch=%d\n", except_ch);
}

try {
  throw 'x';
} catch {
  if (except_ch == 'x')
    "swallowed x\n";
  catch_except = TRUE;
}
