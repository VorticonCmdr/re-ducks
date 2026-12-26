/* PickEggs: the egg selector of Ducks. */
/* TCC: -ml -K -G */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <conio.h>
#include <ctype.h>
#include <dir.h>
#include <dos.h>
#include <errno.h>
#include <process.h>

#define SLOTS 5
#define ROWS 10

struct Entry {
    char name[13];
    Entry *next;
    int isdir;
};

struct Browser {
    Entry *list;                /* while reading a directory */
    Entry *items;               /* the same as an array */
    char path[66];
    int count;
    int top;
    int cur;
};

char *help[] = {
    "Welcome to the Ducks Egg Selector v1.2!",
    "",
    "Use the up and down cursor keys and ENTER to select",
    "new data files and add them to the list of files at",
    "the bottom of the screen.",
    "",
    "Press 2, 3, 4 or 5 to remove a file from the list.",
    "",
    "Hit ESC or Q when you're done."
};

int get_key(void)
{
    int key;

    key = getch();
    if (!key)
        key = getch() + 0x100;
    return key;
}

void reset_screen(void)
{
    textcolor(LIGHTGRAY);
    textbackground(BLACK);
    clrscr();
    _setcursortype(_NORMALCURSOR);
}

void fatal(char *message)
{
    reset_screen();
    printf("EGG SELECTOR FATAL ERROR:\n%s\n\nHit a key...\n", message);
    get_key();
    exit(1);
}

char *out_of_memory = "Out of memory";

inline void free_string(char *s)
{
    delete s;
}

void put_padded(char *text, int width, char pad)
{
    int i = 0;

    while (i < width && text[i])
        cprintf("%c", text[i++]);
    while (i++ < width)
        cprintf("%c", pad);
}

void draw_box(int left, int top, int right, int bottom)
{
    int y;
    int width = right - left;

    gotoxy(left, top);
    put_padded("\xc9", width, 0xcd);
    cprintf("\xbb");
    for (y = top + 1; y < bottom; y++) {
        gotoxy(left, y);
        put_padded("\xba", width, ' ');
        cprintf("\xba");
    }
    gotoxy(left, bottom);
    put_padded("\xc8", width, 0xcd);
    cprintf("\xbc");
}

int read_word(FILE *f)
{
    int value = (fgetc(f) << 8) + fgetc(f);

    return value;
}

void show_status(char *text, int blink)
{
    gotoxy(4, 4);
    textcolor((blink << 7) + WHITE);
    textbackground(RED);
    put_padded(text, 74, ' ');
}

void show_error(char *message, Browser *b)
{
    char line[80];

    sprintf(line, "ERROR: %s! Hit a key...", message);
    show_status(line, 1);
    get_key();
    show_status(b->path, 0);
}

int ask(char *question, Browser *b)
{
    int waiting = 1;
    int answer = 0;
    int key;
    char line[80];

    sprintf(line, "%s Please press Y or N...", question);
    show_status(line, 1);
    do {
        key = get_key();
        switch (key) {
        case 'Y':
        case 'y':
            answer = 1;
            waiting = 0;
            break;
        case 'N':
        case 'n':
            waiting = 0;
            break;
        }
    } while (waiting);
    show_status(b->path, 0);
    return answer;
}

void add_entry(Browser *b, char *name, int isdir)
{
    Entry *e = new Entry;

    if (e) {
        strcpy(e->name, name);
        e->isdir = isdir;
        e->next = b->list;
        b->list = e;
    } else
        fatal("Out of memory");
}

void list_to_array(Browser *b)
{
    Entry *e;
    Entry *old;
    int i;

    e = b->list;
    b->count = 0;
    while (e) {
        b->count++;
        e = e->next;
    }
    b->items = new Entry[b->count];
    if (!b->items)
        fatal("Out of memory");
    e = b->list;
    i = b->count;
    while (e) {
        old = e;
        i--;
        strcpy(b->items[i].name, e->name);
        b->items[i].isdir = e->isdir;
        b->items[i].next = 0;
        e = e->next;
        delete old;
    }
    b->list = 0;
}

void show_lines(char **lines, int n)
{
    int i;

    textcolor(WHITE);
    textbackground(RED);
    for (i = 0; i < ROWS; i++) {
        gotoxy(24, i + 7);
        put_padded(i < n ? lines[i] : "", 55, ' ');
    }
}

