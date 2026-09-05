#include "Prelude.HC"

class Node {
  CQue que;
  I64 n;
};

Node a, b, c;
QueInit(&a.que);
QueInit(&b.que);
QueInit(&c.que);
a.n = 1;
b.n = 2;
c.n = 3;
QueIns(&a.que, &b.que);
QueIns(&a.que, &c.que);
Print("que %d\n", QueCnt(&a.que));

HashTable ht;
HashInit(&ht, 16);
HashAdd(&ht, "one", 1);
HashAdd(&ht, "two", 2);
Print("two=%d miss=%d\n", HashFind(&ht, "two"), HashFind(&ht, "nope", -1));
Print("icmp %d\n", StrICmp("Ab", "aB"));

U8 *made = StrPrint("hi %d", 7);
Print("%s\n", made);
