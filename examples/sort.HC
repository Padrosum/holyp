I64 a[8];
I64 i, j, t;

a[0] = 7; a[1] = 2; a[2] = 9; a[3] = 1;
a[4] = 5; a[5] = 3; a[6] = 8; a[7] = 4;

for (i = 0; i < 7; i++)
  for (j = 0; j < 7 - i; j++)
    if (a[j] > a[j + 1]) {
      t = a[j];
      a[j] = a[j + 1];
      a[j + 1] = t;
    }

for (i = 0; i < 8; i++)
  Print("%d ", a[i]);
"\n";
