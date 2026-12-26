/* TCC: -ml -2 -G -K */
/* Sound effects of the game: which sample is loaded where, and playing them. */
#include <conio.h>
#include <stdio.h>
#include <stdlib.h>
#include "sb.h"
#include "xms.h"
#include "blaster.h"

#define SAMPLES 150
#define LOADED 32
#define NONE 0xff

/* in the main file */
extern int level_set;
extern FILE *data_file;
int find_block(char kind, char number, int set);
unsigned read_word(FILE *f);
void clear_find(void);

unsigned sb_baseio = 0;
unsigned sb_irq = 0;
unsigned sb_dma = 0;
unsigned sb_dma16 = 0;
char sound_on = 0;
unsigned ambient_count = 0;
SOUND *loaded[LOADED] = {NULL};
char loaded_count = 0;
char slot_of[SAMPLES] = {0};

int load_sample(char number, int volume, int set)
{
    unsigned size;

    if (slot_of[number] == NONE) {
        if (loaded_count == LOADED - 1)
            return 0;
        if (!find_block('X', number, set))
            if (!find_block('X', number, 0))
                return 0;
        size = read_word(data_file);
        load_sound(&loaded[loaded_count], data_file, size, volume);
        slot_of[number] = loaded_count;
        loaded_count++;
        clear_find();
    }
    return 1;
}

void free_samples(void)
{
    int i;

    if (sound_on) {
        stop_sound(0);
        stop_sound(1);
        stop_sound(2);
        stop_sound(3);
        stop_sound(4);
        while (loaded_count)
            free_sound(&loaded[--loaded_count]);
        for (i = 0; i < SAMPLES; i++)
            slot_of[i] = NONE;
        ambient_count = 0;
        shutdown_sharing();
        init_sharing();
    }
}

void play_sample(int number, int index)
{
    if (sound_on)
        if (load_sample(number, 32, 0xff))
            if (number < SAMPLES) {
                if (index != 1)
                    stop_sound(index);
                start_sound(loaded[slot_of[number]], index, index == 4);
            }
}

void stop_loop(void)
{
    stop_sound(4);
}

void loop_sample(int number, int volume, int set)
{
    if (sound_on)
        if (load_sample(number, volume, set))
            if (number < SAMPLES)
                start_sound(loaded[slot_of[number]], 0, 1);
}

void load_ambient(int number, int volume)
{
    if (sound_on) {
        load_sample(number, volume, level_set);
        ambient_count = loaded_count;
    }
}

void play_ambient(void)
{
    int n = rand();

    if (sound_on)
        if (ambient_count)
            if (!sound_playing(2))
                start_sound(loaded[n % ambient_count], 2, 0);
}

void sound_exit(void)
{
    if (sound_on) {
        free_samples();
        shutdown_sharing();
        shutdown_mixing();
        shutdown_sb();
    }
}

int init_card(void)
{
    if (!detect_settings(&sb_baseio, &sb_irq, &sb_dma, &sb_dma16)) {
        cprintf("Invalid or non-existant BLASTER environment variable\r\n");
        return 0;
    } else if (!init_sb(sb_baseio, sb_irq, sb_dma, sb_dma16)) {
        cprintf("Error initializing sound card\r\n");
        return 0;
    }
    cprintf("Base IO %Xh, IRQ %u, 8-bit DMA %u, 16-bit DMA %u\r\n", sb_baseio, sb_irq, sb_dma, sb_dma16);
    cprintf("DSP version %.1u.%.2u: ", dsp_version >> 8, dsp_version & 0xff);
    cprintf(sixteenbit ? "16-bit, " : "8-bit, ");
    cprintf(autoinit ? "auto-initialized\r\n" : "single-cycle\r\n");
    init_mixing();
    return 1;
}

int init_sound(void)
{
    int i;

    sound_on = 0;
    if (!init_card())
        return 0;
    if (!init_xms()) {
        printf("HIMEM.SYS not installed\n");
        return 0;
    }
    atexit(sound_exit);
    cprintf("Free XMS memory: %uk\r\n", get_free_xms());
    init_sharing();
    sound_on = 1;
    for (i = 0; i < SAMPLES; i++)
        slot_of[i] = NONE;
    ambient_count = 0;
    return 1;
}
