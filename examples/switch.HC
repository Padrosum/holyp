I64 k;
for (k = 0; k <= 8; k++) {
  Print("%d: ", k);
  switch (k) {
    case 0: "zero\n"; break;
    case 1: "one\n"; break;
    case 2...4: "small\n"; break;
    case 5:
    case 6: "five-or-six\n"; break;
    default: "other\n";
  }
}
