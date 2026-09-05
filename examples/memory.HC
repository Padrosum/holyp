I64 x = 7;
I64 *p = &x;
Print("x=%d *p=%d\n", x, *p);
*p = 11;
Print("after *p=11: x=%d\n", x);

I64 a[4];
I64 i;
for (i = 0; i < 4; i++)
  a[i] = (i + 1) * 10;
I64 *q = a;
Print("a[2]=%d q[2]=%d\n", a[2], q[2]);
q += 2;
Print("*q=%d\n", *q);

U8 *s = MAlloc(32);
MemCpy(s, "HolyC", 5);
s[5] = 0;
Print("heap: %s (MSize=%d)\n", s, MSize(s));
Free(s);

union Pack {
  I64 i;
  U8 u8[8];
};
Pack u;
u.i = 0x12345678;
Print("u.u8[0]=%X (little-endian)\n", u.u8[0]);

I64 n = 0x0000DEF0;
n.u16[1] = 0x9ABC;
Print("n.u16[1]=%X\n", n.u16[1]);

class Point {
  I64 x;
  I64 y;
};
Print("sizeof(Point)=%d offset(Point.y)=%d\n", sizeof(Point), offset(Point.y));
