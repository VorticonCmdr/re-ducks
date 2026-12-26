/* TCC: -ml -2 -G -K */
/* Ducks, the main file. */
#include <conio.h>
#include <ctype.h>
#include <dos.h>
#include <mem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "ducks.h"
#include "sound.h"
#include "stub.h"

#define ALL 0xff
#define NONE 0xff

int level_set = 0;
char text_lines = 0;
char text_column = 0;
char text2_lines = 0;
char text2_column = 0;
unsigned *frames[112] = {NULL};
char reach[111] = {0};
char fall_kind[111] = {0};
char tool_name[111] = {0};
char traits[111] = {0};
int next_action[111] = {0};
int options[6] = {1, 1, 0, 1, 1, 0};
char *out_of_memory = "Out of memory";
char cheat_count = 0;
int cheats[10] = {0};
char **cheat_words = NULL;
int logging = 0;
FILE *log_file = NULL;
signed char logged_dx = 0;
char *directions[5] = {"?", "LEFT", "STOP", "RIGHT", "?"};
int screen_width = 0;
int screen_height = 0;
int screen_left = 0;
void (*put_dot)(int x, int y, char color) = NULL;
char *owner = NULL;
int owner_code = 0;
int registered = 0;
char free_levels = 20;
char text_colors[2] = {0x5b, 0x6f};
Letter font[256] = {0};
int bounce[10] = {0, 1, 2, 2, 1, 0, -1, -2, -2, -1};
int bounce_step = 0;
List ducks = {0};
List extras = {0};
List tools = {0};
List dropped = {0};
List pointer = {0};
List signs = {0};
int ducks_right = 1;
char flash_palette[48] = {0};
int flashing = 0;
int flash_time = 0;
char tinted_palette[768] = {0};
char palette[768] = {0};
float tint[3] = {0};
float tint_amount = 0;
char base_palette[768] = {0};
char *screen = (char *)MK_FP(0xa000, 0);
Image world = {0};
Image background = {0};
char *colors = base_palette;
unsigned page_shown = 0;
unsigned page_drawn = 0x7d00;
int back_mask_x = 0;
int back_mask_y = 0;
View game_view = {0};
View panel_view = {0};
View full_view = {0};
View center_view = {0};
char plane = 0;
char back_x = 0;
char back_y = 0;
char back_dx = 0;
char back_dy = 0;
int *tool_ids = NULL;
int tool = 0;
char tool_index = 0;
char old_tool_index = 0;
char panel_time = 0;
char tool_count = 0;
List panel = {0};
int fade = 0;
signed char fade_dir = 0;
int fade_from = 0;
char walk_time = 0;
char walk_frame = 0;
char wave[32] = {0, 0, 0, 1, 1, 2, 3, 4, 6, 8, 10, 12, 13, 14, 15, 15,
                 16, 16, 16, 15, 15, 14, 13, 12, 10, 8, 6, 4, 3, 2, 1, 1};
char wave_start = 0;
char wave_speed = 1;
char char_index[256] = {0};
Spark *sparks = NULL;
char spark_colors[8] = {0x5c, 0x5d, 0x5e, 0x5c, 0x5d, 0x52, 0x64, 0x58};
int spark_count = 0;
int spark_max = 0;
int extra_sparks = 0;
long mouse_x = 0;
long mouse_y = 0;
int mouse_dx = 0;
int mouse_dy = 0;
int button_run = 0;
int button_use = 0;
int button_next = 0;
int button_any = 0;
int button_held = 0;
Anim sprites = {0};
Thing *near_thing = NULL;
int near_index = 0;
char smooth = 0;
unsigned key = 0;
Anim big_font = {0};
int menu_top = 0;
Menu *menu = NULL;
char pulse[16] = {16, 16, 17, 19, 23, 27, 29, 30, 30, 30, 29, 27, 23, 19, 17, 16};
int pulse_step = 0;
Menu main_menu = {0};
Menu game_menu = {0};
Menu options_menu = {0};
Menu quit_menu = {0};
Menu video_menu = {0};
Menu episode_menu = {0};
Menu sound_menu = {0};
Menu display_menu = {0};
Menu control_menu = {0};
Menu save_menu = {0};
Menu idle_menus = {0};
Menu help_menu = {0};
Menu button_menu = {0};
Menu end_menu = {0};
Menu demo_menu = {0};
char levels[3] = {12, 29, 16};
int digger = 0;
int digging = 0;
int tool_flying = 0;
int shot_steps = 0;
int shot_fall = 0;
Shot shot_left = {0};
Shot shot_right = {0};
Anim holes = {0};
int warp_x = 0;
int warp_y = 0;
int bonus_time = 0;
int combo_time = 0;
int return_level = 0;
int in_bonus = 0;
int was_bonus = 0;
char homes = 0;
int time_unit = 0;
unsigned time_left = 0;
unsigned fuse = 0;
unsigned ducks_left = 0;
int no_control = 0;
int no_drops = 0;
int level_state = 0;
char *level_name = NULL;
int needed = 0;
char music = 0;
int all_dead = 0;
int home_lost = 0;
int ticks = 0;
int next_life = 0;
int flags[7] = {0};
signed char back_speed = 0;
Solid *solids = NULL;
char solid_count = 0;
int level = 0;
int lives = 0;
int score = 0;
char demo_count = 0;
unsigned seed = 0;
Step *demo_tools = NULL;
Drop *demo_drops = NULL;
Step *demo_moves = NULL;
unsigned demo_tool_count = 0;
unsigned demo_drop_count = 0;
unsigned demo_move_count = 0;
unsigned demo_move = 0;
char box_colors[2][2] = {{0x50, 0x59}, {0x5c, 0x5d}};
int game_id = 0;
unsigned last_game_id = 0;
Score scores[10] = {0};
int graphics_on = 0;
Egg *eggs = NULL;
int egg_count = 0;
char block_kind = 0;
unsigned block_number = 0;
long block_offset = 0;
int block_found = 0;
int block_egg = 0;
Episode *episodes = NULL;
Episode *help_texts = NULL;
int episode_count = 0;
int help_count = 0;
FILE *data_file = NULL;
Episode *demos = NULL;
long pixels_left = 0;
char next_nibble = 0;
char have_nibble = 0;
char nibble_colors[16] = {0};
int buttons[3] = {1, 2, 0};

extern char ** far text;
extern char ** far text2;

#define sound_wanted options[0]
#define gore options[1]
#define smooth_scroll options[3]
#define pulsing options[4]
#define wide options[5]
#define volume levels[0]
#define speed_level levels[1]
#define brightness levels[2]

void set_video_mode(int mode);
void flip_page();
int create_image(Image &image, int border_x, int border_y, int extra, int must);
void show_message(char *message, char *detail);

void play_effect(int number, int index)
{
    if (sound_wanted)
        play_sample(number, index);
}

void init_char_index()
{
    char *s = "ABCDEFGHIJKLMNOPQRSTUVWXYZ/?:-_ !'123,987465`.x";
    int i;

    for (i = 0; i < 256; i++)
        char_index[i] = 27;
    for (i = 0; s[i]; i++)
        char_index[s[i]] = i;
    char_index['0'] = char_index['O'];
}

void set_video_mode(int mode)
{
    REGS r;

    r.h.ah = 0;
    r.h.al = mode;
    int86(0x10, &r, &r);
}

void clear_screen()
{
    unsigned i;

    outpw(0x3c4, 0xff02);
    for (i = 0; i < 64000U; i++)
        screen[i] = 0;
}

void flip_page()
{
    unsigned high, low, other;

    delay(31 - speed_level);
    while (inportb(0x3da) & 1)
        ;
    other = page_shown;
    page_shown = page_drawn;
    page_drawn = other;
    high = 0x0c | (page_shown & 0xff00);
    low = 0x0d | (page_shown << 8);
    outpw(0x3d4, high);
    outpw(0x3d4, low);
    while (!(inportb(0x3da) & 8))
        ;
    bounce_step++;
    bounce_step %= 10;
}

void wait_frames(int count)
{
    int i;

    for (i = 0; i < count; i++)
        flip_page();
}

void fatal_error(char *message, char *detail = NULL)
{
    if (graphics_on)
        set_video_mode(3);
    textcolor(14);
    textbackground(1);
    clreol();
    textcolor(7);
    textbackground(0);
    printf("DUCKS fatal error!\n\n");
    if (!detail)
        printf("OH NO: %s\n\n", message);
    else
        printf("OH NO: %s (%s)\n\n", message, detail);
    printf("Hit a key...\n\n");
    getch();
    clrscr();
    exit(1);
}

unsigned read_word(FILE *f)
{
    unsigned w;

    w = (fgetc(f) << 8) + fgetc(f);
    return w;
}

void write_word(unsigned w, FILE *f)
{
    fputc((char)(w >> 8), f);
    fputc((char)(w & 0xff), f);
}

void copy_string(char *from, char *&to)
{
    to = new char[_fstrlen(from) + 1];
    if (!to)
        fatal_error(out_of_memory);
    _fstrcpy(to, from);
}

/* Strings are stored with 1 added to every character */
char *read_string(FILE *f)
{
    char *s;
    int i, length;

    length = read_word(f);
    s = new char[length + 1];
    if (!s)
        fatal_error("No room for string");
    for (i = 0; i < length; i++)
        s[i] = fgetc(f) - 1;
    s[length] = 0;
    return s;
}

void write_string(FILE *f, char *s)
{
    int i, length;

    length = _fstrlen(s);
    write_word(length, f);
    for (i = 0; i < length; i++)
        fputc(s[i] + 1, f);
}

void alloc_eggs(int count)
{
    eggs = new Egg[count];
    if (!eggs)
        fatal_error(out_of_memory);
    block_found = 0;
}

int open_egg(char *path)
{
    char *name, *s;

    name = path;
    for (s = path; *s; s++)
        if (*s == '\\')
            name = s + 1;
        else
            *s = toupper(*s);
    eggs[egg_count].f = fopen(path, "rb");
    if ((eggs[egg_count].f == NULL) == 0) {
        copy_string(name, eggs[egg_count].name);
        eggs[egg_count].blocks = read_word(eggs[egg_count].f);
        eggs[egg_count].start = eggs[egg_count].blocks * 7 + 2;
        printf("Using file %s - %i slices\n", path, eggs[egg_count].blocks);
        egg_count++;
        return 1;
    } else {
        printf("Can't open file %s\n", path);
        return 0;
    }
}

void close_eggs()
{
    while (egg_count) {
        egg_count--;
        fclose(eggs[egg_count].f);
        delete eggs[egg_count].info;
        delete eggs[egg_count].name;
    }
    delete eggs;
}

/* Find a block in one data file, or in all of them, the last one first */
int find_block(char kind, char number, int set)
{
    int found = 0;
    int i = 0;
    int egg = egg_count;
    int end = 0;

    if (block_found)
        fatal_error("File slice already in use");
    if (set != ALL) {
        egg = set + 1;
        end = set;
    }
    while (!found && egg > end) {
        egg--;
        data_file = eggs[egg].f;
        fseek(data_file, 2, SEEK_SET);
        for (i = 0; i < eggs[egg].blocks; i++) {
            block_kind = fgetc(data_file);
            block_number = read_word(data_file);
            fread(&block_offset, 4, 1, data_file);
            if (block_kind == kind && block_number == number) {
                i = eggs[egg].blocks;
                fseek(data_file, block_offset + eggs[egg].start, SEEK_SET);
                found = 1;
            }
        }
    }
    block_found = found;
    block_egg = egg;
    return found;
}

void clear_find()
{
    block_found = 0;
}

int create_image(Image &image, int border_x, int border_y, int extra, int must)
{
    int y, x, i, ok;
    char size[32];

    sprintf(size, "GFX %u x %u", image.width, image.height);
    ok = 1;
    image.border_y = border_y;
    image.border_x = border_x;
    image.extra = extra;
    image.width += border_x << 1;
    image.height += border_y;
    image.row_mem = new char *[image.height];
    if (!image.row_mem) {
        if (must)
            fatal_error(out_of_memory, size);
        ok = 0;
    }
    if (ok) {
        y = 0;
        do {
            image.row_mem[y] = new char[image.width];
            if (!image.row_mem[y]) {
                if (must)
                    fatal_error(out_of_memory, size);
                for (i = y - 1; i >= 0; i--)
                    delete image.row_mem[i];
                delete image.row_mem;
                ok = 0;
            }
            if (ok)
                for (x = 0; x < image.width; x++)
                    image.row_mem[y][x] = 1;
            y++;
        } while (y < image.height && ok);
    }
    if (ok) {
        image.row_ptr = new char *[image.height + extra];
        if (!image.row_ptr) {
            if (must)
                fatal_error(out_of_memory, size);
            for (y = 0; y < image.height; y++)
                delete image.row_mem[y];
            delete image.row_mem;
            ok = 0;
        } else {
            for (y = 0; y < image.height; y++)
                image.row_ptr[y] = image.row_mem[y] + border_x;
            for (y = image.height; y < image.height + extra; y++)
                image.row_ptr[y] = image.row_ptr[image.height - 1];
            image.rows = image.row_ptr + border_y;
            image.width -= border_x << 1;
            image.height -= border_y;
        }
    }
    return ok;
}

void free_image(Image &image)
{
    int y;

    for (y = 0; y < image.height + image.border_y; y++)
        delete image.row_mem[y];
    delete image.row_mem;
    delete image.row_ptr;
}

void set_palette()
{
    int i;

    outportb(0x3c8, 0);
    for (i = 0; i < 768; i++)
        outportb(0x3c9, palette[i] >> 2);
}

void clear_color(char color)
{
    int i;

    i = color + (color << 1);
    colors[i] = 0;
    i++;
    colors[i] = 0;
    i++;
    colors[i] = 0;
    i++;
}

void black_out(char from, char to)
{
    int i;

    outportb(0x3c8, from);
    for (i = from; i < to; i++) {
        outportb(0x3c9, 0);
        outportb(0x3c9, 0);
        outportb(0x3c9, 0);
    }
    flip_page();
}

void put_pixel(int x, int y, char color)
{
    if (plane == (x & 3))
        screen[(y << 6) + (y << 4) + (x >> 2) + page_drawn] = color;
}

void put_pixel_wide(int x, int y, char color)
{
    if (plane == (x & 3))
        screen[(y << 6) + (y << 4) + (y << 3) + (y << 1) + (x >> 2) + page_drawn] = color;
}

void select_plane(char p)
{
    plane = p;
    outportb(0x3c4, 2);
    outportb(0x3c5, 1 << p);
}

void start_pixels()
{
    pixels_left = 0;
}

/* Pictures are stored in runs with up to 16 colours of their own */
char next_pixel()
{
    int i;

    if (!pixels_left) {
        for (i = 0; i < 16; i++)
            nibble_colors[i] = fgetc(data_file);
        have_nibble = 0;
        pixels_left = read_word(data_file);
    }
    pixels_left--;
    if (have_nibble) {
        have_nibble = 0;
        return nibble_colors[next_nibble];
    } else {
        have_nibble = 1;
        i = fgetc(data_file);
        next_nibble = i / 16;
        return nibble_colors[i & 15];
    }
}

int read_image(Image &image, int create, char kind, char number, int color,
               int shift_all, int row, int opaque, int set, int must)
{
    int first = color * 3;
    unsigned width, height, left, count;
    char c;
    int ok = 1;
    unsigned x, y;

    if (find_block(kind, number, set)) {
        width = read_word(data_file);
        height = read_word(data_file);
        count = fgetc(data_file);
        if (create) {
            image.width = width;
            image.height = height;
            ok = create_image(image, 0, 0, 0, must);
        }
        if (ok) {
            left = (image.width - width) >> 1;
            for (y = 0; y < count * 3; y++)
                colors[first + y] = fgetc(data_file);
            start_pixels();
            for (y = 0; y < height; y++)
                for (x = 0; x < width; x++) {
                    c = next_pixel();
                    if (c || opaque) {
                        image.rows[y + row][left + x] = c;
                        if (image.rows[y + row][left + x] || shift_all)
                            image.rows[y + row][left + x] += color;
                    }
                }
        }
        clear_find();
        return ok;
    } else
        return 0;
}

int load_image(Image &image, char kind, char number, int color, int shift_all, int set, int must)
{
    return read_image(image, 1, kind, number, color, shift_all, 0, 1, set, must);
}

int load_part(Image &image, char kind, char number, int color, int row, int set)
{
    return read_image(image, 0, kind, number, color, 0, row, 0, set, 1);
}

void draw_overlay(Image &image, View view, int row)
{
    char *from, *to;
    unsigned x, y;

    if (wide)
        for (y = view.top; y < view.bottom; y++) {
            from = &image.rows[row][plane];
            to = &screen[page_drawn + (y << 6) + (y << 4) + (y << 3) + (y << 1)];
            for (x = view.left + plane; x < view.right; x += 4) {
                if (*from)
                    to[x >> 2] = *from;
                from += 4;
            }
            row++;
        }
    else
        for (y = view.top; y < view.bottom; y++) {
            from = &image.rows[row][plane];
            to = &screen[page_drawn + (y << 6) + (y << 4)];
            for (x = view.left + plane; x < view.right; x += 4) {
                if (*from)
                    to[x >> 2] = *from;
                from += 4;
            }
            row++;
        }
}

void draw_image(Image &image, View view, int row)
{
    char *from, *to;
    unsigned x, y;

    if (wide)
        for (y = view.top; y < view.bottom; y++) {
            from = &image.rows[row][plane];
            to = &screen[page_drawn + (y << 6) + (y << 4) + (y << 3) + (y << 1)];
            for (x = view.left + plane; x < view.right; x += 4) {
                to[x >> 2] = *from;
                from += 4;
            }
            row++;
        }
    else
        for (y = view.top; y < view.bottom; y++) {
            from = &image.rows[row][plane];
            to = &screen[page_drawn + (y << 6) + (y << 4)];
            for (x = view.left + plane; x < view.right; x += 4) {
                to[x >> 2] = *from;
                from += 4;
            }
            row++;
        }
}

/* The whole screen, with the background where the world is empty */
void draw_full()
{
    unsigned back;
    char *to;
    unsigned x, y;
    int color;

    to = &screen[page_drawn];
    for (y = 0; y < screen_height; y++) {
        back = (y + back_y) & back_mask_y;
        for (x = plane; x < screen_width; x += 4) {
            color = world.rows[y][x];
            *to = color ? color : background.rows[back][x & back_mask_x];
            to++;
        }
    }
}

void draw_world(unsigned left, unsigned top)
{
    unsigned y, back, base, shift;
    int skip;
    unsigned line;
    char w;
    char *to;
    unsigned x, row;
    int color;

    base = (left >> 1) + back_x;
    skip = (screen_width - game_view.width) >> 2;
    line = game_view.top;
    w = wave_start;
    if (flags[2])
        w = w + (top >> 1) * wave_speed;
    to = &screen[(game_view.left >> 2) + ((line << 6) + (line << 4) + page_drawn)];
    if (wide)
        to += (line << 3) + (line << 1);
    shift = base;
    row = top;
    for (y = game_view.top; y < game_view.bottom; y++) {
        back = ((top >> 1) + back_y + y) & back_mask_y;
        if (flags[2]) {
            w &= 31;
            shift = base + wave[w];
            w += wave_speed;
        }
        for (x = plane; x < game_view.width; x += 4) {
            color = world.rows[row][left + x];
            *to = color ? color : background.rows[back][(x + shift) & back_mask_x];
            to++;
        }
        to += skip;
        row++;
    }
}

void center_axis(long target, long size, long &pos, int limit)
{
    pos = target - (size >> 1);
    if (pos > limit)
        pos = limit;
    if (pos < 0)
        pos = 0;
}

#define HALF ((2 << (smooth - 1)) - 1)

void scroll_axis(long target, long middle, long &pos, int limit)
{
    limit += HALF;
    target -= middle - HALF;
    target = limit < target ? limit : target < 0 ? 0 : target;
    pos += (target - pos) >> smooth;
}

/* Keep a place of the world in sight */
void scroll_to(long x, long y)
{
    if (smooth_scroll) {
        scroll_axis(x, game_view.width >> 1, game_view.x, world.width - game_view.width);
        scroll_axis(y, game_view.height >> 1, game_view.y, world.height - game_view.height);
    } else {
        if (x < game_view.x)
            game_view.x = x;
        if (y < game_view.y)
            game_view.y = y;
        if (x - game_view.x >= game_view.width)
            game_view.x = x - game_view.width + 1;
        if (y - game_view.y >= game_view.height)
            game_view.y = y - game_view.height + 1;
    }
}

void alloc_frame(Frame &frame)
{
    frame.data = new char[frame.width * frame.height];
    if (!frame.data)
        fatal_error(out_of_memory);
}

