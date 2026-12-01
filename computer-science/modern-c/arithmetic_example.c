#include <stdio.h>
#include <stdlib.h>

int main(void) {

  size_t a = 45;
  size_t b = 7;
  size_t c = (a-b)*2;
  size_t d = a - b*2;

  printf("c=(a-b)*2 computes to %zu\n", c);
  printf("d=a-b*2 computes to %zu", d);

  return EXIT_SUCCESS;
}
