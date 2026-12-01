#include <stdio.h>
#include <stdlib.h>

int main(void) {
  enum corvid {
    magpie,
    raven,
    jay,
    corvid_num,
  };
  char const *const bird[corvid_num] = {
      [magpie] = "magpie",
      [raven] = "raven",
      [jay] = "jay",
  };

  for (unsigned i = 0; i < corvid_num; ++i)
    printf("Corvid %u is the %s\n", i, bird[i]);

  return EXIT_SUCCESS;
}
