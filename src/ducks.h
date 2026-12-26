/* Types of the main game. */

struct Image {
    char **rows;                /* first visible row */
    char **row_mem;
    char **row_ptr;
    unsigned width;
    unsigned height;
    int border_x;
    int border_y;
    int extra;
};

/* One picture of an animation, or one letter of the menu font */
struct Frame {
    int width;
    int height;
    int ox;
    int oy;
    int unused;
    char *data;
};

struct Anim {
    int count;
    Frame *frames;
};

/* Ducks, tools, the pointer: everything that moves or changes */
struct Thing {
    long x;
    long y;
    long unused;
    long old_x;
    long old_y;
    signed char dx;
    signed char dy;
    signed char dir;
    int speed;
    char group;
    char lag;
    Thing *leader;
    int frame;
    unsigned fall;
    unsigned timer;
    int action;
    int last_action;
};

struct List {
    int max;
    int count;
    int current;
    int keep_order;
    Thing *items;
};

/* A part of the screen, and what part of the world it shows */
struct View {
    int top;
    int bottom;
    int left;
    int right;
    int width;
    int height;
    long x;
    long y;
};

struct Solid {
    Image image;
    int x;
    int y;
    int x2;
    int y2;
    int id;
};

/* An open data file */
struct Egg {
    FILE *f;
    char *name;
    char *info;
    int blocks;
    int start;
    char free_levels;
    char demo_end;
    char kind;
    char version;
    int in_play;
    char demos;
};

struct Shot {
    int x;
    int y;
    int on;
};

struct Letter {
    int width;
    int height;
    char *data;
};

struct Spark {
    unsigned long x;
    unsigned long y;
    int dx;
    int dy;
    char color;
    char size;
    int life;
};

struct Episode {
    char *name;
    int first;
    int set;
    int last;
    int number;
    int is_last;
};

struct Menu;

struct Item {
    char *text;
    Menu *next;
    int type;
    char column;
    char number;
    int *enabled;
};

struct Menu {
    Item items[7];
    int count;
    char back;
};

struct Score {
    char *name;
    unsigned score;
    int game;
};

struct Drop {
    int frame;
    int x;
    int y;
};

struct Step {
    int frame;
    char value;
};
