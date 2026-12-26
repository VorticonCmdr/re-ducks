/* TCC: -ml -2 -G -K */
/* Sound mixer for Sound Blaster cards. Close to SMIX by Ethan Brodsky. */
#include <alloc.h>
#include <conio.h>
#include <dos.h>
#include <mem.h>
#include <stdio.h>
#include <stdlib.h>
#include "sb.h"
#include "xms.h"

#define VOICES 8
#define BLOCK 256               /* samples in a block */
#define CHUNK 2048              /* bytes read from the file at once */
#define LO(x) ((unsigned char)((x) & 0xff))
#define HI(x) ((unsigned char)((x) >> 8))

typedef struct {
    SOUND *sound;
    int index;
    long pos;
    int loop;
} VOICE;

int sharing = 0;
unsigned shared_handle = 0;
long shared_size = 0;
int sb_initialized = 0;
int handler_installed = 0;
unsigned sampling_rate = 22050;

long interrupts;
int voice_count;
int dsp_version;
int autoinit;
int sixteenbit;
int dac_running;
unsigned dsp_reset_port;
unsigned dsp_read_port;
unsigned dsp_write_port;
unsigned dsp_read_status_port;
unsigned irq_ack_port;
unsigned pic_rotate_port;
unsigned pic_mask_port;
unsigned dma_mask_port;
unsigned dma_clear_port;
unsigned dma_mode_port;
unsigned dma_address_port;
unsigned dma_count_port;
unsigned dma_page_port;
int irq_start_mask;
int irq_stop_mask;
int irq_vector;
int dma_start_mask;
int dma_stop_mask;
int dma_mode;
int buffer_length;
void interrupt (*old_handler)();
int in_use[VOICES];
VOICE voice[VOICES];
signed char voice_buffer[BLOCK + 1];
int mix_buffer[BLOCK];
int current_block;
void *block_ptr[2];
void *current_block_ptr;
unsigned long buffer_addr;
unsigned char buffer_page;
unsigned buffer_ofs;
unsigned long block_addr[2];
unsigned char block_page[2];
unsigned block_ofs[2];
unsigned char clip_buffer[2048];
FILE *sound_file;
long sound_size;

void *buffer_memory = NULL;
unsigned char (*buffer8)[BLOCK] = NULL;      /* two blocks */
int (*buffer16)[BLOCK] = NULL;
unsigned char *clip = &clip_buffer[1024];

void install_handler(void);
void uninstall_handler(void);
void sb_exit(void);

void dsp_write(unsigned char value)
{
    while (inp(dsp_write_port) & 0x80);
    outp(dsp_write_port, value);
}

unsigned char dsp_read(void)
{
    while (!(inp(dsp_read_status_port) & 0x80));
    return inp(dsp_read_port);
}

int dsp_reset(void)
{
    int i;

    outp(dsp_reset_port, 1);
    delay(1);
    outp(dsp_reset_port, 0);
    i = 100;
    while (i-- > 0 && dsp_read() != 0xaa);
    return i > 0;
}

int init_sb(int baseio, int irq, int dma, int dma16)
{
    dsp_reset_port = baseio + 0x6;
    dsp_read_port = baseio + 0xa;
    dsp_write_port = baseio + 0xc;
    dsp_read_status_port = baseio + 0xe;
    if (!dsp_reset())
        return 0;
    dsp_write(0xe1);
    dsp_version = dsp_read() << 8;
    dsp_version += dsp_read();
    autoinit = dsp_version >= 0x200;
    sixteenbit = dsp_version >= 0x400 && dma16 != 0 && dma16 > 3;
    if (irq < 8) {
        irq_vector = 0x08 + irq;
        pic_rotate_port = 0x20;
        pic_mask_port = 0x21;
    } else {
        irq_vector = 0x70 + irq - 8;
        pic_rotate_port = 0xa0;
        pic_mask_port = 0xa1;
    }
    irq_stop_mask = 1 << (irq % 8);
    irq_start_mask = ~irq_stop_mask;
    if (sixteenbit) {
        dma_mask_port = 0xd4;
        dma_clear_port = 0xd8;
        dma_mode_port = 0xd6;
        dma_address_port = 0xc0 + 4 * (dma16 - 4);
        dma_count_port = 0xc2 + 4 * (dma16 - 4);
        switch (dma16) {
        case 5:
            dma_page_port = 0x8b;
            break;
        case 6:
            dma_page_port = 0x89;
            break;
        case 7:
            dma_page_port = 0x8a;
            break;
        }
        dma_stop_mask = dma16 - 4 + 4;
        dma_start_mask = dma16 - 4;
        if (autoinit)
            dma_mode = dma16 - 4 + 0x58;
        else
            dma_mode = dma16 - 4 + 0x48;
        irq_ack_port = baseio + 0xf;
    } else {
        dma_mask_port = 0x0a;
        dma_clear_port = 0x0c;
        dma_mode_port = 0x0b;
        dma_address_port = 2 * dma;
        dma_count_port = 2 * dma + 1;
        switch (dma) {
        case 0:
            dma_page_port = 0x87;
            break;
        case 1:
            dma_page_port = 0x83;
            break;
        case 2:
            dma_page_port = 0x81;
            break;
        case 3:
            dma_page_port = 0x82;
            break;
        }
        dma_stop_mask = dma + 4;
        dma_start_mask = dma;
        if (autoinit)
            dma_mode = dma + 0x58;
        else
            dma_mode = dma + 0x48;
        irq_ack_port = baseio + 0xe;
    }
    if (autoinit)
        buffer_length = 2 * BLOCK;
    else
        buffer_length = BLOCK;
    install_handler();
    sb_initialized = 1;
    dac_running = 0;
    atexit(sb_exit);
    return 1;
}

