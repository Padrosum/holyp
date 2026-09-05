class Point {
  I64 x;
  I64 y;
};

U0 Show(Point *p, U8 *name = lastclass)
{
  Print("%s (%d, %d)\n", name, p->x, p->y);
}

Point q;
q.x = 3;
q.y = 4;
Show(&q);
Print("len^2 = %d\n", q.x * q.x + q.y * q.y);