void load_anim(char number, char kind, Anim &anim, int set)
{
    unsigned y;
    int first;
    unsigned count;
    char *data;
    unsigned x, i;

    if (!find_block(kind, number, ALL) && !find_block(kind, number, set))
        fatal_error("Can't find animations");
    count = read_word(data_file);
    anim.count = count;
    anim.frames = new Frame[count];
    if (!anim.frames)
        fatal_error(out_of_memory);
    for (i = 0; i < count; i++) {
        anim.frames[i].width = fgetc(data_file);
        anim.frames[i].height = fgetc(data_file);
        alloc_frame(anim.frames[i]);
        anim.frames[i].ox = fgetc(data_file);
        anim.frames[i].oy = fgetc(data_file);
        data = anim.frames[i].data;
        for (y = 0; y < anim.frames[i].width; y++)
            for (x = 0; x < anim.frames[i].height; x++) {
                *data = fgetc(data_file);
                data++;
            }
    }
    x = fgetc(data_file);
    first = fgetc(data_file) * 3;
    for (i = 0; i < x * 3; i++)
        colors[i + first] = fgetc(data_file);
    clear_find();
}

void free_sprites(Anim &anim)
{
    unsigned i;

    for (i = 0; i < anim.count; i++)
        delete anim.frames[i].data;
    delete anim.frames;
}

void draw_frame(const int &number, int x, long y, Anim &anim, View &view, char shade)
{
    int i = 0;
    int skip = 0;
    int right, bottom;
    char c, left;
    Frame *frame;
    int px, py;

    left = view.left >> 2;
    frame = &anim.frames[number];
    x -= frame->ox;
    y += view.top - frame->oy;
    right = x + frame->width;
    bottom = y + frame->height;
    if (x < 0) {
        skip -= x;
        i -= x;
        x = 0;
    } else if (right > view.width) {
        skip += right - view.width;
        right = view.width;
    }
    if (y < view.top) {
        i -= (y - view.top) * frame->width;
        y = view.top;
    } else if (bottom > view.bottom)
        bottom = view.bottom;
    if (wide)
        for (py = y; py < bottom; py++) {
            for (px = x; px < right; px++) {
                c = frame->data[i];
                i++;
                if (c && plane == (px & 3))
                    screen[left + (py << 6) + (py << 4) + (py << 3) + (py << 1) + (px >> 2) + page_drawn] = c + shade;
            }
            i += skip;
        }
    else
        for (py = y; py < bottom; py++) {
            for (px = x; px < right; px++) {
                c = frame->data[i];
                i++;
                if (c && plane == (px & 3))
                    screen[(py << 6) + (py << 4) + (px >> 2) + page_drawn] = c + shade;
            }
            i += skip;
        }
}

/* The dots around a frame, in black */
void draw_outline(const int &number, int x, int y, Anim &anim, View &view)
{
    int i = 0;
    int skip = 0;
    int right, bottom;
    char c, left;
    Frame *frame;
    int px, py;

    left = view.left;
    frame = &anim.frames[number];
    x -= frame->ox;
    y += view.top - frame->oy;
    right = x + frame->width;
    bottom = y + frame->height;
    if (x < 1) {
        skip -= x - 1;
        i -= x - 1;
        x = 1;
    } else if (right > 319) {
        skip += right - 319;
        right = 319;
    }
    if (y <= view.top) {
        i -= (y - view.top - 1) * frame->width;
        y = view.top + 1;
    } else if (bottom >= view.bottom)
        bottom = view.bottom - 1;
    x += left;
    right += left;
    for (py = y; py < bottom; py++) {
        for (px = x; px < right; px++) {
            c = frame->data[i];
            i++;
            if (c) {
                put_dot(px, py - 1, 0);
                put_dot(px, py + 1, 0);
                put_dot(px + 1, py, 0);
                put_dot(px - 1, py, 0);
            }
        }
        i += skip;
    }
}

void mouse_motion(int &dx, int &dy)
{
    REGS r;

    r.x.ax = 11;
    int86(0x33, &r, &r);
    dx = r.x.cx;
    dy = r.x.dx;
}

int mouse_pressed(int button)
{
    REGS r;

    r.x.ax = 5;
    r.x.bx = button;
    int86(0x33, &r, &r);
    return r.x.bx;
}

int mouse_released(int button)
{
    REGS r;

    r.x.ax = 6;
    r.x.bx = button;
    int86(0x33, &r, &r);
    return r.x.bx;
}

int init_mouse()
{
    int dx, dy;
    REGS r;

    r.x.ax = 0;
    int86(0x33, &r, &r);
    mouse_motion(dx, dy);
    button_run = 0;
    button_use = 0;
    button_next = 0;
    button_held = 0;
    button_any = 0;
    mouse_pressed(0);
    mouse_pressed(1);
    mouse_released(0);
    mouse_released(1);
    return r.x.ax ? r.x.bx : 0;
}

void read_input(unsigned width, unsigned height)
{
    mouse_motion(mouse_dx, mouse_dy);
    int pressed[3] = {mouse_pressed(0), mouse_pressed(1), mouse_pressed(2)};
    int released[3] = {mouse_released(0), mouse_released(1), mouse_released(2)};

    if (pressed[buttons[0]])
        button_run = 1;
    if (released[buttons[0]])
        button_run = 0;
    button_next = pressed[buttons[1]];
    button_use = pressed[buttons[2]];
    button_any = pressed[0] || pressed[1] || pressed[2];
    if (button_any)
        button_held = 1;
    if (released[0] || released[1] || released[2])
        button_held = 0;
    mouse_x += mouse_dx;
    mouse_y += mouse_dy;
    if (mouse_x >= width)
        mouse_x = width - 1;
    else if (mouse_x < 0)
        mouse_x = 0;
    if (mouse_y >= height)
        mouse_y = height - 1;
    else if (mouse_y < 0)
        mouse_y = 0;
    if (kbhit()) {
        key = getch();
        if (key == '=')
            key = '+';
        if (!key)
            key = getch() + 256;
    } else
        key = 0;
}

char *font_letters = NULL;
char font_groups = 0;
int left_was_on = 0;
int right_was_on = 0;
char sinks = 0;
int demo_dir = 0;
char bonus_level = 0;
char hole_anim = 0;
int sound_on_card = 0;
char **tool_names = NULL;
char tool_name_count = 0;
char data_version = 0;
Image *messages[3] = {NULL};
View message_views[3] = {0};
char message_time[3] = {0};
int blinking = 0;
int totals[5] = {0};

void fill_image(Image &image, char color)
{
    int y;

    for (y = 0; y < image.height; y++)
        _fmemset(image.rows[y], color, image.width);
}

void clear_font()
{
    int i;

    for (i = 0; i < 256; i++)
        font[i].width = 0;
}

void load_font()
{
    char c, count, width, height;
    char *data;
    int i;

    clear_font();
    if (!find_block('F', 0, ALL))
        fatal_error("Can't find font");
    count = fgetc(data_file);
    font_letters = new char[count];
    if (!font_letters)
        fatal_error(out_of_memory);
    font_groups = count;
    for (i = 0; i < count; i++) {
        width = fgetc(data_file);
        height = fgetc(data_file);
        data = new char[width * height];
        if (!data)
            fatal_error(out_of_memory);
        c = fgetc(data_file);
        font_letters[i] = c;
        while (c) {
            font[c].width = width;
            font[c].height = height;
            font[c].data = data;
            c = fgetc(data_file);
        }
        fread(data, width, height, data_file);
    }
    clear_find();
}

int put_letter(char c, int x, int y)
{
    int px;
    char color;
    Letter *letter;
    int py, i;

    i = 0;
    letter = &font[c];
    for (px = 0; px < letter->width; px++)
        for (py = 0; py < letter->height; py++) {
            color = letter->data[i];
            i++;
            if (color)
                put_dot(x + px, y + py, text_colors[color]);
        }
    return letter->width ? letter->width - 1 : 1;
}

int draw_letter(Image &image, char c, int x, int y)
{
    int px;
    char color;
    Letter *letter;
    int py, i;

    i = 0;
    letter = &font[c];
    for (px = 0; px < letter->width; px++)
        for (py = 0; py < letter->height; py++) {
            color = letter->data[i];
            i++;
            if (color)
                image.rows[y + py][x + px] = text_colors[color];
        }
    return letter->width ? letter->width - 1 : 1;
}

int text_width(char *s)
{
    int i = 0;
    int width = 1;

    while (s[i]) {
        width += font[s[i]].width - 1;
        i++;
    }
    return width;
}

void draw_text(Image &image, char *s, int x, int y)
{
    int i = 0;

    while (s[i])
        x += draw_letter(image, s[i++], x, y);
}

int add_thing(List &list, unsigned x, unsigned y, int action, int speed)
{
    int i = list.count;

    if (i < list.max) {
        list.items[i].x = x;
        list.items[i].y = y;
        list.items[i].dx = 0;
        list.items[i].fall = 0;
        list.items[i].dir = 0;
        list.items[i].dy = 0;
        list.items[i].frame = 0;
        list.items[i].timer = 0;
        list.items[i].last_action = 0;
        list.items[i].action = action;
        list.items[i].speed = speed;
        list.count++;
        return 1;
    } else
        return 0;
}

void init_list(List &list, int max)
{
    list.max = max;
    list.count = 0;
    list.keep_order = 0;
    list.items = new Thing[max];
    list.current = NONE;
    if (!list.items)
        fatal_error(out_of_memory);
}

void copy_thing(List &list, int from, int to)
{
    list.items[to].x = list.items[from].x;
    list.items[to].y = list.items[from].y;
    list.items[to].dx = list.items[from].dx;
    list.items[to].fall = list.items[from].fall;
    list.items[to].dir = list.items[from].dir;
    list.items[to].dy = list.items[from].dy;
    list.items[to].frame = list.items[from].frame;
    list.items[to].timer = list.items[from].timer;
    list.items[to].last_action = list.items[from].last_action;
    list.items[to].action = list.items[from].action;
    list.items[to].speed = list.items[from].speed;
}

/* Letters of the menu font: only over what is not brighter */
void paste_shaded(int x, int y, Frame &frame, Image &image, char shade)
{
    int py, skip, right, bottom;
    int px, i;
    char c;

    i = 0;
    skip = 0;
    x -= frame.ox;
    y -= frame.oy;
    right = x + frame.width;
    bottom = y + frame.height;
    if (x < 0) {
        skip -= x;
        i -= x;
        x = 0;
    } else if (right > image.width) {
        skip += right - image.width;
        right = image.width;
    }
    if (y < 0) {
        i -= y * frame.width;
        y = 0;
    } else if (bottom > image.height)
        bottom = image.height;
    for (py = y; py < bottom; py++) {
        for (px = x; px < right; px++) {
            c = frame.data[i];
            i++;
            if (c && (c & 15) >= (image.rows[py][px] & 15))
                image.rows[py][px] = c + shade;
        }
        i += skip;
    }
}

void paste_outline(int x, int y, Frame &frame, Image &image)
{
    int skip, right, bottom;
    int px, py, i;
    char c;

    i = 0;
    skip = 0;
    x -= frame.ox;
    y -= frame.oy;
    right = x + frame.width;
    bottom = y + frame.height;
    if (x < 0) {
        skip -= x;
        i -= x;
        x = 0;
    } else if (right > image.width) {
        skip += right - image.width;
        right = image.width;
    }
    if (y < 0) {
        i -= y * frame.width;
        y = 0;
    } else if (bottom > image.height)
        bottom = image.height;
    for (py = y; py < bottom; py++) {
        for (px = x; px < right; px++) {
            c = frame.data[i];
            i++;
            if (c) {
                image.rows[py - 1][px] = 0;
                image.rows[py + 1][px] = 0;
                image.rows[py][px - 1] = 0;
                image.rows[py][px + 1] = 0;
            }
        }
        i += skip;
    }
}

void paste_frame(int x, int y, Frame &frame, Image &image)
{
    int py, skip, right, bottom;
    int px, i;
    char c;

    i = 0;
    skip = 0;
    x -= frame.ox;
    y -= frame.oy;
    right = x + frame.width;
    bottom = y + frame.height;
    if (x < 0) {
        skip -= x;
        i -= x;
        x = 0;
    } else if (right > image.width) {
        skip += right - image.width;
        right = image.width;
    }
    if (y < 0) {
        i -= y * frame.width;
        y = 0;
    } else if (bottom > image.height)
        bottom = image.height;
    for (py = y; py < bottom; py++) {
        for (px = x; px < right; px++) {
            c = frame.data[i];
            i++;
            if (c)
                image.rows[py][px] = c;
        }
        i += skip;
    }
}

/* Put an indestructible object (back) into the world */
void paste_solid(Solid &solid, Image &image)
{
    char *from, *to;
    int x, y, row;

    row = 0;
    for (y = solid.y; y < solid.y2; y++) {
        from = solid.image.rows[row];
        to = image.rows[y] + solid.x;
        for (x = solid.x; x < solid.x2; x++) {
            if (*to == 0)
                *to = *from;
            from++;
            to++;
        }
        row++;
    }
}

/* Cut the shape of a frame out of the world */
void cut_out(int x, int y, int number)
{
    int py, skip, right, bottom;
    char c;
    Frame *frame;
    int px, i;

    i = 0;
    skip = 0;
    frame = &sprites.frames[number];
    x -= frame->ox;
    y -= frame->oy;
    right = x + frame->width;
    bottom = y + frame->height;
    if (x < 0) {
        skip -= x;
        i -= x;
        x = 0;
    } else if (right > world.width) {
        skip += right - world.width;
        right = world.width;
    }
    if (y < 0) {
        i -= y * frame->width;
        y = 0;
    } else if (bottom > world.height)
        bottom = world.height;
    for (py = y; py < bottom; py++) {
        for (px = x; px < right; px++) {
            c = frame->data[i];
            i++;
            if (c)
                world.rows[py][px] = 0;
        }
        i += skip;
    }
    for (py = 0; py < solid_count; py++)
        paste_solid(solids[py], world);
}

int move_shot(Shot &shot, int dx)
{
    int i;

    if (shot.on)
        if (shot.y >= world.height || shot.x < 0)
            shot.on = 0;
        else
            for (i = 0; i < shot_steps; i++) {
                if (world.rows[shot.y][shot.x] && shot.on) {
                    play_effect(17, 1);
                    shot.on = 0;
                }
                shot.x += dx;
                shot.y += shot_fall;
            }
    return shot.on;
}

void move_shots()
{
    int y1, y2, left_on, right_on;
    int x1, x2;

    x1 = shot_left.x;
    y1 = shot_left.y;
    x2 = shot_right.x;
    y2 = shot_right.y;
    left_on = move_shot(shot_left, -1);
    right_on = move_shot(shot_right, 1);
    digging = left_was_on || right_was_on;
    if (left_was_on)
        paste_frame(x1, y1, holes.frames[rand() % holes.count], world);
    if (right_was_on && x1 != x2)
        paste_frame(x2, y2, holes.frames[rand() % holes.count], world);
    left_was_on = left_on;
    right_was_on = right_on;
}

void add_sparks(int x, int y, int count)
{
    int i;

    for (i = 0; i < count; i++)
        if (spark_count < spark_max) {
            sparks[spark_count].x = x << 3;
            sparks[spark_count].y = y << 3;
            sparks[spark_count].dx = (rand() & 15) - 7;
            sparks[spark_count].dy = -7 - (rand() & 15);
            sparks[spark_count].color = spark_colors[rand() & 7];
            sparks[spark_count].size = (rand() & 1) + 1;
            sparks[spark_count].life = 1;
            spark_count++;
        }
}

void continue_digging()
{
    if (digging && !tool_flying)
        switch (digger) {
        case 12:
        case 25:
            move_shots();
            break;
        default:
            digging = 0;
        }
}

void set_action(Thing &thing, int action)
{
    if (thing.action != action) {
        thing.action = action;
        thing.frame = 0;
    }
}

void kill_duck(Thing &duck, int always, int noise)
{
    if ((always || !cheats[2]) && duck.action != 3) {
        ducks_left--;
        if (noise)
            play_effect(5, 1);
        set_action(duck, 3);
        duck.dx = 0;
        add_sparks(duck.x, duck.y, 40);
    }
}

void kill_all()
{
    int i;

    for (i = 0; i < ducks.count; i++)
        kill_duck(ducks.items[i], 1, 0);
    if (!all_dead)
        play_effect(5, 1);
    all_dead = 1;
}

/* Digging far below the ground annoys somebody, and the third time is the last */
void check_depth(int &x, int y)
{
    int depth = 0;
    int hard = 0;

    y++;
    while (y < world.height && hard < 16) {
        if (world.rows[y][x] < 200)
            hard++;
        y++;
        depth++;
    }
    if (depth > 28) {
        show_message(text[sinks + 41], NULL);
        sinks++;
        if (sinks == 3)
            kill_all();
        else
            play_effect(45, 1);
    }
}

inline void stamp(int x, int y, int number)
{
    paste_frame(x, y, sprites.frames[number], world);
}

/* A tool has hit the ground */
void use_tool(int x, int y, int action)
{
    char pointed;

    digger = action;
    digging = 1;
    switch (action) {
    case 54:
    case 24:
        play_effect(9, 1);
        add_thing(extras, x, y, 23, 0);
        cut_out(x, y, frames[23][0]);
        digging = 0;
        break;
    case 12:
    case 25:
        check_depth(x, y);
        pointed = action == 12;
        shot_left.y = y - 1;
        shot_left.x = x;
        shot_right.y = y - 1;
        shot_right.x = x;
        shot_left.on = 1;
        shot_right.on = 1;
        shot_steps = 4 - pointed;
        shot_fall = pointed;
        left_was_on = 1;
        right_was_on = 1;
        break;
    case 14:
        play_effect(34, 1);
        digging = 0;
        stamp(x, y, frames[action][0]);
        break;
    default:
        play_effect(14, 1);
        digging = 0;
        stamp(x, y, frames[action][0]);
    }
}