/* 0: not a data file, 1: secondary, 2: primary */
int show_details(Browser *b, char *name)
{
    char file[160] = "";
    char gap1[] = "";
    char type[60] = "";
    char gap2[] = "";
    char title[60] = "";
    char author[60] = "";
    char episodes[60] = "";
    char *info[] = {file, gap1, type, gap2, title, author, episodes};
    int i, j;
    int n;
    int result = 0;
    int episode_count;
    char kind;
    int id;
    int count;
    long pos;
    long info_pos = -1;
    FILE *f;

    f = fopen(name, "rb");
    show_status("GETTING FILE DETAILS...", 0);
    if (f) {
        count = read_word(f);
        for (i = 0; i < count; i++) {
            kind = fgetc(f);
            id = read_word(f);
            fread(&pos, 4, 1, f);
            if (kind == 'Z' && id == 1) {
                info_pos = pos;
                i = count;
            }
        }
        if (info_pos == -1)
            show_error("No information block", b);
        else {
            fseek(f, info_pos + count * 7 + 2, SEEK_SET);
            i = fgetc(f);
            if (i < 4 || i > 6)
                show_error("Not a data file for this version of Ducks", b);
            else {
                fgetc(f);
                episode_count = fgetc(f);
                fgetc(f);
                sprintf(info[0], "File:     %s", name);
                sprintf(info[6], "Episodes: %i", episode_count);
                for (i = 0; i < episode_count; i++) {
                    n = read_word(f) + 2;
                    while (n--)
                        fgetc(f);
                }
                sprintf(info[4], "Title:    ");
                sprintf(info[5], "Author:   ");
                n = read_word(f);
                if (n < 45)
                    info[4][n + 10] = 0;
                info[4][45] = 0;
                for (j = 0; j < n; j++)
                    if (j < 45)
                        info[4][j + 10] = fgetc(f) - 1;
                n = read_word(f);
                if (n < 45)
                    info[5][n + 10] = 0;
                info[5][45] = 0;
                for (j = 0; j < n; j++)
                    if (j < 45)
                        info[5][j + 10] = fgetc(f) - 1;
                result = fgetc(f) + 1;
                sprintf(info[2], "Type:     %s data file", result == 2 ? "Primary" : "Secondary");
                show_lines(info, 7);
            }
        }
        fclose(f);
    } else
        show_error("Couldn't open file for reading", b);
    show_status(b->path, 0);
    return result;
}

void change_dir(Browser *b, char *dir)
{
    struct ffblk ff;
    int done;

    textbackground(BLACK);
    textcolor(LIGHTGRAY);
    if (chdir(dir))
        show_error("Can't change to that directory", b);
    else {
        if (b->items)
            delete b->items;
        if (!getcwd(b->path, 66))
            fatal("Can't get current directory");
        done = findfirst("*", &ff, FA_DIREC);
        while (!done) {
            if (strcmp(ff.ff_name, "."))
                add_entry(b, ff.ff_name, 1);
            done = findnext(&ff);
        }
        done = findfirst("*.EGG", &ff, 0);
        while (!done) {
            add_entry(b, ff.ff_name, 0);
            done = findnext(&ff);
        }
        list_to_array(b);
        b->cur = 0;
        b->top = 0;
        show_status(b->path, 0);
    }
}

void draw_list(Browser *b)
{
    int i;

    if (b->cur < b->top)
        b->top = b->cur;
    if (b->cur > b->top + 9)
        b->top = b->cur - 9;
    for (i = 0; i < ROWS; i++) {
        gotoxy(4, i + 7);
        textbackground(4 - (b->cur == i + b->top));
        if (i + b->top < b->count) {
            textcolor(15 - b->items[i + b->top].isdir);
            put_padded(b->items[i + b->top].name, 15, ' ');
        } else {
            textcolor(WHITE);
            put_padded("", 15, ' ');
        }
    }
}

void add_file(Browser *b, char *dir, char *name, char **slots, int *used, int force)
{
    char *full;
    int root = strlen(dir) <= 3;
    char action;
    int i;

    full = new char[strlen(name) + strlen(dir) + 5];
    if (!full)
        fatal("Out of memory");
    sprintf(full, "%s%s%s", dir, root ? "" : "\\", name);
    for (i = 0; i < *used; i++)
        if (!strcmp(full, slots[i])) {
            show_error("That file's in the list already", b);
            free_string(full);
            return;
        }
    if (*used == SLOTS) {
        show_error("All of the slots are full", b);
        free_string(full);
        return;
    }
    if (force)
        action = 1;
    else {
        i = show_details(b, full);
        switch (i) {
        case 1:
            action = ask("Add this data file to the list?", b);
            break;
        case 2:
            action = ask("Use this as the new primary data file?", b) << 1;
            break;
        default:
            action = 0;
            break;
        }
        show_lines(help, 9);
    }
    switch (action) {
    case 0:
        free_string(full);
        break;
    case 2:
        while (*used > 0) {
            (*used)--;
            free_string(slots[*used]);
        }
    case 1:
        slots[*used] = full;
        (*used)++;
        break;
    }
}

