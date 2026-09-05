class HashEntry {
  U8 *key;
  I64 val;
};

class HashTable {
  I64 cap;
  I64 used;
  HashEntry *tab;
};

I64 HashStr(U8 *s)
{
  I64 h = 5381, i, c;
  for (i = 0; ; i++) {
    c = s[i];
    if (!c) break;
    h = h * 33 + c;
  }
  if (h < 0)
    h = -h;
  return h;
}

U0 HashInit(HashTable *h, I64 cap)
{
  if (cap < 4)
    cap = 4;
  h->cap = cap;
  h->used = 0;
  h->tab = MAlloc(cap * sizeof(HashEntry));
  MemSet(h->tab, 0, cap * sizeof(HashEntry));
}

U0 HashAdd(HashTable *h, U8 *key, I64 val)
{
  I64 i, beg, idx;
  beg = HashStr(key) % h->cap;
  for (i = 0; i < h->cap; i++) {
    idx = (beg + i) % h->cap;
    if (!h->tab[idx].key) {
      h->tab[idx].key = StrNew(key);
      h->tab[idx].val = val;
      h->used++;
      return;
    }
    if (!StrCmp(h->tab[idx].key, key)) {
      h->tab[idx].val = val;
      return;
    }
  }
}

I64 HashFind(HashTable *h, U8 *key, I64 def = 0)
{
  I64 i, beg, idx;
  beg = HashStr(key) % h->cap;
  for (i = 0; i < h->cap; i++) {
    idx = (beg + i) % h->cap;
    if (!h->tab[idx].key)
      return def;
    if (!StrCmp(h->tab[idx].key, key))
      return h->tab[idx].val;
  }
  return def;
}