void move_thing(Thing &thing, int flying, int remote)
{
    int dy, dx;
    int lowest = -5;
    int start, clear, hit;
    int limit = 4;
    long target;
    int done = 0;
    int tried = 0;
    int run = 1;
    int k, i;

    switch (fall_kind[thing.action]) {
    case 4:
        limit = 0;
        break;
    case 3:
        thing.y--;
        return;
    case 2:
        return;
    case 1:
        limit = 2;
        break;
    }
    switch (thing.action) {
    case 74:
        if (--thing.y)
            if (world.rows[thing.y][thing.x])
                thing.speed = 1;
            else {
                if (thing.speed)
                    set_action(thing, 2);
            }
        else
            set_action(thing, 2);
        return;
    case 82:
        thing.dy = -4;
        run = 1;
        break;
    case 83:
        run = 1;
        break;
    case 37:
        if (thing.timer++ == 32) {
            set_action(thing, 38);
            thing.timer = 0;
        }
        break;
    case 38:
        thing.timer += 2;
        if (thing.timer >= 10) {
            set_action(thing, 34);
            thing.timer = 0;
        }
        break;
    case 30:
        if (all_dead)
            kill_duck(thing, 1, 0);
        limit = -1;
        run = 1;
        break;
    case 54:
        thing.dy = -2;
        break;
    case 79:
    case 81:
        limit = 0;
        thing.dx = (mouse_x + 4 - thing.x) >> 3;
        run = 1;
        break;
    case 1:
        if (remote) {
            thing.dx = demo_dir;
            run = thing.dx != 0;
        } else {
            thing.dx = (thing.x < mouse_x) - (thing.x > mouse_x);
            run = button_run;
        }
        thing.timer = 0;
        break;
    case 28:
    case 64:
        thing.dx = (thing.fall < 15) + 1;
        break;
    case 51:
    case 65:
        thing.dx = -(thing.fall < 15) - 1;
        break;
    case 2:
        target = thing.leader->old_x - thing.lag * thing.dir;
        thing.dx = (thing.x < target) - (thing.x > target);
        run = thing.group;
        thing.timer = 0;
        break;
    case 4:
        if (flags[1]) {
            target = (world.rows[thing.y + 1][thing.x + 2] == 0) - (world.rows[thing.y + 1][thing.x - 2] == 0);
            if (thing.dy < 4) {
                if (!(rand() & 3)) {
                    if (thing.speed > 0)
                        thing.speed--;
                    if (thing.speed < 0)
                        thing.speed++;
                }
            } else
                thing.timer = 5;
            thing.speed = (int)target + (int)target + thing.speed;
            if (thing.speed < -12)
                thing.speed = -12;
            if (thing.speed > 12)
                thing.speed = 12;
            target = thing.dx;
            thing.dx = (thing.speed > 0) - (thing.speed < 0);
            if (thing.dx != target) {
                if (thing.timer) {
                    thing.dx = 0;
                    thing.speed = 0;
                }
                thing.timer = 0;
            } else if (thing.timer)
                thing.timer--;
            run = 1;
        } else
            run = 0;
        break;
    case 67:
        add_sparks(thing.x, thing.y, 1);
        break;
    default:
        if (traits[thing.action] & 1) {
            if (thing.dx == 0)
                thing.dx = (ducks_right << 1) - 1;
            run = 1;
        } else
            run = 0;
    }
    if (!run)
        thing.dx = 0;
    if (thing.dy < limit)
        thing.dy++;
    start = thing.dy >> 1;
    dx = thing.dx;
    while (!done) {
        dy = thing.dy;
        hit = 0;
        if (!dx) {
            done = 1;
            switch (thing.action) {
            case 30:
                play_effect(1, 1);
                set_action(thing, 0);
                add_thing(ducks, thing.x, thing.y, 2, 0);
                break;
            case 82:
                set_action(thing, 83);
            case 83:
                use_tool(thing.x, thing.y, 24);
                score += 5;
                thing.dx = -thing.dx;
                break;
            default:
                if (traits[thing.action] & 1)
                    thing.dx = -thing.dx;
            }
        }
        for (i = start; i > lowest; i--) {
            if (tried)
                dy = i << 1;
            tried = 1;
            if (!world.rows[i + thing.y][thing.x + dx]) {
                clear = 1;
                k = i - 1;
                do {
                    clear &= !world.rows[k + thing.y][thing.x + dx];
                    k--;
                } while (k >= 0);
                if (clear) {
                    thing.x += dx;
                    if (thing.x < 0)
                        thing.x = 0;
                    if (thing.x >= world.width)
                        thing.x = world.width - 1;
                    thing.y += i;
                    thing.dy = dy;
                    thing.fall++;
                    i = -5;
                    done = 1;
                }
            } else
                hit = 1;
        }
        lowest = 0;
        dx -= thing.dx;
    }
    if (thing.action && hit)
        if (flying) {
            use_tool(thing.x, thing.y, thing.action);
            set_action(thing, 0);
            tool_flying = 0;
        } else {
            switch (thing.action) {
            case 1:
            case 2:
            case 4:
                if (thing.fall > 50)
                    kill_duck(thing, 0, 1);
                break;
            case 28:
            case 51:
                if (thing.fall > 50)
                    kill_duck(thing, 0, 1);
                else {
                    set_action(thing, 1);
                    thing.dx = 0;
                }
                break;
            case 64:
            case 65:
                if (thing.fall > 50)
                    kill_duck(thing, 0, 1);
                else {
                    set_action(thing, 2);
                    thing.dx = 0;
                }
                break;
            case 57:
            case 75:
                if (thing.fall > 8) {
                    play_effect(24, 1);
                    set_action(thing, 75);
                    fuse = 0;
                }
                break;
            case 49:
                set_action(thing, 50);
                play_effect(16, 3);
                add_sparks(thing.x, thing.y, 40);
                break;
            case 83:
                set_action(thing, 82);
                use_tool(thing.x, thing.y, 24);
                score += 5;
                break;
            case 67:
            case 68:
            case 69:
                if (thing.fall > 8) {
                    thing.dy = 2 - (thing.fall >> 2) - (rand() & 3);
                    if (thing.dy < -8)
                        thing.dy = -8;
                    set_action(thing, 67);
                } else if (thing.action == 67)
                    set_action(thing, (rand() & 1) + 68);
                break;
            }
            thing.fall = 0;
        }
    if (thing.y >= world.height + 10 - 2 || thing.y <= 1) {
        switch (thing.action) {
        case 6:
        case 7:
        case 8:
        case 9:
        case 10:
            home_lost = 1;
            break;
        case 1:
        case 2:
        case 4:
        case 28:
        case 30:
        case 32:
        case 33:
        case 51:
        case 64:
        case 65:
        case 74:
            play_effect(7, 1);
            ducks_left--;
            break;
        case 19:
            play_effect(37, 1);
            break;
        case 40:
            play_effect(36, 1);
            break;
        case 82:
            set_action(thing, 83);
        case 83:
            if (!all_dead && !add_thing(ducks, tools.items[0].x, 100, 84, 0))
                ducks_left--;
            break;
        case 57:
        case 70:
        case 71:
        case 75:
            play_effect(25, 1);
            score += 25;
            show_message(text[45], NULL);
            fuse = 0;
        }
        set_action(thing, 0);
        if (flying)
            tool_flying = 0;
    }
}

void init_flash()
{
    int i, c;

    for (i = 0; i < 48; i++) {
        c = (base_palette[192 + i] >> 1) + (base_palette[192 + i] >> 2) + 64;
        c = c * (brightness + 6);
        c /= 19;
        if (c > 255)
            c = 255;
        flash_palette[i] = c;
    }
}

void load_background(int number, int set)
{
    if (!load_image(background, 'B', number, 64, 1, set, 1)
        && !load_image(background, 'B', number, 64, 1, 0, 1))
        fatal_error("Can't load background image");
    back_mask_x = background.width - 1;
    back_mask_y = background.height - 1;
    init_flash();
}

void set_view(View &view, unsigned top, unsigned bottom, unsigned left, unsigned right)
{
    view.top = top;
    view.bottom = bottom;
    view.left = left;
    view.right = right;
    view.x = 0;
    view.y = 0;
    view.width = right - left;
    view.height = bottom - top;
}

void new_image(Image &image, int width, int height)
{
    image.width = width;
    image.height = height;
    create_image(image, 0, 0, 0, 1);
}

void free_anim(Anim &anim)
{
    unsigned i;

    for (i = 0; i < anim.count; i++)
        delete anim.frames[i].data;
    delete anim.frames;
}

void load_level()
{
    int x, i, back, speed, sound_count;
    char random_ducks = 0;
    char spare = 0;
    char count;
    int tx, ty;
    int has_mine;
    char tile_set;
    int kind;
    char ambient[32];
    Image tiles;
    Image map;
    int y, k;

    extra_sparks = 0;
    logging = 0;
    free_samples();
    init_list(signs, 1);
    init_list(dropped, 1);
    if (!find_block('L', level, level_set)) {
        char s[10];

        sprintf(s, "%i", level);
        fatal_error("Can't find level", s);
    }
    tile_set = fgetc(data_file);
    hole_anim = fgetc(data_file);
    x = fgetc(data_file);
    new_image(map, x, fgetc(data_file));
    for (y = 0; y < map.height; y++)
        for (x = 0; x < map.width; x++)
            map.rows[y][x] = fgetc(data_file);
    back = fgetc(data_file);
    tool_count = fgetc(data_file);
    if (tool_count) {
        tool_ids = new int[tool_count];
        if (!tool_ids)
            fatal_error(out_of_memory);
        for (i = 0; i < tool_count; i++) {
            tool_ids[i] = fgetc(data_file);
            if (tool_ids[i] == 80)
                spare = 16;
        }
    } else {
        tool_ids = new int[1];
        tool_ids[0] = 0;
    }
    count = fgetc(data_file);
    init_list(tools, count + spare);
    tools.keep_order = 1;
    homes = 0;
    needed = 0;
    has_mine = 0;
    while (count--) {
        tx = read_word(data_file);
        ty = read_word(data_file);
        kind = fgetc(data_file);
        speed = 5;
        switch (kind) {
        case 81:
            add_thing(tools, tx, ty, kind, speed);
            break;
        case 79:
            add_thing(tools, tx, ty, kind, speed);
            random_ducks = 16;
            break;
        case 66:
            add_thing(tools, tx, ty, kind, speed);
            has_mine = 1;
            break;
        case 77:
            if (cheats[9] || level != return_level)
                add_thing(tools, tx, ty, kind, speed);
            break;
        case 6:
        case 7:
        case 8:
        case 9:
        case 10:
            homes++;
            speed = kind - 5;
            needed += speed;
        default:
            if (traits[kind] & 2) {
                extra_sparks += 2;
                add_thing(signs, tx, ty, kind, 5);
            } else
                add_thing(tools, tx, ty, kind, speed);
        }
    }
    ducks_left = fgetc(data_file);
    init_list(ducks, ducks_left + random_ducks + ((tools.items[0].action == 81) << 3));
    if (has_mine)
        init_list(extras, ducks_left + 5);
    else
        init_list(extras, 5);
    for (i = 0; i < ducks_left; i++) {
        tx = read_word(data_file);
        ty = read_word(data_file);
        add_thing(ducks, tx, ty, 4, 0);
    }
    if (tools.items[0].action == 81) {
        add_thing(ducks, 160, 100, 83, 0);
        ducks.items[0].dx = (rand() & 2) - 1;
    }
    ducks_left += random_ducks >> 1;
    ducks_left += tools.items[0].action == 81;
    i = fgetc(data_file);
    if (random_ducks == 0 && i < ducks.count) {
        ducks.current = i;
        set_action(ducks.items[i], 1);
    }
    level_name = read_string(data_file);
    for (i = 0; i < 7; i++)
        flags[i] = fgetc(data_file);
    back_speed = fgetc(data_file);
    time_unit = read_word(data_file);
    i = fgetc(data_file);
    if (ducks.current)
        ducks.items[ducks.current].dx = i - 1;
    music = fgetc(data_file);
    sound_count = fgetc(data_file);
    for (y = 0; y < sound_count; y++)
        ambient[y] = fgetc(data_file);
    solid_count = fgetc(data_file);
    solids = new Solid[solid_count];
    if (!solids)
        fatal_error(out_of_memory);
    for (y = 0; y < solid_count; y++) {
        solids[y].id = fgetc(data_file);
        solids[y].x = read_word(data_file);
        solids[y].y = read_word(data_file);
    }
    bonus_level = fgetc(data_file);
    tint_amount = fgetc(data_file) / 256.0;
    tint[0] = fgetc(data_file) / 256.0;
    tint[1] = fgetc(data_file) / 256.0;
    tint[2] = fgetc(data_file) / 256.0;
    clear_find();
    for (y = 0; y < solid_count; y++) {
        if (!load_image(solids[y].image, 'Q', solids[y].id, 80, 0, level_set, 1)
            && !load_image(solids[y].image, 'Q', solids[y].id, 80, 0, 0, 1)) {
            char s[8];

            sprintf(s, "%i", 0);
            fatal_error("Can't load solid object image", s);
        }
        solids[y].x2 = solids[y].x + solids[y].image.width;
        solids[y].y2 = solids[y].y + solids[y].image.height;
    }
    world.width = map.width * 20;
    world.height = map.height * 20;
    create_image(world, 1, 1, 10, 1);
    if (!load_image(tiles, 'T', tile_set, 16, 0, level_set, 1)
        && !load_image(tiles, 'T', tile_set, 16, 0, 0, 1)) {
        char s[8];

        sprintf(s, "%i", tile_set);
        fatal_error("Can't load tiles", s);
    }
    for (y = 0; y < map.height; y++)
        for (x = 0; x < map.width; x++) {
            i = map.rows[y][x];
            for (k = 0; k < 20; k++)
                _fmemcpy(world.rows[k + y * 20] + x * 20, tiles.rows[k + i * 20], 20);
        }
    free_image(tiles);
    free_image(map);
    for (y = 0; y < solid_count; y++)
        paste_solid(solids[y], world);
    for (i = 0; i < random_ducks >> 1; i++) {
        do {
            tx = (rand() & 255) + 32;
            ty = (rand() & 63) + 2;
        } while (world.rows[ty][tx]);
        add_thing(ducks, tx, ty, 4, 0);
    }
    load_background(back, level_set);
    text_colors[1] = 111;
    x = world.width > screen_width ? 0 : (screen_width - world.width) >> 1;
    k = screen_height - 40;
    y = world.height > k ? 0 : (k - world.height) >> 1;
    set_view(game_view, y, k - y, x, screen_width - x);
    if (volume)
        for (y = 0; y < sound_count; y++)
            load_ambient(ambient[y], volume);
}

inline void set_rate(unsigned rate)
{
    if (sound_on_card)
        set_sampling_rate(rate);
}

void free_level()
{
    int i;

    flags[0] = 0;
    flags[3] = 0;
    set_rate(11000);
    free_image(background);
    free_image(world);
    for (i = 0; i < solid_count; i++)
        free_image(solids[i].image);
    delete solids;
    delete dropped.items;
    delete signs.items;
    delete ducks.items;
    delete extras.items;
    delete tools.items;
    delete tool_ids;
}

void load_texts(char number, char **&lines, char &count, char *complaint, char set)
{
    int i;

    if (!find_block('H', number, set))
        fatal_error(complaint);
    count = fgetc(data_file);
    lines = new char *[count];
    if (!lines)
        fatal_error(out_of_memory);
    for (i = 0; i < count; i++)
        lines[i] = read_string(data_file);
    clear_find();
}

void load_all_texts()
{
    load_texts(255, tool_names, tool_name_count, "Can't find tool names", ALL);
    load_texts(253, text, text_lines, "No menu text", ALL);
    load_texts(251, text2, text2_lines, "No v1.2 extended text", ALL);
    load_texts(254, cheat_words, cheat_count, "No cheats section", 0);
    if (text_lines != 83)
        fatal_error("Incorrect number of lines in menu text slice");
    if (text2_lines != 15)
        fatal_error("Incorrect number of lines in extended text slice");
    if (cheat_count != 10)
        fatal_error("Incorrect number of cheats");
}

/* Line the free ducks up behind a leader, the nearest one first */
void line_up(Thing *leader, long distance)
{
    int place;
    long best, d;
    int i, next;

    if (leader->dx)
        leader->dir = leader->dx;
    if (leader->dir)
        for (place = 1; place <= ducks.count; place++) {
            best = distance;
            next = -1;
            for (i = 0; i < ducks.count; i++)
                if (i != ducks.current) {
                    d = abs(ducks.items[i].x - leader->x) + (abs(ducks.items[i].y - leader->y) >> 1);
                    if (d < best && ducks.items[i].group == 0) {
                        next = i;
                        best = d;
                    }
                }
            if (next != -1) {
                if (ducks.items[next].action == 4)
                    set_action(ducks.items[next], 2);
                ducks.items[next].dir = leader->dir;
                ducks.items[next].lag = 8;
                ducks.items[next].group = place;
                ducks.items[next].leader = leader;
                leader = &ducks.items[next];
            } else
                place = ducks.count;
        }
}

void line_up_all()
{
    int i;

    for (i = 0; i < ducks.count; i++) {
        ducks.items[i].group = 0;
        if (ducks.items[i].action == 2)
            set_action(ducks.items[i], 4);
    }
    if (signs.count)
        line_up(signs.items, 50);
    if (ducks.current != NONE)
        line_up(&ducks.items[ducks.current], 50);
}

void keep_places(List &list)
{
    int i;

    for (i = 0; i < list.count; i++) {
        list.items[i].old_x = list.items[i].x;
        list.items[i].old_y = list.items[i].y;
    }
}

/* Take out what has disappeared */
void clean_list(List &list)
{
    int i;

    for (i = 0; i < list.count; i++)
        if (!list.items[i].action) {
            if (list.current == i)
                list.current = NONE;
            if (list.keep_order) {
                list.count--;
                for (int k = i; k < list.count; k++)
                    copy_thing(list, k + 1, k);
                i--;
            } else {
                if (list.current == list.count - 1)
                    list.current = i;
                copy_thing(list, --list.count, i--);
            }
        } else {
            if (list.items[i].last_action != list.items[i].action)
                list.items[i].frame = 0;
            list.items[i].last_action = list.items[i].action;
        }
}

/* What happens where a duck and a tool meet */
void touch_things()
{
    int n;
    int i, k;

    for (i = 0; i < ducks.count; i++)
        switch (ducks.items[i].action) {
        case 1:
        case 2:
        case 4:
        case 64:
        case 65:
        case 83:
            for (k = 0; k < tools.count; k++)
                if (abs(ducks.items[i].x - tools.items[k].x) < reach[tools.items[k].action])
                    if (abs(ducks.items[i].y - tools.items[k].y) < 3 && ducks.items[i].action)
                        switch (tools.items[k].action) {
                        case 81:
                            set_action(ducks.items[i], 82);
                            if (ducks.items[i].x > tools.items[k].x)
                                ducks.items[i].dx = ((ducks.items[i].x - tools.items[k].x) >> 3) + 1;
                            else
                                ducks.items[i].dx = -(((tools.items[k].x - ducks.items[i].x) >> 3) + 1);
                            play_effect(4, 1);
                            break;
                        case 46:
                            if (ducks.items[i].action == 1) {
                                play_effect(13, 1);
                                set_action(tools.items[k], 47);
                                score += 20;
                            }
                            break;
                        case 6:
                        case 7:
                        case 8:
                        case 9:
                        case 10:
                            if (ducks.items[i].action != 1) {
                                ducks_left--;
                                needed--;
                                set_action(ducks.items[i], 0);
                                ducks.items[i].y = -40;
                                set_action(tools.items[k], 26);
                                tools.items[k].speed--;
                                play_effect(4, 1);
                                score += (combo_time >> 4) + (bonus_time >> 8) + 5;
                                combo_time = 160;
                            }
                            break;
                        case 72:
                            if (ducks.items[i].action != 1) {
                                play_effect(31, 1);
                                set_action(tools.items[k], 73);
                                set_action(ducks.items[i], 74);
                                ducks.items[i].speed = 0;
                                ducks.items[i].dy = -4;
                                ducks.items[i].y = tools.items[k].y;
                                ducks.items[i].x = tools.items[k].x;
                                score += 30;
                            }
                            break;
                        case 31:
                            if (ducks.items[i].action != 1 && ducks.items[i].dx) {
                                set_action(ducks.items[i], 0);
                                set_action(tools.items[k], 30);
                                tools.items[k].dx = ducks.items[i].dx > 0 ? 1 : -1;
                                tools.items[k].dy = -1;
                                play_effect(20, 1);
                                score += 20;
                            }
                            break;
                        case 11:
                        case 88:
                            kill_duck(ducks.items[i], 0, 1);
                            break;
                        case 77:
                            if (ducks.items[i].action == 1) {
                                set_action(ducks.items[i], 78);
                                play_effect(42, 1);
                            }
                            break;
                        case 57:
                        case 75:
                            if (!cheats[2]) {
                                set_action(ducks.items[i], 0);
                                ducks_left--;
                                set_action(tools.items[k], (tools.items[k].dx == 1) + 70);
                                play_effect(29, 1);
                                fuse = 50;
                                tools.current = k;
                            }
                            break;
                        case 45:
                            if (!cheats[2]) {
                                play_effect(15, 1);
                                set_action(ducks.items[i], 53);
                                ducks.items[i].dy = -5;
                                ducks_left--;
                            }
                            break;
                        case 34:
                            if (ducks.items[i].action != 1) {
                                set_action(ducks.items[i], 36);
                                set_action(tools.items[k], 35);
                                tools.items[k].timer = 0;
                            }
                            break;
                        case 89:
                            score += 10;
                            set_action(tools.items[k], 90);
                            play_effect(44, 1);
                            break;
                        case 55:
                            if (ducks.items[i].action == 1) {
                                ducks.items[i].x = tools.items[k].x;
                                warp_x = tools.items[k + 1].x;
                                warp_y = tools.items[k + 1].y;
                                set_action(ducks.items[i], 32);
                                play_effect(10, 1);
                            }
                            break;
                        case 56:
                            if (ducks.items[i].action == 1)
                                set_action(tools.items[k], 59);
                            break;
                        case 66:
                            if (!cheats[2]) {
                                set_action(ducks.items[i], 0);
                                ducks_left--;
                                n = extras.count;
                                if (add_thing(extras, ducks.items[i].x, ducks.items[i].y - 10, 67, 0)) {
                                    extras.items[n].dy = -5 - (rand() & 3);
                                    extras.items[n].dx = ((rand() & 1) << 1) - 1;
                                }
                                play_effect(30, 1);
                            }
                            break;
                        case 60:
                            switch (ducks.items[i].action) {
                            case 64:
                            case 65:
                                break;
                            default:
                                ducks.items[i].y = tools.items[k].y;
                                ducks.items[i].x = tools.items[k].x;
                                set_action(tools.items[k], 62);
                                if (ducks.items[i].action == 1)
                                    set_action(ducks.items[i], 51);
                                else
                                    set_action(ducks.items[i], 65);
                                play_effect(27, 1);
                                ducks.items[i].dy = -7;
                                ducks.items[i].fall = 0;
                            }
                            break;
                        case 61:
                            set_action(tools.items[k], 63);
                            if (ducks.items[i].action == 1)
                                set_action(ducks.items[i], 28);
                            else
                                set_action(ducks.items[i], 64);
                            play_effect(27, 1);
                            ducks.items[i].dy = -7;
                            ducks.items[i].fall = 0;
                            break;
                        case 79:
                            ducks_left--;
                            needed--;
                            set_action(ducks.items[i], 0);
                            ducks.items[i].y = -40;
                            play_effect(20, 1);
                            score += (combo_time >> 4) + (bonus_time >> 8) + 5;
                            combo_time = 160;
                            break;
                        }
            break;
        }
}

