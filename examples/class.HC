class Point {
  I64 x;
  I64 y;
  I64 Len2() {
    return x * x + y * y;
  }
};

Point q;
q.x = 3;
q.y = 4;
Print("(%d, %d) len2=%d\n", q.x, q.y, q.Len2);
