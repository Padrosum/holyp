#include "Prelude.HC"

U8 *a = "HolyC";
U8 *b = StrNew("holyC");
Print("len %d  cmp %d  icmp %d\n", StrLen(a), StrCmp(a, b), StrICmp(a, b));

U8 *buf = MAlloc(16);
StrCpy(buf, "Hi");
Print("%s\n", buf);
Free(buf);
Free(b);