/* The switch: traps go off, others come on */
void toggle_traps()
{
    int i;

    for (i = 0; i < tools.count; i++)
        switch (tools.items[i].action) {
        case 45:
            set_action(tools.items[i], 44);
            break;
        case 44:
            set_action(tools.items[i], 45);
            break;
        }
}

/* A line of text at the bottom left; the two before it move up */
void show_message(char *message, char *detail)
{
    Image *oldest;
    char i;
    char s[100];

    if (message) {
        if (detail)
            sprintf(s, "%s %s", message, detail);
        else
            sprintf(s, "%s", message);
        oldest = messages[0];
        for (i = 0; i < 2; i++) {
            messages[i] = messages[i + 1];
            message_views[i].right = message_views[i + 1].right;
            message_time[i] = message_time[i + 1];
        }
        message_time[2] = 100;
        messages[2] = oldest;
        fill_image(*messages[2], 0);
        draw_text(*messages[2], s, 0, 0);
        message_views[2].right = text_width(s) + game_view.left + 4;
    }
}

/* Next picture of everything; what comes after the last one */
void animate(List &list)
{
    int i, go_on;

    for (i = 0; i < list.count; i++) {
        list.items[i].frame++;
        if (frames[list.items[i].action][list.items[i].frame >> 1] == 999) {
            go_on = 1;
            switch (list.items[i].action) {
            case 84:
                list.items[i].dx = (rand() & 2) - 1;
                break;
            case 71:
                list.items[i].dx = 1;
                break;
            case 70:
                list.items[i].dx = -1;
                break;
            case 47:
                toggle_traps();
                break;
            case 26:
                list.items[i].dy = -4;
                break;
            case 32:
                list.items[i].x = warp_x;
                list.items[i].y = warp_y;
                list.items[i].dy = 0;
                list.items[i].fall = 0;
                list.items[i].dir = 0;
                break;
            case 35:
                list.items[i].y -= 10;
                break;
            case 36:
                kill_duck(list.items[i], 0, 1);
                go_on = cheats[2];
                break;
            case 78:
                ducks_left--;
                level_state = 1;
                in_bonus = 1;
                return_level = level;
                break;
            case 27:
                set_action(list.items[i], list.items[i].speed + 5);
                if (list.items[i].speed <= 0) {
                    if (--homes == 0)
                        level_state = 1;
                    set_action(list.items[i], 5);
                    show_message(text[44], NULL);
                    score += 25;
                    play_effect(12, 1);
                }
                break;
            }
            if (go_on) {
                list.items[i].action = next_action[list.items[i].action];
                list.items[i].frame = 0;
            }
        }
    }
}

void remove_spark(int i)
{
    spark_count--;
    sparks[i].x = sparks[spark_count].x;
    sparks[i].y = sparks[spark_count].y;
    sparks[i].dx = sparks[spark_count].dx;
    sparks[i].dy = sparks[spark_count].dy;
    sparks[i].color = sparks[spark_count].color;
    sparks[i].size = sparks[spark_count].size;
    sparks[i].life = sparks[spark_count].life;
}

void move_sparks()
{
    int i, x, y;

    for (i = 0; i < spark_count; i++) {
        sparks[i].x += sparks[i].dx;
        sparks[i].y += sparks[i].dy;
        sparks[i].dy++;
        if (sparks[i].x > world.width << 3 || sparks[i].y > world.height << 3) {
            remove_spark(i);
            i--;
        } else {
            x = sparks[i].x >> 3;
            y = sparks[i].y >> 3;
            if (world.rows[y][x])
                if (sparks[i].life) {
                    if (gore)
                        world.rows[y][x] = sparks[i].color;
                    sparks[i].dy = 8;
                    sparks[i].size--;
                    if (sparks[i].size == 0) {
                        remove_spark(i);
                        i--;
                    }
                } else
                    remove_spark(i);
        }
    }
}

void draw_sparks()
{
    int i;
    unsigned x, y;

    for (i = 0; i < spark_count; i++) {
        x = (sparks[i].x >> 3) - game_view.x + game_view.left;
        if (x >= game_view.left && x < game_view.right) {
            y = (sparks[i].y >> 3) - game_view.y + game_view.top;
            if (y >= game_view.top && y < game_view.bottom)
                put_dot(x, y, sparks[i].color);
        }
    }
}

void draw_list(List &list, View view, char shade)
{
    int number, marked;
    long y;
    int i, last_marked;

    last_marked = 0;
    for (i = 0; i < list.count; i++) {
        marked = list.items[i].action == 16 || list.items[i].action == 15;
        y = list.items[i].y;
        switch (list.items[i].action) {
        case 54:
            number = frames[list.items[i].action][list.items[i].frame >> 1];
            if (list.items[i].speed != 1)
                y += 8;
            break;
        case 1:
        case 2:
            number = cheats[6] ? (2 - list.items[i].action) * 12 + (list.items[i].dx << 2) + walk_frame + 6
                               : (2 - list.items[i].action) * 12 + 6 - (list.items[i].dx << 2) + walk_frame;
            break;
        case 4:
            if (list.items[i].dx)
                number = (list.items[i].dx < 0) + 123;
            else
                number = frames[4][list.items[i].frame >> 1];
            break;
        case 38:
            y -= list.items[i].timer;
            number = frames[38][list.items[i].frame >> 1];
            break;
        case 5:
            if (list.items[i].y < 0)
                set_action(list.items[i], 0);
        default:
            if (traits[list.items[i].action] & 4)
                number = frames[list.items[i].action + (list.items[i].dx == (cheats[6] ? -1 : 1))][list.items[i].frame >> 1];
            else
                number = frames[list.items[i].action][list.items[i].frame >> 1];
        }
        if (last_marked)
            draw_outline(number, list.items[i].x - view.x, y - view.y, sprites, view);
        draw_frame(number, list.items[i].x - view.x, y - view.y, sprites, view, shade);
        last_marked = marked;
    }
}

/* What the pointer points at */
void find_near(List &list, int grab)
{
    long best = 12;
    long d;
    int i, near_one;

    near_one = -1;
    for (i = 0; i < list.count; i++) {
        d = abs(list.items[i].x - mouse_x) + abs(list.items[i].y - mouse_y - 6);
        if (d < best) {
            near_one = i;
            best = d;
        }
    }
    near_index = near_one;
    if (near_one != -1) {
        near_thing = &list.items[near_one];
        if (grab) {
            set_action(dropped.items[0], 17);
            dropped.items[0].x = near_thing->x;
            dropped.items[0].y = near_thing->y;
        }
    } else
        near_thing = NULL;
    dropped.count = grab && near_thing;
}

/* The palette as bright as the player wants it */
void adjust_palette()
{
    int i, c;

    for (i = 0; i < 768; i++) {
        c = colors[i];
        c = c * (brightness + 6);
        c /= 19;
        if (c > 255)
            c = 255;
        palette[i] = c;
    }
}

/* Once per picture: fading, lightning, and the moving background */
void update_colors(int always)
{
    int i;

    if (fade_dir) {
        if (!fade)
            if (fade_dir == -1)
                fade_dir = 0;
            else
                adjust_palette();
        fade += fade_dir;
        if (fade >= 15) {
            set_palette();
            fade_dir = 0;
        } else {
            outportb(0x3c8, fade_from);
            for (i = fade_from + (fade_from << 1); i < 768; i++)
                outportb(0x3c9, palette[i] * fade >> 6);
            if (fade <= 0) {
                fade = 0;
                fade_dir = 0;
            }
        }
    } else if (blinking && fade) {
        if (flash_time)
            flash_time--;
        else {
            flashing = !flashing;
            if (flashing) {
                outportb(0x3c8, 64);
                for (i = 0; i < 48; i++)
                    outportb(0x3c9, flash_palette[i] >> 2);
                flash_time = (rand() & 1) + 2;
                play_effect(21, 1);
            } else {
                outportb(0x3c8, 64);
                for (i = 192; i < 240; i++)
                    outportb(0x3c9, palette[i] >> 2);
                flash_time = (rand() & 255) + 5;
            }
        }
    } else if (always)
        set_palette();
    if (++walk_time == 2) {
        walk_frame++;
        walk_frame &= 3;
        walk_time = 0;
    }
    back_y += back_dy;
    back_y &= back_mask_y;
    back_x += back_dx;
    back_x &= back_mask_x;
    wave_start++;
    wave_start = wave_start + back_dy * wave_speed;
}

/* The whole level in a quarter of its size */
void draw_map(Image &image)
{
    int left, top, px, py, c;
    int y, x;

    left = (320 - (world.width >> 2)) >> 1;
    top = (200 - (world.height >> 2)) >> 1;
    py = top;
    for (y = 2; y < world.height; y += 4) {
        px = left;
        for (x = 2; x < world.width; x += 4) {
            c = world.rows[y][x];
            if (!c)
                c = background.rows[y & back_mask_y][x & back_mask_x];
            image.rows[py][px] = c;
            px++;
        }
        py++;
    }
    for (y = 0; y < ducks.count; y++)
        paste_frame(ducks.items[y].x / 4 + left, ducks.items[y].y / 4 + top,
                    sprites.frames[(ducks.items[y].action == 1) + 80], image);
    for (y = 0; y < tools.count; y++)
        switch (tools.items[y].action) {
        case 6:
        case 7:
        case 8:
        case 9:
        case 10:
            paste_frame(tools.items[y].x / 4 + left, tools.items[y].y / 4 + top, sprites.frames[82], image);
            break;
        }
    for (x = left; x < px; x++) {
        image.rows[top - 1][x] = 0;
        image.rows[py][x] = 0;
        image.rows[py + 1][x + 1] = 0;
    }
    for (y = top; y < py; y++) {
        image.rows[y][left - 1] = 0;
        image.rows[y][px] = 0;
        image.rows[y + 1][px + 1] = 0;
    }
    image.rows[py][px] = 0;
}

/* Until a key is hit, or for some time */
void show_image(Image &image, unsigned time)
{
    char p, step;

    step = time > 0;
    time++;
    fade_dir = 1;
    fade_from = 0;
    adjust_palette();
    do {
        read_input(320, 200);
        if (!time || key || button_any)
            fade_dir = -1;
        time -= step;
        for (p = 0; p < 4; p++) {
            select_plane(p);
            draw_image(image, center_view, 0);
        }
        flip_page();
        update_colors(0);
    } while (fade);
}

void draw_big_text(char *s, Anim &letters, int y, Image &image, char shade, char tight)
{
    int width = 0;
    char c;
    int i, x;

    tight = tight - 1;
    shade = shade << 4;
    for (i = y - 18; i < y + 6; i++)
        _fmemset(image.rows[i], 0, image.width);
    for (i = 0; s[i]; i++) {
        c = char_index[s[i]];
        width += ((letters.frames[c].width - letters.frames[c].ox) << 2) - tight;
    }
    x = ((image.width + 4 - (width >> 2)) << 1) - (tight >> 1);
    for (i = 0; s[i]; i++) {
        c = char_index[s[i]];
        paste_shaded(x >> 2, y, letters.frames[c], image, shade);
        x += ((letters.frames[c].width - letters.frames[c].ox) << 2) - tight;
    }
}

void draw_status(Image &image)
{
    char s[80];

    sprintf(s, "%s: %i  -  %s: %i  -  %s: %i", text[49], level, text[50], score, text[51], lives);
    draw_text(image, s, 160 - (text_width(s) >> 1), 185);
}

/* A text of the data file, broken into lines, in the middle of a picture.
   A digit at the start of a paragraph is its colour. */
void draw_text_block(Image &image, char kind, int number, char color, int width, int set)
{
    char *s;
    char own_color;
    int count, i, y, start, space, going;
    char *lines[30];
    char line_colors[30];
    char complaint[100];
    int k, n;

    own_color = 0;
    n = 0;
    text_colors[2] = 0;
    if (!find_block(kind, number, set)) {
        sprintf(complaint, "%c %i", kind, number);
        fatal_error("Can't find text section", complaint);
    }
    count = fgetc(data_file);
    for (i = 0; i < count; i++) {
        s = read_string(data_file);
        start = 0;
        if (*s >= '0' && *s <= '9') {
            own_color = *s - '0';
            start = 1;
        }
        while (text_width(s + start) > width) {
            going = 1;
            for (k = start; going; k++)
                if (s[k] == ' ') {
                    s[k] = 0;
                    if (text_width(s + start) > width)
                        going = 0;
                    else
                        space = k;
                    s[k] = ' ';
                }
            s[space] = 0;
            copy_string(s + start, lines[n]);
            line_colors[n] = own_color + color;
            if (n < 30)
                n++;
            start = space + 1;
        }
        copy_string(s + start, lines[n]);
        line_colors[n] = own_color + color;
        if (n < 30)
            n++;
        delete s;
    }
    clear_find();
    y = (200 - n * 9) >> 1;
    for (i = 0; i < n; i++) {
        s = lines[i];
        text_colors[1] = line_colors[i];
        draw_text(image, s, 160 - (text_width(s) >> 1), y);
        y += 9;
        delete s;
    }
}

void use_colors(char *p)
{
    colors = p;
}

inline int center_text(char *s)
{
    return (320 - text_width(s)) >> 1;
}

void show_scores(int time)
{
    Image image;
    char s[16];
    char own[768];
    int i, y;

    y = 50;
    use_colors(own);
    clear_screen();
    if (load_image(image, 'M', 7, 0, 1, ALL, 1)) {
        text_colors[1] = 3;
        text_colors[2] = 0;
        draw_text(image, text[1], center_text(text[1]), 30);
        text_colors[1] = 1;
        for (i = 0; i < 10; i++) {
            draw_text(image, scores[i].name, 45, y);
            sprintf(s, "%u", scores[i].score);
            draw_text(image, s, 275 - text_width(s), y);
            y += ((i == 0) << 2) + 12;
            text_colors[1] = 2;
        }
        show_image(image, time);
        free_image(image);
    }
    use_colors(base_palette);
}

void draw_number(int n, int x, int y, View &view, char shade, int digits)
{
    int i;

    for (i = digits - 1; i >= 0; i--) {
        draw_frame(n % 10 + 113, x + (i << 2) + (i << 3), y, sprites, view, shade);
        n /= 10;
    }
}

/* Count a sum up, or move it from one line to another */
void count_up(int move, int to, int from, int time, int &skip)
{
    int amount;
    char p;
    int end, more, rest, step, other;
    int n;

    amount = move ? totals[from] : from;
    n = totals[to];
    end = n + amount;
    more = 1;
    rest = 0;
    if (move)
        other = totals[from];
    if (!skip)
        do {
            if (n != end) {
                more = time;
                step = ((end - n) >> 4) + 1;
                n += step;
                if (move)
                    other -= step;
                if (rest)
                    rest--;
                else {
                    if (step > 12)
                        rest = 3;
                    else
                        rest = 12 - step + 3;
                    play_effect(18, 1);
                }
            }
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_number(n, 150, to * 20 + 70, center_view, 0, 6);
                if (move)
                    draw_number(other, 150, from * 20 + 70, center_view, 0, 6);
            }
            flip_page();
            more--;
            read_input(320, 200);
            if (button_any || key) {
                skip = 1;
                more = 0;
            }
        } while (more);
    totals[to] += amount;
    if (move)
        totals[from] = 0;
}

void draw_totals()
{
    char page, p;
    int n;
    int digit, line;

    for (page = 0; page < 2; page++) {
        for (p = 0; p < 4; p++) {
            select_plane(p);
            for (line = 0; line < 5; line++) {
                n = totals[line];
                for (digit = 5; digit >= 0; digit--) {
                    draw_frame(112, (digit << 2) + (digit << 3) + 150, line * 20 + 70, sprites, center_view, 0);
                    draw_frame(n % 10 + 113, (digit << 2) + (digit << 3) + 150, line * 20 + 70, sprites, center_view, 0);
                    n /= 10;
                }
            }
        }
        flip_page();
    }
}

void count_totals()
{
    int skip = 0;
    int time = 150;

    count_up(0, 0, time_left * 5, 10, skip);
    count_up(0, 1, ducks_left * 10, 10, skip);
    count_up(0, 2, lives * 10, 50, skip);
    count_up(1, 3, 0, 10, skip);
    count_up(1, 3, 1, 10, skip);
    count_up(1, 3, 2, 50, skip);
    count_up(1, 4, 3, 2, skip);
    draw_totals();
    do {
        read_input(320, 200);
        flip_page();
    } while (!button_any && !key && time--);
}

void show_totals()
{
    char p, page;
    char *names[5] = {text[66], text[67], text[68], text[69], text[70]};
    Image image;
    int i;

    if (!load_image(image, 'M', 1, 128, 1, ALL, 1))
        fatal_error("Can't load image");
    draw_text(image, text[52], 10, 10);
    for (i = 0; i < 5; i++) {
        draw_text(image, names[i], 140 - text_width(names[i]), i * 20 + 62);
        totals[i] = 0;
    }
    totals[4] = score;
    for (page = 0; page < 2; page++) {
        for (p = 0; p < 4; p++) {
            select_plane(p);
            draw_image(image, center_view, 0);
        }
        flip_page();
    }
    free_image(image);
    draw_totals();
    fade = 0;
    fade_dir = 1;
    fade_from = 0;
    while (fade_dir) {
        update_colors(0);
        flip_page();
    }
    count_totals();
    score = totals[4];
    fade_dir = -1;
    while (fade) {
        update_colors(0);
        flip_page();
    }
}

void show_text_page(char number, char kind, int set)
{
    char save;
    char own[768];
    Image image;

    clear_screen();
    use_colors(own);
    save = text_colors[2];
    text_colors[2] = 4;
    if (load_image(image, 'M', 7, 0, 1, ALL, 1)) {
        text_colors[1] = 1;
        draw_text_block(image, kind, number, 0, 270, set);
        show_image(image, 0);
        free_image(image);
    }
    text_colors[2] = save;
    use_colors(base_palette);
}

/* The page that every data file may show at the start */
void show_notices()
{
    char save, i;
    char own[768];

    use_colors(own);
    save = text_colors[2];
    text_colors[2] = 4;
    for (i = 0; i < egg_count; i++)
        show_text_page(0, 'H', i);
    text_colors[2] = save;
    use_colors(base_palette);
}

void show_picture(char kind, int number, int time, int set)
{
    Image image;
    char own[768];

    use_colors(own);
    clear_screen();
    if (load_image(image, kind, number, 0, 1, set, 1)) {
        show_image(image, time);
        free_image(image);
    }
    use_colors(base_palette);
}

void center_mouse(Image &image)
{
    mouse_x = image.width >> 1;
    mouse_y = image.height >> 1;
}

void draw_item(char number, int shade, int step)
{
    if (number < menu->count)
        draw_big_text(menu->items[number].text, big_font, menu_top + (number << 3) + (number << 4) + 42,
                      world, shade, pulse[step]);
}

/* Write the state of a setting behind its name */
void set_item_text(Item &item)
{
    char *s;
    char i;

    switch (item.type) {
    case 16:
        if (options[item.number])
            s = text[81];
        else
            s = text[82];
        for (i = 0; i <= _fstrlen(s); i++)
            item.text[item.column + i] = s[i];
        break;
    case 19:
        s = text2[buttons[item.number] + 6];
        for (i = 0; i <= _fstrlen(s); i++)
            item.text[item.column + i] = s[i];
        break;
    }
}

void clear_typed(char *typed)
{
    int i;

    for (i = 0; i < 32; i++)
        typed[i] = ' ';
    typed[32] = 0;
}

int check_cheats(char *typed, char c)
{
    int found = 0;
    int i, length;

    for (i = 0; i < 31; i++)
        typed[i] = typed[i + 1];
    typed[31] = c;
    for (i = 0; i < cheat_count; i++) {
        length = _fstrlen(cheat_words[i]);
        if (!_fstrcmp(cheat_words[i], typed + (32 - length))) {
            cheats[i] = !cheats[i];
            play_effect(13, 1);
            outportb(0x3c8, 0);
            outportb(0x3c9, !cheats[i] << 5);
            outportb(0x3c9, cheats[i] << 5);
            outportb(0x3c9, 0);
            found = 1;
            clear_typed(typed);
        }
    }
    return found;
}

int playing = 0;

inline void paste_sprite(int x, int y, int number)
{
    paste_frame(x, y, sprites.frames[number], world);
}

/* A bar of 32 steps for one of the levels */
void run_slider(Item &item, int y)
{
    char i;
    int held = button_held;
    int going = 1;
    int looks[2] = {4, 18};
    List bar;

    init_list(bar, 32);
    for (i = 0; i < 38; i++)
        paste_sprite((i << 3) + center_view.left + 9, y, 259 - (i == 0) + (i == 37));
    for (i = 0; i < 32; i++)
        add_thing(bar, i * 9 + center_view.left + 20, y + 18, 0, 5);
    mouse_x = levels[item.number] << 2;
    while (going) {
        if (key == 333)
            mouse_x += 4;
        if (key == 331)
            mouse_x -= 4;
        read_input(128, 1);
        levels[item.number] = mouse_x >> 2;
        for (i = 0; i < 32; i++)
            set_action(bar.items[i], looks[levels[item.number] > i]);
        animate(bar);
        for (i = 0; i < 4; i++) {
            select_plane(i);
            draw_full();
            draw_list(bar, full_view, 0);
        }
        flip_page();
        going = held ? button_held : key != ' ' && key != 13 && !button_any;
        if (item.number == 2)
            adjust_palette();
        update_colors(1);
    }
}

