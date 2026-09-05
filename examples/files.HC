U8 *path = "/tmp/holyp_demo.txt";
FileWrite(path, "hi\n", 3);
U8 *s = FileRead(path);
Print("exists=%d  data=%s", FileExists(path), s);
Print("now>0 %d  PATH len %d\n", Now() > 0, StrLen(GetEnv("PATH")) > 0);