void draw_slots(char **slots, int used, int selected)
{
    static char *keys = "P2345";
    int i;

    for (i = 0; i < SLOTS; i++) {
        gotoxy(4, i + 19);
        textcolor(selected == -1 || selected == i ? WHITE : LIGHTRED);
        textbackground(RED);
        cprintf("%c: ", keys[i]);
        put_padded(i < used ? slots[i] : "", 71, ' ');
    }
}

void remove_slot(int slot, char **slots, int *used)
{
    int i;

    free_string(slots[slot]);
    for (i = slot; i < *used - 1; i++)
        slots[i] = slots[i + 1];
    (*used)--;
}

void browse(Browser *b, char **slots, int *used)
{
    int running = 1;
    int key;

    while (running) {
        draw_list(b);
        key = get_key();
        switch (key) {
        case 13:
            if (b->items[b->cur].isdir)
                change_dir(b, b->items[b->cur].name);
            else {
                add_file(b, b->path, b->items[b->cur].name, slots, used, 0);
                draw_slots(slots, *used, -1);
            }
            break;
        case 27:
        case 'q':
        case 'Q':
            running = 0;
            break;
        case 0x148:             /* up */
            if (b->cur)
                b->cur--;
            break;
        case 0x150:             /* down */
            if (b->cur < b->count - 1)
                b->cur++;
            break;
        default:
            if (key >= '2' && key < *used + '1') {
                show_details(b, slots[key - '1']);
                draw_slots(slots, *used, key - '1');
                if (ask("Sure you want to remove this file from the list?", b))
                    remove_slot(key - '1', slots, used);
                show_lines(help, 9);
                draw_slots(slots, *used, -1);
            }
            break;
        }
    }
}

void draw_screen(void)
{
    textcolor(WHITE);
    textbackground(RED);
    clrscr();
    _setcursortype(_NOCURSOR);
    draw_box(2, 3, 79, 5);
    draw_box(2, 6, 20, 17);
    draw_box(2, 18, 79, 24);
    gotoxy(32, 2);
    cprintf("DUCKS EGG SELECTOR");
    show_lines(help, 9);
}

void save_list(char *name, char **slots, int *used)
{
    FILE *f;
    int i;

    f = fopen(name, "wt");
    if (!f)
        fatal("Can't open file for writing");
    fprintf(f, "This is the .ini file for Ducks\n(c) Hungry Software 1998-2000\n\n[EGGS]\n");
    for (i = 0; i < *used; i++)
        fprintf(f, "%s\n", slots[i]);
    fclose(f);
}

void add_path(Browser *b, char *name, char **slots, int *used, int force)
{
    if (strlen(name) > 1) {
        if (name[1] == ':')
            add_file(b, "", name, slots, used, force);
        else
            add_file(b, b->path, name, slots, used, force);
    }
}

void load_list(char *name, Browser *b, char **slots, int *used)
{
    FILE *f;
    int in_eggs = 0;
    int i;
    int reading;
    char line[256];

    f = fopen(name, "rt");
    if (f) {
        while (!feof(f)) {
            reading = 1;
            for (i = 0; reading; i++) {
                if (i == 255)
                    fatal("Line too long in INI file");
                line[i] = toupper(fgetc(f));
                if (line[i] == '/')
                    line[i] = '\\';
                if (line[i] == '\n' || feof(f)) {
                    reading = 0;
                    line[i] = 0;
                }
            }
            if (line[0] == '[')
                in_eggs = !strcmp("[EGGS]", line);
            else if (in_eggs)
                add_path(b, line, slots, used, 1);
        }
        fclose(f);
    } else
        add_path(b, "EGGS\\MAIN.EGG", slots, used, 1);
}

void main(int argc, char **argv)
{
    int used = 0;
    int run;
    Browser b;
    char *slots[SLOTS];
    char cwd[66];

    if (!getcwd(cwd, 66))
        fatal("Can't get current directory");
    draw_screen();
    b.list = 0;
    b.items = 0;
    change_dir(&b, ".");
    load_list("EGGS.INI", &b, slots, &used);
    change_dir(&b, "EGGS");
    draw_slots(slots, used, -1);
    if (argc > 1) {
        draw_list(&b);
        add_path(&b, argv[1], slots, &used, 0);
        draw_slots(slots, used, -1);
    }
    browse(&b, slots, &used);
    chdir(cwd);
    if (ask("Save this list of data files to EGGS.INI?", &b))
        save_list("EGGS.INI", slots, &used);
    run = ask("Run DUCKS.EXE now?", &b);
    reset_screen();
    if (run) {
        execl("DUCKS.EXE", "DUCKS.EXE", NULL);
        if (errno == ENOMEM)
            fatal("Not enough memory to launch DUCKS.EXE");
        else
            fatal("Couldn't launch DUCKS.EXE");
    }
}