int picked = 0;
int always = 1;
int never = 0;

Item *run_menu(Menu &which, int &chosen, int leave)
{
    int *setting;
    int going = 1;
    int idle = 0;
    unsigned waited = 0;
    int *button;
    int i;
    char now, before = 0, over, blink = 0, by_cheat = 0;
    char typed[33];

    pulse_step = 6;
    do
        read_input(320, 200);
    while (key);
    clear_typed(typed);
    menu = &which;
    load_anim(1, 'S', big_font, ALL);
    for (i = 0; i < 48; i++) {
        colors[i + 48] = colors[i] >> 1;
        colors[i + 96] = colors[i] * 1.3 * (i % 3 == 0);
    }
    clear_color(0);
    load_background(menu->back, ALL);
    back_dy = 1;
    back_y = 0;
    back_dx = 0;
    back_x = 0;
    new_image(world, screen_width, screen_height);
    fill_image(world, 0);
    clear_screen();
    menu_top = (screen_height >> 1) - (menu->count * 24 >> 1);
    if (menu->count < 8 || wide)
        load_part(world, 'M', 44, 112, screen_height - 15, ALL);
    else
        menu_top += 8;
    if (menu->count < (wide << 1) + 5)
        load_part(world, 'M', 0, 128, 2, ALL);
    else
        menu_top -= 33;
    for (i = 0; i < menu->count; i++)
        draw_item(i, (menu->items[i].type == 0) + 1, 8);
    game_view.x = 0;
    game_view.y = 0;
    set_action(pointer.items[0], 20);
    center_mouse(world);
    mouse_y = before * 24 + menu_top + 35;
    if (*menu->items[before].enabled == 0)
        before = NONE;
    fade_dir = 1;
    fade = 0;
    do {
        pulse_step++;
        pulse_step &= 15;
        read_input(screen_width, screen_height);
        if (blink) {
            blink--;
            if (!blink) {
                outportb(0x3c8, 0);
                outportb(0x3c9, 0);
                outportb(0x3c9, 0);
                outportb(0x3c9, 0);
            }
        }
        if (fade_dir != -1) {
            if (waited++ > 500 && !playing) {
                idle = 1;
                fade_dir = -1;
            }
            switch (key) {
            case 27:
                over = menu->count - 1;
            case ' ':
            case 13:
                button_any = 1;
                waited = 0;
                break;
            case 328:
                over--;
                if (over >= menu->count)
                    over = menu->count - 1;
                mouse_y = over * 24 + menu_top + 35;
                waited = 0;
                break;
            case 336:
                over++;
                if (over >= menu->count)
                    over = 0;
                mouse_y = over * 24 + menu_top + 35;
                waited = 0;
                break;
            default:
                over = (mouse_y - menu_top) / 24 - 1;
                if (key && key < 256) {
                    if (check_cheats(typed, key))
                        blink = 5;
                    if (cheats[8]) {
                        cheats[8] = 0;
                        if (&which == &main_menu && !playing) {
                            idle = 1;
                            fade_dir = -1;
                            by_cheat = 1;
                        }
                    }
                    waited = 0;
                }
            }
            now = over;
            if (now < menu->count) {
                if (*menu->items[now].enabled == 0)
                    now = NONE;
                else if (button_any)
                    switch (menu->items[now].type) {
                    case 16:
                        setting = &options[menu->items[now].number];
                        *setting = !*setting;
                        set_item_text(menu->items[now]);
                        play_effect(13, 1);
                        waited = 0;
                        break;
                    case 19:
                        button = &buttons[menu->items[now].number];
                        ++*button;
                        *button = *button % 3;
                        set_item_text(menu->items[now]);
                        play_effect(13, 1);
                        waited = 0;
                        break;
                    case 17:
                        run_slider(menu->items[now], menu_top + (now << 3) + (now << 4) + 24);
                        center_mouse(world);
                        mouse_y = before * 24 + menu_top + 35;
                        waited = 0;
                        break;
                    default:
                        if (menu->items[now].type == 15)
                            leave = 1;
                        if (leave)
                            fade_dir = -1;
                        else
                            going = 0;
                        play_effect(3, 1);
                    }
            }
        }
        if (now != before) {
            draw_item(before, 1, 8);
            pulse_step = 8;
            before = now;
            waited = 0;
            if (now < menu->count)
                play_effect(0, 1);
        } else if (pulsing)
            draw_item(now, 0, pulse_step);
        else
            draw_item(now, 0, 2);
        pointer.items->x = mouse_x;
        pointer.items->y = mouse_y;
        animate(pointer);
        for (i = 0; i < 4; i++) {
            select_plane(i);
            draw_full();
            draw_list(pointer, full_view, 0);
        }
        flip_page();
        update_colors(0);
        if (leave)
            going = fade != 0;
    } while (going);
    if (leave) {
        free_image(background);
        free_image(world);
        free_anim(big_font);
    }
    use_colors(base_palette);
    chosen = now;
    if (idle)
        return &idle_menus.items[by_cheat];
    else
        return &menu->items[now];
}

/* All 256 colours, for a look at the palette */
void show_palette()
{
    int i, x;
    Image image;
    int y, top;

    image.width = 320;
    image.height = 200;
    create_image(image, 0, 0, 0, 1);
    for (i = 0; i < 256; i++) {
        top = i / 16 * 10;
        x = i % 16 * 10;
        for (y = top; y < top + 10; y++)
            _fmemset(image.rows[y] + x, i, 10);
    }
    for (i = 0; i < 4; i++) {
        select_plane(i);
        draw_image(image, center_view, 0);
    }
    flip_page();
    getch();
    free_image(image);
}

/* Keys during a level */
void game_keys(int &slow)
{
    if (button_next && tool_count)
        if (++tool_index == tool_count)
            tool_index = 0;
    switch (key) {
    case 0:
        break;
    case 'p':
    case 'P':
        if (cheats[5])
            show_palette();
        break;
    case 27:
    case 'q':
    case 'Q':
        kill_all();
        break;
    case 331:
        tool_index--;
        break;
    case 333:
        tool_index++;
        break;
    case '#':
        if (cheats[0])
            level_state = 1;
        break;
    case 'd':
    case 'D':
        slow = !slow;
        set_rate(11000 << slow);
        break;
    case 'c':
    case 'C':
        smooth_scroll = !smooth_scroll;
        break;
    case '.':
    case '>':
        if (brightness < 31) {
            brightness++;
            adjust_palette();
            init_flash();
            set_palette();
        }
        break;
    case ',':
    case '<':
        if (brightness) {
            brightness--;
            adjust_palette();
            init_flash();
            set_palette();
        }
        break;
    case ']':
    case '}':
        if (speed_level < 31)
            speed_level++;
        break;
    case '[':
    case '{':
        if (speed_level)
            speed_level--;
        break;
    default:
        if (key >= '1' && key <= '9')
            tool_index = key - '1';
    }
}

/* Use the chosen tool at this place */
void place_tool(int x, int y)
{
    int free;

    if (!y)
        y++;
    if (logging)
        fprintf(log_file, "%05u DROP %i %i\n", ticks, x, y);
    free = world.rows[y][x] == 0;
    y++;
    switch (tool) {
    case 13:
        if (free)
            if (ducks.current != NONE) {
                if (ducks.items[ducks.current].action == 1) {
                    play_effect(10, 1);
                    warp_x = x;
                    warp_y = y;
                    set_action(ducks.items[ducks.current], 32);
                }
            } else {
                show_message(text[74], NULL);
                play_effect(23, 1);
            }
        break;
    case 21:
        if (near_thing)
            switch (near_thing->action) {
            case 19:
                use_tool(near_thing->x, near_thing->y, 24);
                set_action(*near_thing, 0);
                break;
            case 40:
                set_action(*near_thing, 49);
                add_sparks(near_thing->x, near_thing->y, 40);
                play_effect(6, 3);
                break;
            default:
                play_effect(23, 1);
            }
        dropped.count = 0;
        picked = 1;
        break;
    case 18:
        if (ducks.current != near_index)
            if (ducks.current == NONE || ducks.items[ducks.current].action == 1) {
                if (ducks.current != NONE)
                    set_action(ducks.items[ducks.current], 2);
                if (near_thing && (near_thing->action == 2 || near_thing->action == 4)) {
                    ducks.current = near_index;
                    set_action(ducks.items[ducks.current], 1);
                    ducks.items[ducks.current].dir = 0;
                    play_effect(19, 1);
                } else {
                    ducks.current = NONE;
                    play_effect(20, 1);
                }
            }
        break;
    case 80:
        if (near_thing && near_thing->action != 23 && near_thing->action != 0) {
            fuse = 0;
            set_action(*near_thing, 23);
            score += ducks.count << 3;
            play_effect(9, 1);
        }
        break;
    case 82:
        if (!all_dead)
            if (add_thing(ducks, tools.items[0].x, 100, 84, 0))
                ducks_left++;
            else
                play_effect(23, 1);
        break;
    default:
        if (traits[tool] & 2) {
            if (free) {
                if (add_thing(signs, x, y, tool, 5))
                    play_effect((tool == 40) + 35, 1);
                else {
                    show_message(text[75], NULL);
                    play_effect(23, 1);
                }
            } else
                play_effect(23, 1);
        } else if (free && tool) {
            play_effect(8, 1);
            add_thing(dropped, x, y, tool, 5);
            tool_flying = 1;
        } else
            play_effect(23, 1);
    }
}

/* What the player of a demo did at this moment */
void replay_drops()
{
    int i;

    for (i = 0; i < demo_drop_count; i++)
        if (demo_drops[i].frame == ticks)
            place_tool(demo_drops[i].x, demo_drops[i].y);
}

void replay_tools()
{
    int i;

    for (i = 0; i < demo_tool_count; i++)
        if (demo_tools[i].frame == ticks)
            tool_index = demo_tools[i].value;
}

/* Some tools are for a duck or a thing near the pointer */
void look_near()
{
    switch (tool) {
    case 18:
        find_near(ducks, 1);
        break;
    case 80:
        find_near(tools, 1);
        break;
    case 21:
        if (!digging && !tool_flying) {
            if (!picked)
                find_near(signs, 1);
            picked = 0;
        }
        break;
    }
}

int has_tool(int wanted)
{
    int found = 0;
    int i;

    for (i = 0; i < tool_count; i++)
        if (tool_ids[i] == wanted)
            found = 1;
    return found;
}

int has_sign()
{
    int found = 0;
    int i;

    for (i = 0; i < tool_count; i++)
        if (traits[tool_ids[i]] & 2)
            found = 1;
    return found;
}

/* The palette of the level, in the light of the level */
void tint_palette()
{
    int k;
    float light;
    int i, c;

    c = 0;
    text_colors[1] = text_colors[1] + 144;
    text_colors[2] = 91;
    use_colors(tinted_palette);
    for (i = 0; i < 224; i++) {
        light = base_palette[c] + base_palette[c + 1];
        light /= 2;
        for (k = 0; k < 3; k++) {
            tinted_palette[c] = base_palette[c] * (1 - tint_amount) + tint[k] * light * tint_amount;
            c++;
        }
    }
    if (flags[4])
        for (i = 192; i < 240; i++)
            tinted_palette[i] = base_palette[i];
    if (flags[5]) {
        for (i = 0; i < 48; i++)
            tinted_palette[i] = base_palette[i];
        for (i = 240; i < 336; i++)
            tinted_palette[i + 432] = base_palette[i];
    } else
        for (i = 240; i < 336; i++)
            tinted_palette[i + 432] = tinted_palette[i];
}

/* back_speed is one of nine directions */
void init_back_speed()
{
    int dx = -(back_speed % 3 - 1);
    int dy = -(back_speed / 3 - 1);

    back_y = 0;
    back_dy = (background.height + dy) % background.height;
    back_x = 0;
    back_dx = (background.width + dx) % background.width;
}

void move_list(List &list)
{
    char i;

    for (i = 0; i < list.count; i++)
        move_thing(list.items[i], 0, 0);
}

void draw_counter(int n, int digits, int x, int y)
{
    int i;

    for (i = digits - 1; i >= 0; i--) {
        draw_frame(112, x + (i << 2) + (i << 3), y, sprites, panel_view, 144);
        draw_frame(n % 10 + 113, x + (i << 2) + (i << 3), y, sprites, panel_view, 144);
        n /= 10;
    }
}

inline void next_demo_move()
{
    if (demo_move < demo_move_count)
        if (demo_moves[demo_move].frame == ticks)
            demo_move++;
}

/* Play the loaded level. 1 if it was completed. */
int play_level(int demo)
{
    int bar_left = wide * 20 + 309;
    int bar_right = bar_left + 5;
    int shown_score = score;
    int new_score = 2;
    int new_ducks = 2;
    int seconds = time_unit;
    int shown_ducks = ducks_left;
    int running = 1;
    int slow = 0;
    char ending = 0;
    unsigned drop = rand() & 1023;
    long mid_x, mid_y;
    char p, odd = 0;
    int warned = 0;
    int look_x, look_y;
    int hold = 0;
    char page;
    Image image;
    int i, n;

    blinking = flags[0];
    button_run = 0;
    load_anim(hole_anim, 'C', holes, level_set);
    sinks = 0;
    was_bonus = in_bonus;
    in_bonus = 0;
    srand(seed);
    clear_screen();
    load_image(image, 'M', 33, 0, 1, ALL, 1);
    tint_palette();
    tool_index = 0;
    tool = tool_ids[tool_index];
    init_list(panel, 2);
    add_thing(panel, 130, 16, 16, 5);
    add_thing(panel, 130, 16, tool, 5);
    panel.items[1].speed = 1;
    n = game_view.bottom - 34;
    for (i = 0; i < 3; i++) {
        set_view(message_views[i], n + i * 10, n + i * 10 + 15, game_view.left + 4, game_view.left + 4);
        message_time[i] = 0;
    }
    if (tool_count)
        show_message(text[7], tool_names[tool_name[tool]]);
    fuse = 0;
    for (page = 0; page < 2; page++) {
        for (p = 0; p < 4; p++) {
            select_plane(p);
            draw_image(image, panel_view, 0);
            for (i = 0; i < tool_count; i++) {
                draw_frame(42, (i << 4) + 130, 16, sprites, panel_view, 144);
                draw_outline(*frames[tool_ids[i]], (i << 4) + 130, 16, sprites, panel_view);
                draw_frame(*frames[tool_ids[i]], (i << 4) + 130, 16, sprites, panel_view, 144);
            }
            draw_frame(7, 212, 35, sprites, panel_view, 144);
            draw_frame(79, 261, 35, sprites, panel_view, 144);
            draw_counter(score, 6, 128, 34);
            draw_counter(ducks_left, 2, 225, 34);
            draw_counter(lives, 2, 275, 34);
            draw_frame(174, 309, 7, sprites, panel_view, 144);
        }
        flip_page();
    }
    free_image(image);
    init_back_speed();
    wave_speed = flags[6] ? 7 : 1;
    all_dead = 0;
    flashing = 0;
    flash_time = 40;
    ticks = 0;
    bonus_time = 2560;
    combo_time = 0;
    time_left = 27;
    no_control = !has_sign() && !has_tool(18) && !flags[1] && !signs.count;
    no_drops = signs.count && !has_sign() && !has_tool(18) && !flags[1];
    if (!has_tool(18) && ducks.current != NONE)
        needed++;
    spark_max = (ducks.max + extra_sparks) * 40;
    sparks = new Spark[spark_max];
    if (!sparks)
        spark_max = 0;
    spark_count = 0;
    tool_flying = 0;
    digging = 0;
    level_state = 0;
    home_lost = 0;
    fade = 0;
    fade_dir = 1;
    center_mouse(world);
    center_axis(mouse_x, screen_width, game_view.x, world.width - screen_width);
    center_axis(mouse_y, game_view.bottom, game_view.y, world.height - game_view.bottom);
    if (volume && music)
        loop_sample(music, volume, level_set);
    do {
        if (!(rand() & 127))
            play_ambient();
        ticks++;
        if (was_bonus) {
            if (tools.items->action == 79 && !level_state && !all_dead && (rand() & 15) + 1 > ducks.count) {
                add_thing(ducks, (rand() & 255) + 32, 2, 4, 0);
                ducks_left++;
            }
            if (tool == 80 && (rand() & 15) + 1 > tools.count) {
                add_thing(tools, (rand() & 255) + 32, 2, 57, 0);
                tools.items[tools.count - 1].dx = (rand() & 2) - 1;
            }
        }
        if (fuse)
            if (!--fuse) {
                play_effect(38, 1);
                set_action(tools.items[tools.current], 75);
            }
        next_demo_move();
        demo_dir = (signed char)(demo_moves[demo_move].value - 5);
        if (time_left) {
            if (seconds)
                seconds--;
            else {
                seconds = time_unit;
                if (!--time_left)
                    play_effect(28, 1);
            }
        } else if (!all_dead && was_bonus)
            kill_all();
        read_input(world.width, world.height);
        continue_digging();
        if (running) {
            if (!ducks_left || all_dead)
                ending++;
            if (ending >= 32)
                level_state = 3;
            old_tool_index = tool_index;
            if (demo) {
                if (button_any || key)
                    fade_dir = -1;
                replay_tools();
            } else
                game_keys(slow);
            if (!digging && !tool_flying) {
                if (traits[tool] & 2)
                    set_action(pointer.items[0], ducks_right + 42);
                else
                    set_action(pointer.items[0], 20);
                if (demo)
                    replay_drops();
                else if (button_use)
                    place_tool(mouse_x, mouse_y);
            } else {
                set_action(pointer.items[0], 22);
                tool_index = old_tool_index;
            }
        }
        if (level_state == 1) {
            running = 0;
            fade_dir = -1;
            no_control = 0;
            level_state = 2;
        } else if (level_state == 3) {
            no_control = 0;
            running = 0;
            fade_dir = -1;
        }
        if (!warned && !all_dead && !demo && !was_bonus) {
            if (ducks.current == NONE && no_control) {
                show_message(text[76], text[80]);
                warned = 1;
            }
            if (ducks.current == NONE && !signs.count && no_drops) {
                show_message(text[77], text[80]);
                warned = 1;
            }
            if (needed > ducks_left) {
                show_message(text[78], text[80]);
                warned = 1;
            }
            if (home_lost) {
                show_message(text[79], text[80]);
                warned = 1;
            }
        }
        if (tool_index != old_tool_index) {
            if (logging)
                fprintf(log_file, "%05u TOOL %i\n", ticks, tool_index);
            if (tool_index >= tool_count)
                tool_index = old_tool_index;
            else {
                tool = tool_ids[tool_index];
                dropped.count = 0;
                panel_time = (slow << 1) + 3;
                set_action(panel.items[0], 15);
                play_effect(3, 1);
            }
        }
        if (panel_time) {
            panel_time--;
            panel.items[1].frame = 0;
        }
        keep_places(ducks);
        keep_places(tools);
        keep_places(dropped);
        keep_places(signs);
        keep_places(extras);
        line_up_all();
        if (ducks.count) {
            mid_x = 0;
            mid_y = 0;
            n = 0;
            for (i = 0; i < ducks.count; i++) {
                move_thing(ducks.items[i], 0, demo);
                if (i != ducks.current || ducks.count == 1) {
                    mid_x += ducks.items[i].x;
                    mid_y += ducks.items[i].y;
                    n++;
                }
            }
            if (n)
                mid_x /= n;
            if (n)
                mid_y /= n;
            ducks_right = mid_x > mouse_x;
        }
        if (logging && ducks.current != NONE)
            if (ducks.items[ducks.current].dx != logged_dx)
                if (ducks.items[ducks.current].dx >= -1 && ducks.items[ducks.current].dx <= 1) {
                    logged_dx = ducks.items[ducks.current].dx;
                    fprintf(log_file, "%05u MOVE %s\n", ticks, directions[logged_dx + 2]);
                }
        move_list(tools);
        move_list(extras);
        move_list(signs);
        if (tool_flying)
            move_thing(dropped.items[0], 1, 0);
        clean_list(ducks);
        clean_list(tools);
        clean_list(dropped);
        clean_list(signs);
        clean_list(pointer);
        clean_list(extras);
        look_near();
        touch_things();
        pointer.items->x = mouse_x;
        pointer.items->y = mouse_y;
        if (demo) {
            if (tool_flying) {
                hold = 20;
                look_x = dropped.items->x;
                look_y = dropped.items->y;
            } else if (ducks.current != NONE && ducks.items[ducks.current].dx) {
                hold = 20;
                look_x = ducks.items[ducks.current].x;
                look_y = ducks.items[ducks.current].y;
            }
            if (!hold) {
                look_x = mid_x;
                look_y = mid_y;
            } else
                hold--;
            scroll_to(look_x, look_y);
        } else
            scroll_to(mouse_x, mouse_y);
        animate(ducks);
        animate(extras);
        animate(tools);
        animate(dropped);
        animate(signs);
        animate(pointer);
        if (tool_count)
            animate(panel);
        move_sparks();
        if (shown_score != score) {
            new_score = 2;
            shown_score += ((score - shown_score) >> 2) + 1;
        }
        if (shown_ducks != ducks_left) {
            new_ducks = 2;
            shown_ducks = ducks_left;
        }
        odd ^= 1;
        if (odd || !slow) {
            for (i = 0; i < 3; i++)
                if (message_time[i])
                    message_time[i]--;
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_world(game_view.x, game_view.y);
                if (gore)
                    draw_sparks();
                draw_list(extras, game_view, 0);
                draw_list(ducks, game_view, 0);
                draw_list(tools, game_view, 0);
                draw_list(dropped, game_view, 0);
                draw_list(signs, game_view, 0);
                if (!demo)
                    draw_list(pointer, game_view, 144);
                if (tool_count)
                    draw_list(panel, panel_view, 144);
                for (i = 0; i < 3; i++)
                    if (message_time[i])
                        draw_overlay(*messages[i], message_views[i], 0);
                if (new_score)
                    draw_number(shown_score, 128, 34, panel_view, 144, 6);
                if (new_ducks)
                    draw_number(ducks_left, 225, 34, panel_view, 144, 2);
                n = screen_height - 7 - time_left;
                for (i = bar_left; i < bar_right; i++)
                    put_dot(i, n, 0);
            }
            if (flags[3]) {
                if (drop >= game_view.left && drop < game_view.right) {
                    char step = wide ? 90 : 80;
                    char *at = screen + (page_drawn + (drop >> 2));

                    select_plane(drop & 3);
                    for (i = game_view.top; i < game_view.bottom; i++) {
                        *at = 'o';
                        at += step;
                    }
                }
                if (rand() & 31)
                    drop += (rand() & 1) - (rand() & 1);
                else
                    drop = rand() & 1023;
            }
            if (new_score)
                new_score--;
            flip_page();
        }
        if (panel_time == 1) {
            show_message(text[7], tool_names[tool_name[tool]]);
            set_action(panel.items[0], 16);
            set_action(panel.items[1], tool);
            panel.items[0].x = (tool_index << 4) + 130;
            panel.items[1].x = (tool_index << 4) + 130;
        }
        update_colors(0);
        if (bonus_time)
            bonus_time--;
        if (combo_time)
            combo_time--;
    } while (fade);
    blinking = 0;
    free_anim(holes);
    free_level();
    delete sparks;
    delete panel.items;
    use_colors(base_palette);
    text_colors[1] = text_colors[1] + 112;
    if (in_bonus) {
        return_level = level;
        if (bonus_level)
            level = bonus_level;
        else {
            show_text_page(level, 'Y', level_set);
            show_picture('A', level, 0, ALL);
            in_bonus = 0;
            was_bonus = 1;
        }
    }
    if (was_bonus) {
        level = return_level;
        level_state = 2;
    }
    if (logging)
        fclose(log_file);
    return level_state == 2;
}