void shutdown_sb(void)
{
    if (handler_installed)
        uninstall_handler();
    dsp_reset();
}

int init_xms(void)
{
    xms_get_driver();
    return xms_installed();
}

unsigned get_free_xms(void)
{
    return xms_free_memory();
}

unsigned char time_constant(int rate)
{
    return 256 - 1000000L / rate;
}

void send_rate(unsigned rate)
{
    if (sixteenbit) {
        dsp_write(0x41);
        dsp_write(HI(rate));
        dsp_write(LO(rate));
    } else {
        dsp_write(0x40);
        dsp_write(time_constant(rate));
    }
}

void set_sampling_rate(unsigned rate)
{
    sampling_rate = rate;
    if (dac_running) {
        if (sixteenbit) {
            send_rate(sampling_rate);
            dsp_write(0xd6);
        } else {
            dsp_write(0xd0);
            send_rate(sampling_rate);
            dsp_write(0xd4);
        }
    }
}

void start_dac(void)
{
    outp(dma_mask_port, dma_stop_mask);
    outp(dma_clear_port, 0);
    outp(dma_mode_port, dma_mode);
    outp(dma_address_port, LO(buffer_ofs));
    outp(dma_address_port, HI(buffer_ofs));
    outp(dma_count_port, LO(buffer_length - 1));
    outp(dma_count_port, HI(buffer_length - 1));
    outp(dma_page_port, buffer_page);
    outp(dma_mask_port, dma_start_mask);
    send_rate(sampling_rate);
    if (sixteenbit) {
        dsp_write(0xb6);
        dsp_write(0x10);
        dsp_write(LO(BLOCK - 1));
        dsp_write(HI(BLOCK - 1));
    } else {
        dsp_write(0xd1);
        if (autoinit) {
            dsp_write(0x48);
            dsp_write(LO(BLOCK - 1));
            dsp_write(HI(BLOCK - 1));
            dsp_write(0x1c);
        } else {
            dsp_write(0x14);
            dsp_write(LO(BLOCK - 1));
            dsp_write(HI(BLOCK - 1));
        }
    }
    dac_running = 1;
}

void stop_dac(void)
{
    dac_running = 0;
    if (sixteenbit)
        dsp_write(0xd5);
    else {
        dsp_write(0xd0);
        dsp_write(0xd3);
    }
    outp(dma_mask_port, dma_stop_mask);
}

void init_sharing(void)
{
    sharing = 1;
    shared_size = 0;
    xms_alloc(&shared_handle, shared_size);
}

void shutdown_sharing(void)
{
    if (sharing)
        xms_release(&shared_handle);
    sharing = 0;
    shared_handle = 0;
    shared_size = 0;
}

