/* Sound effects of the game, and what they need from the main file. */
#include <stdio.h>

#ifdef __cplusplus
extern "C" {
#endif

int load_sample(char number, int volume, int set);
void free_samples(void);
void play_sample(int number, int index);
void stop_loop(void);
void loop_sample(int number, int volume, int set);
void load_ambient(int number, int volume);
void play_ambient(void);
int init_sound(void);
void set_sampling_rate(unsigned rate);

extern int level_set;
extern FILE *data_file;
int find_block(char kind, char number, int set);
unsigned read_word(FILE *f);
void clear_find(void);

#ifdef __cplusplus
}
#endif
