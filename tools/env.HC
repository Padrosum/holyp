U8 *path = GetEnv("PATH");
if (path)
  Print("PATH=%s\n", path);
else
  "PATH=\n";