int load_sound(SOUND **sound, FILE *f, unsigned size, int volume)
{
    long left;
    signed char buffer[CHUNK];
    XMS_MOVE move;
    int i;

    sound_file = f;
    sound_size = size;
    if (sound_size == 0)
        return 0;
    *sound = malloc(sizeof(SOUND));
    (*sound)->size = sound_size;
    if (!sharing) {
        (*sound)->start = 0;
        if (!xms_alloc(&(*sound)->xms_handle, (sound_size + 1023) / 1024))
            return 0;
    } else {
        (*sound)->start = shared_size;
        (*sound)->xms_handle = shared_handle;
        shared_size += sound_size;
        if (!xms_resize(shared_handle, (shared_size + 1023) / 1024))
            return 0;
    }
    left = (*sound)->size;
    move.src_handle = 0;
    move.src_ofs = (unsigned long)(void *)buffer;
    move.dst_handle = (*sound)->xms_handle;
    move.dst_ofs = (*sound)->start;
    if (!sound_file)
        return 0;
    do {
        move.length = fread(buffer, 1, left > CHUNK ? CHUNK : left, sound_file);
        if (volume != 32)
            for (i = 0; i < CHUNK; i++)
                buffer[i] = (unsigned)(buffer[i] * volume) >> 5;
        move.length = (move.length + 1) / 2 * 2;
        if (!xms_move(&move))
            return 0;
        move.dst_ofs += move.length;
        left -= move.length;
    } while (left > 0);
    return 1;
}

void free_sound(SOUND **sound)
{
    if (!sharing)
        xms_release(&(*sound)->xms_handle);
    free(*sound);
    *sound = NULL;
}

void free_voice(int n)
{
    in_use[n] = 0;
    voice[n].sound = NULL;
    voice[n].index = -1;
    voice[n].pos = 0;
    voice[n].loop = 0;
}

int start_sound(SOUND *sound, int index, int loop)
{
    int i = 0;
    int slot = -1;

    do {
        if (!in_use[i])
            slot = i;
        i++;
    } while (slot == -1 && i < VOICES);
    if (slot != -1) {
        voice[slot].sound = sound;
        voice[slot].index = index;
        voice[slot].pos = 0;
        voice[slot].loop = loop;
        voice_count++;
        in_use[slot] = 1;
    }
    return slot != -1;
}

void stop_sound(int index)
{
    int i;

    for (i = 0; i < VOICES; i++)
        if (voice[i].index == index) {
            free_voice(i);
            voice_count--;
        }
}

int sound_playing(int index)
{
    int i;

    for (i = 0; i < VOICES; i++)
        if (voice[i].index == index)
            return 1;
    return 0;
}

void update_voices(void)
{
    int i;

    for (i = 0; i < VOICES; i++)
        if (in_use[i])
            if (voice[i].pos >= voice[i].sound->size) {
                free_voice(i);
                voice_count--;
            }
}

void set_block(int block)
{
    current_block_ptr = block_ptr[current_block = block];
}

void clear_mix_buffer(void)
{
    _fmemset(mix_buffer, 0, sizeof(mix_buffer));
}

long linear_address(void *p)
{
    return ((unsigned long)FP_SEG(p) << 4) + FP_OFF(p);
}

void init_clip(void)
{
    int i;
    int value;

    for (i = -1024; i < 1024; i++) {
        value = i;
        value = value > -128 ? value : -128;
        value = value > 127 ? 127 : value;
        clip[i] = value + 128;
    }
}

void init_mixing(void)
{
    int i;

    for (i = 0; i < VOICES; i++)
        free_voice(i);
    voice_count = 0;
    if (sixteenbit) {
        buffer16 = buffer_memory = malloc(8 * BLOCK);
        /* DMA cannot cross a 64 KB border */
        if ((linear_address(buffer_memory) >> 1) % 65536L + 2 * BLOCK > 65536L)
            buffer16 += 2;
        for (i = 0; i < 2; i++)
            block_ptr[i] = &buffer16[i];
        buffer_addr = linear_address(buffer16);
        buffer_page = buffer_addr / 65536L;
        buffer_ofs = (buffer_addr >> 1) % 65536L;
        _fmemset(buffer16, 0, 4 * BLOCK);
    } else {
        buffer8 = buffer_memory = malloc(4 * BLOCK);
        if (linear_address(buffer_memory) % 65536L + 2 * BLOCK > 65536L)
            buffer8 += 2;
        for (i = 0; i < 2; i++)
            block_ptr[i] = &buffer8[i];
        buffer_addr = linear_address(buffer8);
        buffer_page = buffer_addr / 65536L;
        buffer_ofs = buffer_addr % 65536L;
        for (i = 0; i < 2; i++) {
            block_addr[i] = linear_address(block_ptr[i]);
            block_page[i] = block_addr[i] / 65536L;
            block_ofs[i] = block_addr[i] % 65536L;
        }
        _fmemset(buffer8, 0x80, 2 * BLOCK);
        init_clip();
    }
    clear_mix_buffer();
    set_block(0);
    interrupts = 0;
    start_dac();
}

