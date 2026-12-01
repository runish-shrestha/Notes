#include <stdio.h>
#include <stdlib.h>

typedef struct {

  size_t hour;
  size_t minutes;
} ClockTime;

ClockTime create_ClockTime(size_t hour, size_t minutes) {

  ClockTime return_time = {.hour = hour, .minutes = minutes};
  return return_time;
}

ClockTime ClockTime_add_hours(ClockTime clocktime, size_t hours) {

  size_t current_hour = clocktime.hour;

  size_t sum_hours = current_hour + hours;

  size_t new_hour = sum_hours % 24;
  clocktime.hour = new_hour;

  return clocktime;
}

void ClockTime_print(ClockTime clocktime) {

  printf("%zu:%zu", clocktime.hour, clocktime.minutes);
}

int main(void) {

  ClockTime clocktime = create_ClockTime(5, 35);
  printf("Current time is: ");
  ClockTime_print(clocktime);

  size_t after_hour = 13;
  printf("\nAfter %zu hours: ", after_hour);
  clocktime = ClockTime_add_hours(clocktime, after_hour);
  ClockTime_print(clocktime);

  after_hour = 2;
  printf("\nAfter %zu hours: ", after_hour);
  clocktime = ClockTime_add_hours(clocktime, after_hour);
  ClockTime_print(clocktime);

  return EXIT_SUCCESS;
}
