I64 n;
for (n = 1; n <= 20; n++) {
  if (n % 15 == 0)
    "FizzBuzz\n";
  else if (n % 3 == 0)
    "Fizz\n";
  else if (n % 5 == 0)
    "Buzz\n";
  else
    Print("%d\n", n);
}