void clear_menu(Menu &m)
{
    m.count = 0;
    m.back = 3;
}

void rename_item(Item &item, char *name)
{
    delete item.text;
    copy_string(name, item.text);
}

void add_item(Menu &m, char *name, Menu *next, int type, int *enabled, char number)
{
    int i;

    if (m.count < 7) {
        copy_string(name, m.items[m.count].text);
        m.items[m.count].next = next;
        m.items[m.count].type = type;
        m.items[m.count].enabled = enabled;
        m.items[m.count].number = number;
        for (i = 0; name[i]; i++)
            ;
        m.items[m.count].column = type == 16 ? i - text_column : i - text2_column;
        set_item_text(m.items[m.count]);
        m.count++;
    }
}

void add_command(Menu &m, char *name, int type, int *enabled, char number)
{
    add_item(m, name, NULL, type, enabled, number);
}

void add_title(Menu &m, char *name)
{
    add_item(m, name, NULL, 0, &never, 0);
}

void add_option(Menu &m, char *name, char number, int *enabled)
{
    add_item(m, name, NULL, 16, enabled, number);
}

void add_button(Menu &m, char *name, char number, int *enabled)
{
    add_item(m, name, NULL, 19, enabled, number);
}

void add_level(Menu &m, char *name, char number, int *enabled)
{
    add_item(m, name, NULL, 17, enabled, number);
}

void add_menu(Menu &m, char *name, Menu *next, int *enabled)
{
    add_item(m, name, next, 18, enabled, 0);
}

void free_menu(Menu &m)
{
    int i;

    for (i = 0; i < m.count; i++)
        delete m.items[i].text;
}

/* A list of names, in as many menus as it takes */
void add_names(Menu *m, int count, Episode *names, int type, char *title, Menu *back)
{
    int i;
    Menu *more;
    int last;
    int fresh = 1;

    for (i = 0; i <= count; i++) {
        if (fresh) {
            clear_menu(*m);
            add_title(*m, title);
        }
        fresh = 0;
        last = i == count;
        if (i < count - 2 && m->count == 4) {
            last = 1;
            fresh = 1;
        }
        if (i != count)
            add_command(*m, names[i].name, type, &always, i);
        if (fresh) {
            more = new Menu;
            if (!more)
                fatal_error(out_of_memory, NULL);
            add_menu(*m, text[32], more, &always);
        }
        if (last)
            add_menu(*m, text[33], back, &always);
        if (fresh)
            m = more;
    }
}

void build_menus()
{
    text_column = _fstrlen(text[81]);
    if (text_column < _fstrlen(text[82]))
        text_column = _fstrlen(text[82]);
    text2_column = _fstrlen(text2[6]);
    if (text2_column < _fstrlen(text2[7]))
        text2_column = _fstrlen(text2[7]);
    if (text2_column < _fstrlen(text2[8]))
        text2_column = _fstrlen(text2[8]);
    add_names(&episode_menu, episode_count, episodes, 1, text[31], &game_menu);
    add_names(&help_menu, help_count, help_texts, 7, text[9], &main_menu);
    add_names(&demo_menu, demo_count, demos, 21, text2[13], &main_menu);
    /* What an idle main menu goes on with */
    clear_menu(idle_menus);
    add_command(idle_menus, "", 10, &always, 0);
    add_menu(idle_menus, "", &demo_menu, &always);
    clear_menu(main_menu);
    add_menu(main_menu, text[2], &game_menu, &always);
    add_menu(main_menu, text[8], &options_menu, &always);
    add_menu(main_menu, text[9], &help_menu, &always);
    add_menu(main_menu, text[10], &quit_menu, &always);
    main_menu.back = 0;
    clear_menu(game_menu);
    add_menu(game_menu, text[4], &episode_menu, &always);
    add_menu(game_menu, text[11], &save_menu, &always);
    add_menu(game_menu, text[17], &end_menu, &playing);
    add_menu(game_menu, text[12], &main_menu, &always);
    game_menu.back = 12;
    clear_menu(end_menu);
    add_title(end_menu, text2[10]);
    add_command(end_menu, text2[11], 3, &playing, 0);
    add_menu(end_menu, text2[12], &game_menu, &always);
    end_menu.back = 13;
    clear_menu(save_menu);
    add_title(save_menu, text[11]);
    add_command(save_menu, text[35], 5, &playing, 0);
    add_command(save_menu, text[34], 6, &always, 0);
    add_menu(save_menu, text[33], &game_menu, &always);
    save_menu.back = 15;
    clear_menu(options_menu);
    add_title(options_menu, text[8]);
    add_menu(options_menu, text[13], &sound_menu, &always);
    add_menu(options_menu, text[14], &display_menu, &always);
    add_menu(options_menu, text[15], &control_menu, &always);
    add_level(options_menu, text[23], 1, &always);
    add_command(options_menu, text[56], 14, &always, 0);
    add_menu(options_menu, text2[1], &main_menu, &always);
    clear_menu(sound_menu);
    add_title(sound_menu, text[13]);
    add_option(sound_menu, text[18], 0, &sound_on_card);
    add_level(sound_menu, text[19], 0, &sound_on_card);
    add_menu(sound_menu, text2[1], &options_menu, &always);
    sound_menu.back = 22;
    clear_menu(display_menu);
    add_title(display_menu, text[14]);
    add_menu(display_menu, text[25], &video_menu, &always);
    add_option(display_menu, text[20], 1, &always);
    add_option(display_menu, text[22], 4, &always);
    add_level(display_menu, text2[0], 2, &always);
    add_menu(display_menu, text2[1], &options_menu, &always);
    display_menu.back = 22;
    clear_menu(video_menu);
    add_title(video_menu, text[25]);
    add_command(video_menu, text[26], 12, &always, 0);
    add_command(video_menu, text[27], 13, &always, 0);
    add_menu(video_menu, text[33], &display_menu, &always);
    video_menu.back = 15;
    clear_menu(control_menu);
    add_title(control_menu, text[15]);
    add_option(control_menu, text[21], 3, &always);
    add_menu(control_menu, text2[2], &button_menu, &always);
    add_menu(control_menu, text2[1], &options_menu, &always);
    control_menu.back = 22;
    clear_menu(button_menu);
    add_title(button_menu, text2[2]);
    add_button(button_menu, text2[5], 2, &always);
    add_button(button_menu, text2[3], 0, &always);
    add_button(button_menu, text2[4], 1, &always);
    add_command(button_menu, text2[1], 20, &always, 0);
    button_menu.back = 10;
    clear_menu(quit_menu);
    add_title(quit_menu, text[28]);
    add_command(quit_menu, text[29], 4, &always, 0);
    add_menu(quit_menu, text[30], &main_menu, &always);
}

/* The menus as they are without a game */
void reset_menus()
{
    rename_item(main_menu.items[0], text[2]);
    rename_item(game_menu.items[0], text[4]);
    game_menu.items[0].type = 18;
    game_menu.items[0].next = &episode_menu;
    playing = 0;
}

/* The end of the game, scene by scene */

void show_launch()
{
    Anim flyer;
    char p;
    int frame, step, dy, dx, slowing, opening, waiting;
    Image image;
    int x, y;

    x = 2940;
    y = 2050;
    frame = 0;
    step = 0;
    dy = 8;
    dx = 16;
    slowing = 0;
    opening = 0;
    waiting = 1;
    clear_screen();
    if (load_image(image, 'M', 50, 0, 1, ALL, 1)) {
        load_anim(50, 'S', flyer, ALL);
        clear_screen();
        adjust_palette();
        set_palette();
        play_effect(12, 10000);
        do {
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, center_view, 0);
                draw_frame(frame, x >> 3, (y >> 3) - 50, flyer, center_view, 0);
            }
            if (opening) {
                step++;
                frame = step >> 0;
                dy += 2;
                if (frame == 6)
                    opening = 0;
            }
            if (slowing) {
                if (dx)
                    dx--;
                dy--;
            }
            x -= dx;
            y -= dy;
            if (waiting && x < 800) {
                play_effect(100, 10000);
                opening = 1;
                slowing = 1;
                waiting = 0;
            }
            flip_page();
        } while (y < 2800);
        free_anim(flyer);
        free_image(image);
    }
}

/* A pattern that repeats across the view, moved a bit more in every row */
void draw_pattern(Image &image, View view, char speed, char mask)
{
    int row = 0;
    char shift = speed << 1;
    unsigned x, y;

    for (y = view.top; y < view.bottom; y++) {
        shift += speed;
        if (center_view.top)
            for (x = plane + view.left; x < view.right; x += 4)
                screen[page_drawn + (y << 1) + (y << 3) + (y << 6) + (y << 4) + (x >> 2)] =
                    image.rows[row][(x + (shift >> 3)) & mask];
        else
            for (x = plane + view.left; x < view.right; x += 4)
                screen[page_drawn + (y << 6) + (y << 4) + (x >> 2)] =
                    image.rows[row][(x + (shift >> 3)) & mask];
        row++;
    }
}

void show_still()
{
    char p, page;
    Image image;

    if (load_image(image, 'M', 54, 0, 0, ALL, 1)) {
        clear_screen();
        adjust_palette();
        for (page = 0; page < 2; page++) {
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, center_view, 0);
            }
            flip_page();
            if (!page)
                set_palette();
        }
        wait_frames(150);
        free_image(image);
    }
}

void fade_from_white()
{
    int i;

    fade += fade_dir;
    adjust_palette();
    if (fade >= 15) {
        set_palette();
        fade_dir = 0;
    } else {
        outportb(0x3c8, 0);
        for (i = 0; i < 768; i++)
            outportb(0x3c9, (palette[i] * fade >> 6) + ((15 - fade) << 2));
    }
}

void show_flashes()
{
    char p, i;
    int number;
    Image image;

    for (number = 58; number <= 60; number++)
        if (load_image(image, 'M', number, 0, 0, ALL, 1)) {
            clear_screen();
            outportb(0x3c8, 0);
            for (p = 0; p < 255; p++) {
                outportb(0x3c9, 63);
                outportb(0x3c9, 63);
                outportb(0x3c9, 63);
            }
            play_effect(104, 1);
            fade = 0;
            fade_dir = 1;
            for (i = 0; i < 2; i++) {
                for (p = 0; p < 4; p++) {
                    select_plane(p);
                    draw_image(image, center_view, 0);
                }
                flip_page();
            }
            for (i = 0; i < 150; i++) {
                flip_page();
                fade_from_white();
            }
            free_image(image);
        }
}

/* The second picture rolls up over the first one */
void show_curtain()
{
    char p, y = 198, page;
    Image image;
    View view;
    int top;

    image.width = 320;
    image.height = 200;
    create_image(image, 0, 0, 0, 1);
    top = center_view.top;
    clear_screen();
    if (load_part(image, 'M', 55, 0, 10, ALL)) {
        adjust_palette();
        set_palette();
        for (page = 0; page < 2; page++) {
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, center_view, 0);
            }
            flip_page();
        }
        wait_frames(30);
    }
    if (load_part(image, 'M', 56, 24, 13, ALL)) {
        adjust_palette();
        set_palette();
        play_effect(103, 4);
        while (y > 10) {
            set_view(view, top + y, top + y + 2, top, top + 320);
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, view, y);
            }
            y--;
            flip_page();
        }
        stop_loop();
        play_effect(102, 1);
        wait_frames(50);
    }
    if (load_part(image, 'M', 57, 24, 13, ALL)) {
        play_effect(13, 1);
        for (page = 0; page < 2; page++) {
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, center_view, 0);
            }
            flip_page();
            if (!page) {
                adjust_palette();
                set_palette();
            }
        }
        wait_frames(150);
    }
    free_image(image);
    black_out(0, 0);
}

void draw_diver(int x, int y, Anim &anim, View &above, View &below)
{
    if (y < 154) {
        draw_frame(2, x, y, anim, above, 0);
        draw_frame(3, x, y - 149, anim, below, 0);
    } else
        draw_frame(3, x, 154, anim, center_view, 0);
}

void show_shore()
{
    Anim anim;
    char p, step = 0;
    int top = center_view.top;
    char swimmer[8] = {5, 5, 6, 6, 7, 7, 6, 6};
    Image sky, water;
    View above, below;
    char sleeper[16] = {5, 5, 5, 5, 5, 6, 6, 6, 7, 7, 7, 7, 7, 6, 6, 6};

    set_view(above, top, top + 149, top, top + 320);
    set_view(below, top + 149, top + 171, top, top + 320);
    if (load_image(sky, 'M', 51, 0, 1, ALL, 1)) {
        if (load_image(water, 'M', 52, 0, 1, ALL, 1)) {
            load_anim(52, 'S', anim, ALL);
            clear_screen();
            adjust_palette();
            set_palette();
            do {
                for (p = 0; p < 4; p++) {
                    select_plane(p);
                    draw_pattern(sky, above, 0, 3);
                    draw_pattern(water, below, step, 31);
                    draw_frame(0, (256 - step) >> 1, 148, anim, above, 0);
                    draw_frame(4, (400 - step) >> 1, 148, anim, above, 0);
                    draw_frame(1, (600 - step) >> 1, 148, anim, above, 0);
                    draw_frame(4, (760 - step) >> 1, 148, anim, above, 0);
                    draw_frame(0, (706 - step) >> 1, 148, anim, above, 0);
                    if (step < 48)
                        draw_frame(4, (530 - step) >> 1, step + 100, anim, above, 0);
                    else
                        draw_frame(4, (530 - step) >> 1, 148, anim, above, 0);
                    draw_frame(2, 550 - step, (step << 1) - 400, anim, center_view, 0);
                    draw_diver(220 - step, step << 1, anim, above, below);
                    draw_diver(400 - step, (step << 1) - 40, anim, above, below);
                    draw_frame(3, 330 - step, 154, anim, center_view, 0);
                    draw_frame(3, 80 - step, 154, anim, center_view, 0);
                    draw_frame(swimmer[step & 7], 470 - step, 154, anim, center_view, 0);
                    draw_frame(sleeper[step & 15], 490 - step, 154, anim, center_view, 0);
                }
                step++;
                flip_page();
            } while (step < 255);
            black_out(0, 0);
            free_anim(anim);
            free_image(water);
        }
        free_image(sky);
    }
}

void fill_box(int left, int top, int right, int bottom, Image &image, char color)
{
    char *to;
    int x, y;

    for (y = top; y < bottom; y++) {
        to = image.rows[y] + left;
        for (x = left; x < right; x++) {
            *to = color;
            to++;
        }
    }
}

void show_farewell()
{
    char p, i;
    Image image;
    List walker;

    clear_screen();
    fade = 15;
    fade_dir = 0;
    for (i = 0; i < 240; i++)
        clear_color(i);
    if (load_image(image, 'M', 50, 240, 1, ALL, 1)) {
        adjust_palette();
        set_palette();
        init_list(walker, 1);
        add_thing(walker, 250, 128, 57, 5);
        walker.items->dx = -1;
        paste_frame(250, 130, sprites.frames[*frames[5]], image);
        fill_box(0, 128, 320, 200, image, 0);
        fill_box(0, 80, 50, 128, image, 0);
        fill_box(0, 75, 53, 80, image, 0);
        while (fade) {
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, center_view, 0);
                draw_list(walker, center_view, 0);
            }
            flip_page();
            animate(walker);
            walker.items->x--;
            switch (walker.items->x) {
            case 120:
                fade_dir = -1;
                break;
            case 220:
                play_effect(24, 1);
                break;
            }
            update_colors(0);
        }
        delete walker.items;
        free_image(image);
    }
}

/* One line in big letters, until a key is hit or for some time */
void show_banner(char *s, int time)
{
    Anim letters;
    char p;
    View view;
    Image image;
    int t = 0;

    set_view(view, 80, 104, screen_left, screen_left + 320);
    new_image(image, 320, 24);
    load_anim(1, 'S', letters, ALL);
    clear_color(0);
    draw_big_text(s, letters, 18, image, 0, 28);
    clear_screen();
    fade_dir = 1;
    fade_from = 0;
    do {
        read_input(320, 200);
        if (t == time || key || button_any)
            fade_dir = -1;
        t++;
        for (p = 0; p < 4; p++) {
            select_plane(p);
            draw_image(image, view, 0);
        }
        flip_page();
        update_colors(0);
    } while (fade);
    free_image(image);
    free_anim(letters);
}

struct Bounce {
    int y;
    int speed;
    int power;
    int low;
};

