#include "Prelude.HC"

Print("str2 %d\n", Str2I64("-40") + 2);
Print("isdir . %d\n", IsDir("."));
Print("dir lines %d\n", DirLineCnt(Dir(".")) > 0);