void shutdown_mixing(void)
{
    stop_dac();
    free(buffer_memory);
}

void fetch_sound(SOUND *sound, long *pos, int length, int loop)
{
    long size;
    signed char *dest;
    void *to;
    XMS_MOVE move;

    size = sound->size;
    dest = voice_buffer;
    move.src_handle = sound->xms_handle;
    move.dst_handle = 0;
    do {
        move.length = length > size - *pos ? size - *pos : length;
        move.src_ofs = sound->start + *pos;
        *pos += move.length;
        if (loop)
            *pos %= size;
        move.dst_ofs = (unsigned long)(void *)dest;
        dest += move.length;
        length -= (int)move.length;
        move.length = (move.length + 1) / 2 * 2;
        xms_move(&move);
    } while (length > 0);
}

void mix_voice(VOICE *v)
{
    int length;

    if (v->loop)
        length = BLOCK;
    else
        length = v->sound->size - v->pos < BLOCK ? v->sound->size - v->pos : BLOCK;
    fetch_sound(v->sound, &v->pos, length, v->loop);
    asm {
        lea si, voice_buffer
        mov ax, ds
        mov es, ax
        lea di, mix_buffer
        mov cx, length
    }
mix:
    asm {
        mov al, [si]
        inc si
        cbw
        add es:[di], ax
        add di, 2
        dec cx
        jnz mix
    }
}

void mix_voices(void)
{
    int i;

    clear_mix_buffer();
    for (i = 0; i < VOICES; i++)
        if (in_use[i])
            mix_voice(&voice[i]);
}

void output16(void)
{
    asm {
        lea si, mix_buffer
        les di, current_block_ptr
        mov cx, BLOCK
    }
next:
    asm {
        mov ax, [si]
        add di, 2
        shl ax, 5
        add si, 2
        mov es:[di - 2], ax
        dec cx
        jnz next
    }
}

void output8(void)
{
    asm {
        push bp
        mov dx, ss
        pushf
        cli
        mov ax, ds
        mov ss, ax
        lds si, clip
        lea bp, mix_buffer
        les di, current_block_ptr
        mov cx, BLOCK
    }
next:
    asm {
        mov bx, [bp]
        inc di
        add bp, 2
        mov al, [bx + si]
        mov es:[di - 1], al
        dec cx
        jnz next
        mov ss, dx
        popf
        pop bp
    }
}

void output_block(void)
{
    if (sixteenbit)
        output16();
    else
        output8();
}

void start_block(void)
{
    outp(dma_mask_port, dma_stop_mask);
    outp(dma_clear_port, 0);
    outp(dma_mode_port, dma_mode);
    outp(dma_address_port, LO(block_ofs[current_block]));
    outp(dma_address_port, HI(block_ofs[current_block]));
    outp(dma_count_port, LO(BLOCK - 1));
    outp(dma_count_port, HI(BLOCK - 1));
    outp(dma_page_port, block_page[current_block]);
    outp(dma_mask_port, dma_start_mask);
    dsp_write(0x14);
    dsp_write(LO(BLOCK - 1));
    dsp_write(HI(BLOCK - 1));
}

void interrupt sb_handler()
{
    interrupts++;
    if (!autoinit) {
        start_block();
        output_block();
        set_block(!current_block);
    }
    update_voices();
    mix_voices();
    if (autoinit) {
        output_block();
        set_block(!current_block);
    }
    inp(irq_ack_port);
    outp(0xa0, 0x20);
    outp(0x20, 0x20);
}

void install_handler(void)
{
    disable();
    outp(pic_mask_port, inp(pic_mask_port) | irq_stop_mask);
    old_handler = _dos_getvect(irq_vector);
    _dos_setvect(irq_vector, sb_handler);
    outp(pic_mask_port, inp(pic_mask_port) & irq_start_mask);
    enable();
    handler_installed = 1;
}

void uninstall_handler(void)
{
    disable();
    outp(pic_mask_port, inp(pic_mask_port) | irq_stop_mask);
    _dos_setvect(irq_vector, old_handler);
    enable();
    handler_installed = 0;
}

void sb_exit(void)
{
    if (sb_initialized) {
        stop_dac();
        shutdown_sb();
    }
}
