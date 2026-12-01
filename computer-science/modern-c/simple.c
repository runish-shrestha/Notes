#include <stdio.h>
#include <stdlib.h>

int main() {
  // declarations
  int a;
  int b;
  
  // definitions
  a = 5;
  b = 7;

  // decleration + definition
  int c = a + b;

  printf("sum of %d, %d is equal to %d", 
         a,
         b,
         c);

  return EXIT_SUCCESS;
}