/* Letters that fall into place and bounce */
void bounce_title(Image &image, char *s, char shade, int top)
{
    int i, left;
    int width = 0;
    int still;
    int rest = 0;
    Bounce *fall;
    Anim letters;
    char c;
    int was;
    View view;
    int n, x;

    if (top && wide)
        top += 40;
    set_view(view, top, top + 45, screen_left, screen_left + 320);
    new_image(image, 320, 45);
    load_anim(1, 'S', letters, ALL);
    if (shade)
        for (i = 0; i < 48; i++)
            colors[i + 48] = colors[i] * ((i % 3 == 2) * 0.6 + 0.8);
    clear_color(0);
    for (n = 0; s[n]; n++) {
        c = char_index[s[n]];
        width += ((letters.frames[c].width - letters.frames[c].ox) << 2) - 26;
    }
    width >>= 2;
    left = 324 - width;
    left <<= 1;
    left -= 13;
    fall = new Bounce[n];
    for (i = 0; i < n; i++) {
        if (shade)
            fall[i].y = (i << 3) + 90;
        else
            fall[i].y = -(i << 3);
        fall[i].speed = 4;
        fall[i].power = 4;
        fall[i].low = 1;
    }
    adjust_palette();
    set_palette();
    do {
        fill_image(image, 0);
        x = left;
        still = 0;
        for (n = 0; s[n]; n++) {
            c = char_index[s[n]];
            paste_shaded(x >> 2, fall[n].y, letters.frames[c], image, shade);
            x += ((letters.frames[c].width - letters.frames[c].ox) << 2) - 26;
            fall[n].y += fall[n].speed;
            was = fall[n].low;
            fall[n].low = fall[n].y < 30;
            if (fall[n].low != was) {
                if (fall[n].power < 0)
                    fall[n].power = -fall[n].power - 1;
                else if (fall[n].power > 0)
                    fall[n].power = -(fall[n].power - 1);
            } else if (fall[n].speed < fall[n].power)
                fall[n].speed++;
            else if (fall[n].speed > fall[n].power)
                fall[n].speed--;
            if (!fall[n].speed && !fall[n].power)
                still++;
        }
        for (i = 0; i < 4; i++) {
            select_plane(i);
            draw_image(image, view, 0);
        }
        flip_page();
        update_colors(0);
        if (still == n)
            rest++;
    } while (rest < 4);
    delete fall;
    free_anim(letters);
    fade = 0;
}

/* Copy what isn't transparent of one picture into another */
void merge_image(Image &from, Image &to, int y)
{
    int first = 0;
    int last = from.height;
    char c;
    int row, x;

    if (wide)
        if (y) {
            last -= 20;
            y += 20;
        } else
            first += 20;
    for (row = first; row < last; row++) {
        for (x = 0; x < 320; x++) {
            c = from.rows[row][x];
            if (c)
                to.rows[y][x] = c;
        }
        y++;
    }
}

void enter_name(char *s);

/* If an episode begins with this level: its picture and its name */
void show_episode()
{
    int p;
    Image name, title, image;
    char s[32];
    char own[768];
    int i;

    use_colors(own);
    for (i = 0; i < episode_count; i++)
        if (episodes[i].first == level && episodes[i].set == level_set) {
            sprintf(s, "%s %i", text[54], episodes[i].number + 1);
            play_effect(33, 1);
            if (!load_image(image, 'W', episodes[i].number, 32, 1, level_set, 1)) {
                show_banner(s, 100);
                show_banner(episodes[i].name, 100);
            } else {
                clear_screen();
                bounce_title(title, s, 0, 0);
                bounce_title(name, episodes[i].name, 16, 155);
                fade_from = 32;
                merge_image(title, image, 0);
                merge_image(name, image, 155);
                black_out(48, 0);
                fade = 0;
                fade_dir = 1;
                do {
                    read_input(320, 200);
                    if (fade_dir == 0 && (key || button_any)) {
                        fade_dir = -1;
                        fade_from = 0;
                    }
                    for (p = 0; p < 4; p++) {
                        select_plane(p);
                        draw_image(image, center_view, 0);
                    }
                    flip_page();
                    update_colors(0);
                } while (fade);
                free_image(image);
                free_image(name);
                free_image(title);
            }
        }
    use_colors(base_palette);
}

/* One of the numbered boxes to choose a level from */
void draw_box(int i, int number, Image &image, int current, int hot)
{
    int top;
    char s[6];
    char color = box_colors[current == number][hot];
    int x, y;

    if (i < 40) {
        x = (i % 10 << 5) + 2;
        top = (i / 10 << 5) + 22;
        for (y = top; y < top + 26; y++) {
            _fmemset(&image.rows[y + 2][x + 2], 0, 26);
            _fmemset(image.rows[y] + x, color, 26);
        }
        sprintf(s, "%i", number);
        top += 16;
        x++;
        draw_text(image, s, x, top);
    }
}

int current_episode()
{
    int found = NONE;
    int i;

    for (i = 0; i < episode_count; i++)
        if (episodes[i].first <= level && episodes[i].last >= level && episodes[i].set == level_set)
            found = i;
    return found;
}

/* A cheat: go to any level */
void choose_level()
{
    int old, done;
    int again = 1;
    char p;
    char *title = text[55];
    char *hint = text[63];
    char *hint2 = text[64];
    Image image;
    int n, i;

    while (again) {
        old = level;
        again = 0;
        n = current_episode();
        if (n != NONE) {
            if (!load_image(image, 'M', 1, 128, 1, ALL, 1))
                fatal_error("Can't load image", NULL);
            draw_text(image, title, center_text(title), 10);
            draw_text(image, hint, center_text(hint), 168);
            draw_text(image, episodes[n].name, center_text(episodes[n].name), 178);
            draw_text(image, hint2, center_text(hint2), 188);
            for (i = episodes[n].first; i <= episodes[n].last; i++)
                draw_box(i - episodes[n].first, i, image, old, 0);
            level = -1;
            done = 0;
            clear_screen();
            adjust_palette();
            set_palette();
            do {
                read_input(center_view.width, center_view.height);
                if (level != -1)
                    draw_box(level - episodes[n].first, level, image, old, 0);
                level = -1;
                if (mouse_y > 20) {
                    level = (mouse_y - 20) / 32 * 10 + mouse_x / 32 + episodes[n].first;
                    if (episodes[n].last < level)
                        level = -1;
                }
                if (level != -1)
                    draw_box(level - episodes[n].first, level, image, old, 1);
                if (button_any && level != -1)
                    done = 1;
                pointer.items->x = mouse_x;
                pointer.items->y = mouse_y;
                animate(pointer);
                for (p = 0; p < 4; p++) {
                    select_plane(p);
                    draw_image(image, center_view, 0);
                    draw_list(pointer, center_view, 0);
                }
                flip_page();
                if (key == '-' && n) {
                    n--;
                    again = 1;
                }
                if (key == '+' && n < episode_count - 1) {
                    n++;
                    again = 1;
                }
                if (again) {
                    level = episodes[n].first;
                    level_set = episodes[n].set;
                    done = 1;
                }
            } while (!done);
            black_out(0, 0);
            free_image(image);
        }
    }
}

unsigned random_seed()
{
    long now;

    return time(&now);
}

/* Load a level and show what it is. 1 if the player wants another one. */
int show_level(int with_episode)
{
    int left;
    int i = 0;
    int p = 0;
    int has_text = 0;
    int again = 0;
    int number;
    Image title, image;

    text_colors[2] = 0;
    text_colors[1] = 111;
    if (cheats[1])
        choose_level();
    else if (with_episode)
        show_episode();
    number = current_episode();
    number = number == NONE ? NONE : episodes[number].number;
    load_level();
    clear_screen();
    bounce_title(title, level_name, 0, 0);
    fade_from = 16;
    delete level_name;
    if (!(load_image(image, 'J', number, 128, 1, level_set, 0) ? 1 : load_image(image, 'M', 1, 128, 1, ALL, 0))) {
        black_out(0, 0);
        clear_screen();
        free_image(title);
        fade_from = 0;
        return again;
    }
    draw_map(image);
    if (cheats[1])
        draw_text(image, text[65], 160 - (text_width(text[65]) >> 1), 95);
    merge_image(title, image, 0);
    left = 160 - ((tool_count - 1) << 3);
    for (i = 0; i < tool_count; i++) {
        paste_outline((i << 4) + left, 180, sprites.frames[*frames[tool_ids[i]]], image);
        paste_frame((i << 4) + left, 180, sprites.frames[*frames[tool_ids[i]]], image);
    }
    draw_status(image);
    fade_dir = 1;
    fade = 0;
    if (find_block('D', level, level_set)) {
        has_text = 1;
        clear_find();
    }
    fade_dir = 1;
    fade = 0;
    black_out(16, 0);
    do {
        read_input(320, 200);
        if (fade_dir == 0) {
            if (cheats[1] && key == ' ') {
                again = 1;
                has_text = 0;
                with_episode = 0;
            }
            if (key || button_any) {
                fade_dir = -1;
                if (!has_text)
                    fade_from = 0;
            }
        }
        for (p = 0; p < 4; p++) {
            select_plane(p);
            draw_image(image, center_view, 0);
        }
        flip_page();
        update_colors(0);
    } while (fade);
    if (has_text) {
        List guide;

        init_list(guide, 1);
        add_thing(guide, 160, 60, 52, 5);
        free_image(image);
        if (!load_image(image, 'M', 1, 128, 1, ALL, 1))
            fatal_error("Can't load image", NULL);
        merge_image(title, image, 0);
        draw_text_block(image, 'D', level, text_colors[1], 310, level_set);
        fade_dir = 1;
        fade = 0;
        do {
            read_input(320, 200);
            if ((key || button_any) && fade_dir == 0) {
                fade_dir = -1;
                fade_from = 0;
            }
            animate(guide);
            for (p = 0; p < 4; p++) {
                select_plane(p);
                draw_image(image, center_view, 0);
                draw_list(guide, center_view, 0);
            }
            flip_page();
            update_colors(0);
        } while (fade);
        delete guide.items;
    }
    free_image(title);
    free_image(image);
    if (again)
        free_level();
    seed = random_seed();
    logging = cheats[7];
    if (logging) {
        char name[16];
        char s[100];

        sprintf(name, "LEVEL%03i.DE2", level);
        seed %= 255;
        log_file = fopen(name, "wt");
        if (log_file) {
            sprintf(s, "%s %s", text2[14], name);
            show_banner(s, 100);
            fprintf(log_file, "DUCKS ROLLING DEMO v2\n\nLEVEL:    %i\nRANDOM:   %i\nTIME:     5000\n\n[DATA]\n",
                    level, seed);
        } else
            logging = 0;
    }
    return again;
}

void print_line()
{
    int i;

    printf("\n");
    textcolor(7);
    for (i = 0; i < 80; i++)
        cprintf("-");
}

/* Read episodes (or help texts) of a data file; skip them if keep is 0 */
int read_episodes(Episode *list, int i, int &count, int set, int keep)
{
    int number = 0;
    Episode skipped;
    Episode *e = &skipped;
    int first = i;

    for (; i < count; i++) {
        if (keep)
            e = &list[i];
        e->name = read_string(data_file);
        e->first = fgetc(data_file);
        e->last = fgetc(data_file);
        e->set = set;
        e->number = number++;
        e->is_last = i == count - 1;
    }
    if (!keep)
        count -= i - first;
    return keep ? i : first;
}

char *egg_errors[2] = {
    "Primary EGG must be a complete set of data",
    "Attempting to load more than one primary EGG"
};

/* What the open data files have to offer */
void build_index()
{
    int n, m;
    int episode_total = 0;
    int help_total = 0;
    int k;
    char *name, *about;
    int j;
    int i, d;

    episode_count = 0;
    print_line();
    textcolor(15);
    cprintf("Building episode index...");
    print_line();
    printf("\n");
    for (i = 0; i < egg_count; i++) {
        if (!find_block('Z', 1, i))
            fatal_error("No information block in loaded EGG file", eggs[i].name);
        eggs[i].version = fgetc(data_file);
        if (eggs[i].version < 4 || eggs[i].version > 6)
            fatal_error("Not a data file for this version of Ducks", eggs[i].name);
        eggs[i].free_levels = fgetc(data_file);
        n = fgetc(data_file);
        if (eggs[i].in_play)
            episode_count += n;
        help_count += fgetc(data_file);
        clear_find();
    }
    episodes = new Episode[episode_count];
    if (!episodes)
        fatal_error(out_of_memory, NULL);
    help_texts = new Episode[help_count];
    if (!help_texts)
        fatal_error(out_of_memory, NULL);
    n = 0;
    m = 0;
    for (i = 0; i < egg_count; i++) {
        find_block('Z', 1, i);
        fgetc(data_file);
        fgetc(data_file);
        episode_total += fgetc(data_file);
        help_total += fgetc(data_file);
        n = read_episodes(episodes, n, episode_total, i, eggs[i].in_play);
        name = read_string(data_file);
        about = read_string(data_file);
        textcolor(14);
        cprintf("%s: ", eggs[i].name);
        textcolor(15);
        cprintf("%s", name);
        textcolor(7);
        cprintf("\r\n%s\r\n", about);
        delete name;
        delete about;
        if (fgetc(data_file) == (i != 0))
            fatal_error(egg_errors[i != 0], eggs[i].name);
        eggs[i].info = read_string(data_file);
        for (k = 0; k < i; k++)
            if (!strcmp(eggs[i].info, eggs[k].info))
                fatal_error("Same EGG loaded twice", NULL);
        m = read_episodes(help_texts, m, help_total, i, 1);
        eggs[i].demos = fgetc(data_file);
        if (eggs[i].in_play)
            demo_count += eggs[i].demos;
        eggs[i].demo_end = demo_count;
        clear_find();
    }
    if (demo_count == 0)
        fatal_error("No valid rolling demos found", NULL);
    demos = new Episode[demo_count];
    if (!demos)
        fatal_error(out_of_memory, NULL);
    d = 0;
    for (i = 0; i < egg_count; i++)
        if (eggs[i].in_play)
            for (j = 0; j < eggs[i].demos; j++) {
                demos[d].set = i;
                demos[d].first = j;
                demos[d].name = new char[20];
                if (!demos[d].name)
                    fatal_error(out_of_memory, NULL);
                sprintf(demos[d].name, "%s %i", eggs[i].name, j);
                d++;
            }
}

void show_episode_end(int number, int set)
{
    Image image;
    char own[768];

    use_colors(own);
    if (load_image(image, 'M', 7, 0, 1, ALL, 1)) {
        text_colors[1] = 1;
        draw_text_block(image, 'E', number, 1, 270, set);
        set_action(pointer.items[0], 0);
        show_image(image, 0);
        free_image(image);
    }
    use_colors(base_palette);
}

/* After a level: was it the last one of an episode, and that the last of all? */
int end_episode(int number, int set)
{
    int last = 0;
    int i;

    for (i = 0; i < episode_count; i++)
        if (episodes[i].last == number && episodes[i].set == set) {
            play_effect(26, 1);
            show_banner(text[47], 100);
            show_episode_end(episodes[i].number, set);
            last = episodes[i].is_last;
        }
    return last;
}

void set_score(int points, char *name, int i)
{
    scores[i].score = points;
    copy_string(name, scores[i].name);
    scores[i].game = game_id;
}

/* The score goes into the list, but only once for every game */
void game_over()
{
    int place;
    char s[22];
    int i;
    int n = 9;

    show_banner(text[48], 100);
    free_samples();
    in_bonus = 0;
    was_bonus = 0;
    sprintf(s, "%s: %i", text[50], score);
    show_banner(s, 100);
    if (game_id) {
        for (n = 0; n < 10; n++)
            if (scores[n].game == game_id)
                break;
        if (n == 10)
            n--;
    }
    if (!game_id || scores[n].game != game_id || scores[n].score < score) {
        for (place = 9; place >= 0; place--)
            if (scores[place].score > score)
                break;
        if (place != 10) {
            if (++place <= n) {
                delete scores[n].name;
                for (i = n; i > place; i--) {
                    scores[i].name = scores[i - 1].name;
                    scores[i].score = scores[i - 1].score;
                    scores[i].game = scores[i - 1].game;
                }
                loop_sample(39, volume, ALL);
                enter_name(s);
                set_score(score, s, place);
                free_samples();
            }
        }
    }
    show_scores(400);
}

/* The pages of a help text */
void show_help(int number)
{
    int page = help_texts[number].first;
    int going = 1;
    int more, less, x, p;
    char own[768];
    Image image;
    char s[256];
    int stay;

    clear_screen();
    use_colors(own);
    fade = 0;
    fade_dir = 1;
    do {
        if (load_image(image, 'M', 7, 0, 1, ALL, 1)) {
            stay = 1;
            more = help_texts[number].last != page;
            less = help_texts[number].first != page;
            text_colors[1] = 1;
            draw_text_block(image, 'H', page, 0, 270, help_texts[number].set);
            sprintf(s, "Page %i of %i", page - help_texts[number].first + 1,
                    help_texts[number].last - help_texts[number].first + 1);
            text_colors[1] = 3;
            draw_text(image, help_texts[number].name, 5, 3);
            draw_text(image, s, 315 - text_width(s), 3);
            sprintf(s, "%s%s%s", less ? text[71] : "", text[72], more ? text[73] : "");
            x = 160 - (text_width(s) >> 1);
            text_colors[1] = 5;
            draw_text(image, s, x, 187);
            do {
                if (fade_dir == 0) {
                    read_input(320, 200);
                    if (button_any || key == ' ')
                        if (more)
                            key = 337;
                        else
                            key = 27;
                    switch (key) {
                    case '+':
                    case 333:
                    case 336:
                    case 337:
                    case '=':
                        if (more) {
                            page++;
                            stay = 0;
                            play_effect(3, 1);
                        } else
                            play_effect(23, 1);
                        break;
                    case 328:
                    case 329:
                    case 331:
                    case '-':
                        if (less) {
                            page--;
                            stay = 0;
                            play_effect(3, 1);
                        } else
                            play_effect(23, 1);
                        break;
                    case 27:
                        fade_dir = -1;
                        going = 0;
                        play_effect(5, 1);
                        break;
                    case 0:
                        break;
                    default:
                        play_effect(23, 1);
                        break;
                    }
                }
                for (p = 0; p < 4; p++) {
                    select_plane(p);
                    draw_image(image, center_view, 0);
                }
                flip_page();
                update_colors(0);
                if (!fade)
                    stay = 0;
            } while (stay);
            free_image(image);
        }
    } while (going);
    use_colors(base_palette);
    read_input(320, 200);
}

int new_level = 0;
char save_name[] = "GAME-.SG";

/* The saved games; for saving, the free places too */
void add_saves(Menu &m, int saving)
{
    FILE *f;
    char *name, *label;
    int i;
    int type;

    if (saving)
        type = 8;
    else
        type = 9;
    for (i = 1; i < 6; i++) {
        save_name[4] = i + '0';
        f = fopen(save_name, "rb");
        if (f) {
            while (fgetc(f))
                ;
            name = read_string(f);
            add_command(m, name, type, &always, i);
            fclose(f);
            delete name;
        } else if (saving) {
            label = new char[20];
            sprintf(label, "%s %i", text[36], i);
            add_command(m, label, type, &always, i);
            delete label;
        }
    }
}

/* The levels come from the data file with this description */
void find_level_set(char *info, char *name)
{
    int i, k;

    level_set = ALL;
    for (k = 0; k < egg_count; k++) {
        for (i = 0; info[i]; i++)
            if (info[i] != eggs[k].info[i])
                break;
        if (!info[i])
            level_set = k;
    }
    if (level_set == ALL)
        fatal_error("A required data file isn't loaded", name);
}

int load_demo(int n)
{
    int number, set;
    char *info, *name;
    int i;

    set = demos[n].set;
    number = demos[n].first;
    if (find_block('R', number, set)) {
        info = read_string(data_file);
        name = read_string(data_file);
        if (*info)
            find_level_set(info, name);
        else
            level_set = set;
        delete info;
        delete name;
        seed = fgetc(data_file);
        level = fgetc(data_file);
        demo_drop_count = fgetc(data_file);
        demo_drops = new Drop[demo_drop_count];
        if (!demo_drops)
            fatal_error(out_of_memory, NULL);
        for (i = 0; i < demo_drop_count; i++) {
            demo_drops[i].x = read_word(data_file);
            demo_drops[i].y = read_word(data_file);
            demo_drops[i].frame = read_word(data_file);
        }
        demo_tool_count = fgetc(data_file);
        demo_tools = new Step[demo_tool_count];
        if (!demo_tools)
            fatal_error(out_of_memory, NULL);
        for (i = 0; i < demo_tool_count; i++) {
            demo_tools[i].value = fgetc(data_file);
            demo_tools[i].frame = read_word(data_file);
        }
        demo_move_count = fgetc(data_file);
        demo_moves = new Step[demo_move_count];
        if (!demo_moves)
            fatal_error(out_of_memory, NULL);
        demo_move = 0;
        for (i = 0; i < demo_move_count; i++) {
            demo_moves[i].value = fgetc(data_file);
            demo_moves[i].frame = read_word(data_file);
        }
        clear_find();
        return 1;
    } else
        return 0;
}

int load_any_demo()
{
    int n;

    srand(random_seed());
    score = 0;
    lives = 5;
    n = rand() % demo_count;
    return load_demo(n);
}

int scores_next = 0;

