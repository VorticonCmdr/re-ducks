/* Sound mixer for Sound Blaster cards. Close to SMIX by Ethan Brodsky. */
#include <stdio.h>

typedef struct {
    unsigned xms_handle;
    long start;
    long size;
} SOUND;

extern long interrupts;
extern int voice_count;
extern int dsp_version;
extern int autoinit;
extern int sixteenbit;

int init_sb(int baseio, int irq, int dma, int dma16);
void shutdown_sb(void);
int init_xms(void);
unsigned get_free_xms(void);
void set_sampling_rate(unsigned rate);
void init_sharing(void);
void shutdown_sharing(void);
int load_sound(SOUND **sound, FILE *f, unsigned size, int volume);
void free_sound(SOUND **sound);
int start_sound(SOUND *sound, int index, int loop);
void stop_sound(int index);
int sound_playing(int index);
void init_mixing(void);
void shutdown_mixing(void);