/* A menu, and what goes on while nobody touches it */
Item *use_menu(Menu &m, int &chosen, int leave)
{
    Item *item;
    int old, done;

    do {
        item = run_menu(m, chosen, leave);
        done = 0;
        switch (item->type) {
        case 10:
            if (scores_next)
                show_scores(400);
            else if (load_any_demo()) {
                load_level();
                delete level_name;
                smooth = 5;
                in_bonus = 0;
                old = cheats[2];
                cheats[2] = 0;
                play_level(1);
                cheats[2] = old;
                delete demo_moves;
                delete demo_drops;
                delete demo_tools;
                free_samples();
            } else
                show_banner("DEMO MISSING", 100);
            scores_next = !scores_next;
            break;
        case 21:
            if (load_demo(item->number)) {
                load_level();
                delete level_name;
                smooth = 5;
                in_bonus = 0;
                old = cheats[2];
                cheats[2] = 0;
                play_level(1);
                cheats[2] = old;
                delete demo_moves;
                delete demo_drops;
                delete demo_tools;
                free_samples();
            } else
                show_banner("DEMO MISSING", 100);
            break;
        default:
            done = 1;
            break;
        }
    } while (!done);
    return item;
}

/* The menus as they are during a game */
void start_playing()
{
    playing = 1;
    rename_item(main_menu.items[0], text[3]);
    game_menu.items[0].type = 2;
    if (new_level)
        rename_item(game_menu.items[0], text[6]);
    else
        rename_item(game_menu.items[0], text[5]);
}

/* A remark for those who go on with a game that is in the high scores */
void check_finished(int id)
{
    char i;

    for (i = 0; i < 10; i++)
        if (scores[i].game == id)
            show_text_page(250, 'H', ALL);
}

int load_game()
{
    int n;
    Item *item;
    FILE *f;
    char *info, *name;
    char c;
    Menu m;
    int with_return;
    int loaded = 0;

    clear_menu(m);
    add_title(m, text[34]);
    add_saves(m, 0);
    add_command(m, text[33], 15, &always, 0);
    m.back = 17;
    item = use_menu(m, n, 1);
    if (item->type != 15) {
        save_name[4] = item->number + '0';
        f = fopen(save_name, "rb");
        if (f) {
            with_return = 0;
            do {
                c = fgetc(f);
                if (c == '2')
                    with_return = 1;
            } while (c);
            delete read_string(f);
            info = read_string(f);
            name = read_string(f);
            find_level_set(info, name);
            free_levels = eggs[level_set].free_levels;
            delete info;
            delete name;
            game_id = read_word(f);
            score = read_word(f);
            next_life = read_word(f);
            level = fgetc(f);
            lives = fgetc(f);
            new_level = fgetc(f);
            if (with_return)
                return_level = fgetc(f);
            start_playing();
            loaded = 1;
            check_finished(game_id);
            fclose(f);
        }
    }
    free_menu(m);
    return loaded;
}

/* Type into a line of the menu. The last character of the text is the cursor. */
int type_text(char *s, int line, int can_cancel)
{
    char p, length;
    int ok = 1;
    char *c;
    int known = 0;

    outportb(0x3c8, 0);
    outportb(0x3c9, 0);
    outportb(0x3c9, 0);
    outportb(0x3c9, 0);
    do {
        pulse_step++;
        pulse_step &= 15;
        read_input(320, 200);
        if (fade_dir != -1 && key && key < 256) {
            length = strlen(s);
            key = toupper(key);
            if (key == 13) {
                if (length > 1) {
                    fade_dir = -1;
                    s[length - 1] = 0;
                    play_effect(3, 1);
                } else
                    play_effect(23, 1);
            } else if (key == 8) {
                if (length > 1) {
                    s[length - 2] = '`';
                    s[length - 1] = 0;
                    play_effect(8, 1);
                } else
                    play_effect(23, 1);
            } else if (key == 27 && can_cancel) {
                fade_dir = -1;
                ok = 0;
                play_effect(15, 1);
            } else {
                known = 0;
                c = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ,.!'-?/:";
                do {
                    if (*c == key) {
                        known = 1;
                        break;
                    } else if (*c == 0)
                        break;
                    c++;
                } while (!known);
                if (known) {
                    if (length < 20) {
                        s[length - 1] = key;
                        s[length] = '`';
                        s[length + 1] = 0;
                        play_effect(18, 1);
                    }
                } else
                    play_effect(23, 1);
            }
        }
        if (pulsing)
            draw_big_text(s, big_font, menu_top + (line << 3) + (line << 4) + 42, world, 0, pulse[pulse_step]);
        else
            draw_big_text(s, big_font, menu_top + (line << 3) + (line << 4) + 42, world, 0, pulse[2]);
        for (p = 0; p < 4; p++) {
            select_plane(p);
            draw_full();
        }
        flip_page();
        update_colors(0);
    } while (fade);
    free_image(background);
    free_image(world);
    free_anim(big_font);
    use_colors(base_palette);
    return ok;
}

void enter_name(char *s)
{
    int n;
    Menu m;

    clear_menu(m);
    add_title(m, text[0]);
    add_command(m, text[60], 11, &always, 0);
    sprintf(s, "%s: %u", text[50], score);
    add_command(m, s, 11, &never, 0);
    m.back = 7;
    use_menu(m, n, 0);
    strcpy(s, "`");
    type_text(s, n, 0);
    free_menu(m);
}

void check_code(char *name, char *code, int show)
{
    char right[8];
    unsigned long sum = 0x8f12;
    unsigned long step = 0x30a8;
    char letters[28] = "ABCDEFGHIJKLMNOPQRSTUVWXYZ ";
    int i;
    char c;
    int k, found;

    for (i = 0; name[i]; i++) {
        c = name[i];
        found = -1;
        for (k = 0; letters[k]; k++)
            if (letters[k] == c)
                found = k;
        if (found != -1) {
            sum += step * (found + 1);
            sum %= 65530;
            step += 0x6b0b;
            step %= 0x406c;
        }
    }
    sum++;
    sprintf(right, "%06u", (unsigned)sum);
    if (registered) {
        registered = 0;
        delete owner;
    }
    if (!strcmp(code, right) && strcmp(name, "MR. BLACK")) {
        if (show)
            show_banner(text[57], 100);
        registered = 1;
        copy_string(name, owner);
        owner_code = (unsigned)sum + 1;
    } else if (show) {
        show_banner(text[58], 100);
        show_banner(text[59], 100);
    } else
        cprintf("Invalid registration details...\r\n");
}

void enter_code()
{
    int n, was_playing;
    Menu m;
    char name[22];
    char code[22];
    int ok;

    clear_menu(m);
    add_title(m, text[56]);
    add_command(m, text[60], 11, &always, 0);
    add_command(m, text[33], 15, &always, 0);
    m.back = 7;
    was_playing = playing;
    playing = 1;
    use_menu(m, n, 0);
    if (m.items[n].type == 11) {
        strcpy(name, "`");
        ok = type_text(name, n, 1);
    } else
        ok = 0;
    free_menu(m);
    if (ok) {
        clear_menu(m);
        add_title(m, text[56]);
        add_command(m, text[61], 11, &always, 0);
        add_command(m, text[33], 15, &always, 0);
        m.back = 7;
        use_menu(m, n, 0);
        if (m.items[n].type == 11) {
            strcpy(code, "`");
            ok = type_text(code, n, 0);
        } else
            ok = 0;
        free_menu(m);
        if (ok)
            check_code(name, code, 1);
    }
    if (!ok)
        show_banner("ABORTED", 100);
    playing = was_playing;
}

void save_game()
{
    int n;
    Item *item;
    FILE *f;
    int ok;
    Menu m;
    char name[22];

    clear_menu(m);
    add_title(m, text[35]);
    add_saves(m, 1);
    add_command(m, text[33], 15, &always, 0);
    m.back = 7;
    item = use_menu(m, n, 0);
    if (item->type != 15) {
        _fstrcpy(name, m.items[n].text);
        _fstrcpy(name + strlen(name), "`");
        ok = type_text(name, n, 1);
        if (ok) {
            save_name[4] = item->number + '0';
            f = fopen(save_name, "wb");
            if (f) {
                fprintf(f, "Ducks Saved Game v1.2");
                fputc(0, f);
                write_string(f, name);
                write_string(f, eggs[level_set].info);
                write_string(f, eggs[level_set].name);
                if (!game_id) {
                    last_game_id++;
                    game_id = last_game_id;
                }
                write_word(game_id, f);
                write_word(score, f);
                write_word(next_life, f);
                fputc(level, f);
                fputc(lives, f);
                fputc(new_level, f);
                fputc(return_level, f);
                fclose(f);
            } else
                show_banner(text[37], 100);
        } else
            show_banner(text[38], 100);
    }
    free_menu(m);
}

/* 320 x 200, or 360 x 240 with a frame around what needs only 320 x 200 */
void init_screen(int mode)
{
    set_video_mode(0x13);
    outportb(0x3c4, 4);
    outportb(0x3c5, 6);
    outportb(0x3d4, 0x14);
    outportb(0x3d5, 0);
    outportb(0x3d4, 0x17);
    outportb(0x3d5, 0xe3);
    if (mode) {
        outpw(0x3d4, 0x2c11);
        outportb(0x3c2, 0xe7);
        outpw(0x3d4, 0x6b00);
        outpw(0x3d4, 0x5901);
        outpw(0x3d4, 0x5a02);
        outpw(0x3d4, 0x8e03);
        outpw(0x3d4, 0x5e04);
        outpw(0x3d4, 0x8a05);
        outpw(0x3d4, 0x2d13);
        outpw(0x3d4, 0x8e11);
        outpw(0x3d4, 0x2c11);
        outpw(0x3d4, 0x0d06);
        outpw(0x3d4, 0x3e07);
        outpw(0x3d4, 0xea10);
        outpw(0x3d4, 0xac11);
        outpw(0x3d4, 0xdf12);
        outpw(0x3d4, 0xe715);
        outpw(0x3d4, 0x0616);
        screen_width = 360;
        screen_height = 240;
        put_dot = put_pixel_wide;
        screen_left = 20;
    } else {
        screen_width = 320;
        screen_height = 200;
        put_dot = put_pixel;
        screen_left = 0;
    }
    wide = mode;
    set_view(panel_view, screen_height - 40, screen_height, screen_left, screen_left + 320);
    set_view(center_view, (screen_height >> 1) - 100, (screen_height >> 1) + 100, screen_left, screen_left + 320);
    set_view(full_view, 0, screen_height, 0, screen_width);
}

/* Go from menu to menu, and play */
void main_loop(Menu *m)
{
    Item *item;
    int n;
    char own[768];
    char s[32];
    int going = 1;

    do {
        item = use_menu(*m, n, 1);
        switch (item->type) {
        case 18:
            m = item->next;
            break;
        case 4:
            going = 0;
            break;
        case 12:
        case 13:
            clear_screen();
            init_screen(item->type == 13);
            black_out(0, 0);
            m = &display_menu;
            break;
        case 20:
            if (buttons[0] == buttons[1] || buttons[0] == buttons[2] || buttons[1] == buttons[2])
                show_banner(text2[9], 200);
            else
                m = &control_menu;
            break;
        case 5:
            save_game();
            m = &game_menu;
            break;
        case 14:
            enter_code();
            break;
        case 7:
            show_help(item->number);
            break;
        case 6:
            load_game();
            m = &game_menu;
            break;
        case 1:
            in_bonus = 0;
            return_level = 0;
            m = &game_menu;
            level = episodes[item->number].first;
            level_set = episodes[item->number].set;
            free_levels = eggs[level_set].free_levels;
            new_level = 1;
            lives = 5;
            score = 0;
            next_life = 5000;
            start_playing();
        case 2:
            do {
                if (in_bonus) {
                    play_effect(41, 1);
                    show_banner(text[40], 200);
                }
                while (show_level(new_level))
                    ;
                smooth = 2;
                if (free_levels < level && !registered && !in_bonus) {
                    free_level();
                    show_text_page(252, 'H', ALL);
                    m = &main_menu;
                    game_over();
                    reset_menus();
                } else if (play_level(0)) {
                    if (!in_bonus && !was_bonus) {
                        new_level = 1;
                        play_effect(2, 1);
                        show_picture('M', 2, 50, ALL);
                        show_totals();
                        if (score > next_life) {
                            lives++;
                            play_effect(32, 1);
                            show_banner(text[46], 100);
                            next_life += 5000;
                        }
                        free_samples();
                        if (end_episode(level, level_set)) {
                            if (level_set == 0) {
                                use_colors(own);
                                show_launch();
                                loop_sample(74, volume, ALL);
                                show_shore();
                                show_curtain();
                                show_still();
                                free_samples();
                                show_flashes();
                                loop_sample(74, volume, ALL);
                                show_farewell();
                                free_samples();
                                black_out(0, 0);
                                read_input(320, 200);
                                use_colors(base_palette);
                            }
                            m = &main_menu;
                            game_over();
                            reset_menus();
                        } else
                            level++;
                    }
                } else {
                    new_level = 0;
                    if (!cheats[3])
                        lives--;
                    sprintf(s, "%s: %i", text[53], lives);
                    show_banner(s, 100);
                    free_samples();
                    if (!lives) {
                        m = &main_menu;
                        play_effect(22, 1);
                        show_picture('M', 6, 50, ALL);
                        game_over();
                        reset_menus();
                    }
                }
                if (playing)
                    start_playing();
            } while (in_bonus || was_bonus);
            break;
        case 3:
            game_over();
            reset_menus();
            m = &main_menu;
            break;
        }
    } while (going);
}

/* The animations and what is known about every action */
void load_actions()
{
    int count, length;
    char main_egg;
    int i, k;

    if (!find_block('G', 0, ALL))
        fatal_error("No animation data", NULL);
    count = read_word(data_file);
    if (count > 111)
        fatal_error("Too many animations", NULL);
    for (i = 0; i < count; i++) {
        length = read_word(data_file);
        frames[i] = new unsigned[length + 1];
        for (k = 0; k < length; k++)
            frames[i][k] = read_word(data_file);
        frames[i][length] = 999;
        reach[i] = fgetc(data_file);
        fall_kind[i] = fgetc(data_file);
        tool_name[i] = fgetc(data_file);
        traits[i] = fgetc(data_file);
        next_action[i] = read_word(data_file);
    }
    clear_find();
    main_egg = block_egg;
    data_version = eggs[main_egg].version;
    for (i = 0; i < egg_count; i++)
        if (find_block('Z', ALL, i)) {
            eggs[i].kind = fgetc(data_file) - '0';
            clear_find();
        } else
            eggs[i].kind = 1;
    for (i = 0; i < egg_count; i++)
        switch (eggs[main_egg].kind) {
        case 2:
            eggs[i].in_play = main_egg == i;
            break;
        default:
            eggs[i].in_play = eggs[i].kind == 0 || main_egg == i;
        }
}

/* Never allocated: the names go to 0000:0000, over the first interrupt vectors */
char **egg_files = NULL;
int egg_file_count = 0;

inline void add_egg_file(char *name, char **list, char *complaint)
{
    if (*name)
        if (egg_file_count < 5) {
            copy_string(name, list[egg_file_count]);
            egg_file_count++;
        } else if (complaint)
            fatal_error(complaint, NULL);
}

/* The data files are listed after [EGGS] */
void read_ini(char *path)
{
    FILE *f;
    int in_list = 0;
    char line[256];
    int i, more;

    f = fopen(path, "rt");
    if (f) {
        while (!feof(f)) {
            more = 1;
            for (i = 0; more; i++) {
                if (i == 255)
                    fatal_error("Line too long in INI file", NULL);
                line[i] = fgetc(f);
                if (line[i] == '/')
                    line[i] = '\\';
                if (line[i] == '\n' || feof(f)) {
                    more = 0;
                    line[i] = 0;
                }
            }
            if (line[0] == '[')
                in_list = !strcmp("[EGGS]", line);
            else if (in_list)
                add_egg_file(line, egg_files, "Can't load that many eggs");
        }
        fclose(f);
    }
}

char *settings_name = "settings.dat";

int read_settings()
{
    FILE *f;
    char c;
    char s[20];
    int i, old;

    last_game_id = 0;
    f = fopen(settings_name, "rb");
    if (f) {
        old = 1;
        do {
            c = fgetc(f);
            if (c == '!')
                old = 0;
        } while (c);
        if (old)
            printf("Old %s format! Converting file...\n\n", settings_name);
        for (i = 0; i < 6; i++)
            options[i] = fgetc(f);
        if (old) {
            buttons[0] = !options[2];
            buttons[1] = 2;
            buttons[2] = options[2];
        } else
            for (i = 0; i < 3; i++)
                buttons[i] = fgetc(f);
        for (i = 0; i < 3 - old; i++)
            levels[i] = fgetc(f);
        registered = fgetc(f);
        if (registered) {
            owner = read_string(f);
            owner_code = read_word(f);
            sprintf(s, "%06u", owner_code - 1);
            check_code(owner, s, 0);
        }
        for (i = 0; i < 10; i++) {
            delete scores[i].name;
            scores[i].score = read_word(f);
            scores[i].name = read_string(f);
            scores[i].game = read_word(f);
            if (scores[i].game > last_game_id)
                last_game_id = scores[i].game;
        }
        fclose(f);
        return 1;
    } else
        return 0;
}

/* The saved games have numbers too */
void find_last_game()
{
    unsigned n;
    FILE *f;
    unsigned id;

    for (n = 1; n < 6; n++) {
        save_name[4] = n + '0';
        f = fopen(save_name, "rb");
        if (f) {
            while (fgetc(f))
                ;
            delete read_string(f);
            delete read_string(f);
            delete read_string(f);
            id = read_word(f);
            if (id > last_game_id)
                last_game_id = id;
            fclose(f);
        }
    }
}

void write_settings()
{
    FILE *f;
    int i;

    f = fopen(settings_name, "wb");
    if (f) {
        fprintf(f, "!");
        fputc(0, f);
        for (i = 0; i < 6; i++)
            fputc(options[i], f);
        for (i = 0; i < 3; i++)
            fputc(buttons[i], f);
        for (i = 0; i < 3; i++)
            fputc(levels[i], f);
        fputc(registered, f);
        if (registered) {
            write_string(f, owner);
            write_word(owner_code, f);
        }
        for (i = 0; i < 10; i++) {
            write_word(scores[i].score, f);
            write_string(f, scores[i].name);
            write_word(scores[i].game, f);
        }
        fclose(f);
    }
}

void start_up()
{
    int mouse_buttons;
    int i, k;

    textcolor(7);
    textbackground(0);
    clrscr();
    textcolor(15);
    cprintf("DUCKS v1.21\r\n\r\n");
    for (k = 0; k < 3; k++) {
        messages[k] = new Image;
        messages[k]->width = 316;
        messages[k]->height = 15;
        create_image(*messages[k], 0, 0, 0, 1);
    }
    mouse_buttons = init_mouse();
    if (!mouse_buttons)
        fatal_error("No mouse driver", NULL);
    cprintf("%i button mouse found\r\n\r\n", mouse_buttons);
    for (i = 0; i < 10; i++)
        set_score((10 - i) * 1000, "TIM FURNISH", i);
    read_ini("EGGS.INI");
    if (!egg_file_count)
        add_egg_file("EGGS\\MAIN.EGG", egg_files, NULL);
    read_settings();
    textcolor(7);
    cprintf("Registered to: ");
    textcolor(registered ? 15 : 0x8f);
    cprintf("%s\r\n\r\n", registered ? owner : "UNREGISTERED");
    alloc_eggs(egg_file_count);
    for (i = 0; i < egg_file_count; i++) {
        if (!open_egg(egg_files[i]) && !i)
            fatal_error("Couldn't load primary data file", NULL);
        delete egg_files[i];
    }
    load_all_texts();
    init_char_index();
    load_font();
    load_anim(0, 'S', sprites, ALL);
    load_actions();
    build_index();
    build_menus();
    init_list(pointer, 1);
    add_thing(pointer, 0, 0, 20, 5);
    reset_menus();
    print_line();
    textcolor(15);
    cprintf("Press ESC to skip sound check, any other key to continue...");
    print_line();
    do
        read_input(320, 200);
    while (!key);
    if (key == 27)
        sound_on_card = 0;
    else {
        printf("\n");
        sound_on_card = init_sound();
        set_rate(11000);
        print_line();
        textcolor(15);
        cprintf("Press a key to begin...");
        print_line();
        do
            read_input(320, 200);
        while (!key);
    }
}

int on_break()
{
    return 1;
}

void main()
{
    ctrlbrk(on_break);
    start_up();
    init_screen(wide);
    graphics_on = 1;
    black_out(0, 0);
    read_input(320, 200);
    find_last_game();
    show_banner("", 100);
    show_notices();
    play_effect(43, 1);
    show_picture('M', 5, 50, ALL);
    show_banner(text[39], 100);
    play_effect(40, 1);
    show_picture('M', 8, 100, ALL);
    if (!registered)
        show_banner(text[62], 100);
    play_effect(11, 1);
    main_loop(&main_menu);
    if (!registered) {
        show_picture('M', 100, 250, ALL);
        show_picture('M', 101, 250, ALL);
        show_picture('M', 102, 250, ALL);
        show_help(2);
    }
    show_picture('M', 103, 250, ALL);
    free_samples();
    set_video_mode(3);
    write_settings();
    close_eggs();
    clrscr();
}
