# File formats

Read from the reconstructed source. `tools/egg.py` implements all of this:

- `egg.py` reads all 303 blocks of `Main.egg` exactly to their last byte.
- `egg.py -settings` reads the shipped `SETTINGS.DAT` completely.
- `egg.py -save` follows `save_game()`; there was no saved game to test it on.

Meanings marked (?) are read from the code and not tried out in the game.

## Common

| Name | Bytes |
|---|---|
| byte | 1 |
| word | 2, **high byte first** |
| offset | 4, low byte first (the only number stored this way) |
| string | word length, then the characters, each **plus 1** |

## EGG files

    word    number of blocks n
    n times:  byte kind, word number, offset
    data      starts at 2 + 7 * n; the offsets count from here

Up to five files are loaded; the first is the primary one. Without a given file the search runs
from the last file to the first, so a later file can replace blocks. Of the number only the low
byte is ever searched for. `ALL` = 255 stands for "any file".

| Kind | In Main.egg | Contents | Format |
|---|---|---|---|
| `A` | 2 | Picture after a bonus level | picture |
| `B` | 20 | Background | picture |
| `C` | 6 | Animation of the holes | animation |
| `D` | 14 | Hint before a level (number = level) | texts |
| `E` | 4 | Text at the end of an episode | texts |
| `F` | 1 | Small font | font |
| `G` | 1 | Frames and properties of all actions | actions |
| `H` | 27 | Help pages. 250 finished game, 251 and 253 menu texts, 252 unregistered, 254 cheat words, 255 tool names | texts |
| `J` | 0 | Title screen of a level, instead of `M` 1 | picture |
| `L` | 84 | Level | level |
| `M` | 22 | Title, menu and story pictures | picture |
| `Q` | 9 | Solid object | picture |
| `R` | 6 | Rolling demo | demo |
| `S` | 4 | Sprites: 0 game, 1 menu letters, 50 and 52 end sequence | animation |
| `T` | 8 | Tiles, 20 x 20, one below the other | picture |
| `W` | 4 | Picture of an episode | picture |
| `X` | 87 | Sound effect | sound |
| `Y` | 2 | Text after a bonus level | texts |
| `Z` | 2 | 1 information, 255 kind of file | below |

### Picture

    word width, word height
    byte number of colours, then 3 bytes (red, green, blue, 0-255) for each
    runs until width * height pixels are complete:
        16 bytes  colours of this run
        word      number of pixels
        bytes     two pixels each, low nibble first; an index into the 16 colours

An odd run ends in the middle of a byte; the next one starts with a new byte. Four pictures end
with the header of one more run (count 1) without its pixel. The game never reads it.

### Animation

    word number of frames
    each:  byte width, height, x origin, y origin; width * height pixels, column by column
    byte number of colours, byte first colour, 3 bytes for each colour

### Font

    byte number of shapes
    each:  byte width, byte height, characters that use the shape, byte 0, width * height pixels

### Texts

    byte number of strings, then the strings

A digit at the start of a line sets its colour. Long lines are wrapped when shown.

### Sound

    word length, then samples: 8 bits, mono, 11,000 per second

### Actions

Every moving thing has an action; ducks, tools and signs share one numbering.

    word number of actions (at most 111)
    each:  word number of frames, a word for each frame
           byte reach: how near a duck must come
           byte way of falling: 0 normal, 1 slow, 2 not at all, 3 rises, 4 never
           byte number of the tool's name (`H` 255)
           byte properties: 1 walks, 2 is a sign, 4 has pictures for left and right
           word next action, after the last frame

### Level

    byte   tile set (`T`), byte hole animation (`C`)
    byte   map width, byte height, then one tile number per field, row by row
    byte   background (`B`)
    byte   number of tools, then one action for each
    byte   number of things; each: word x, word y, byte action
    byte   number of ducks; each: word x, word y
    byte   which duck leads; not below the number of ducks: none
    string name
    7 bytes flags
    byte   movement of the background: 0-8, 4 = none
    word   game steps per unit of time; a level has 27 units
    byte   direction of the leader: 0 left, 1 stands, 2 right
    byte   sound that loops (`X`)
    byte   number of ambient sounds, then one number for each
    byte   number of solid objects; each: byte number (`Q`), word x, word y
    byte   level to go to from the bonus sign; 0: this is a bonus level that ends here
    4 bytes tint: strength, red, green, blue (of 256)

Things with a special meaning: 6-10 home for 1 to 5 ducks, 77 bonus sign, 79 random ducks.

| Flag | Effect | Levels |
|---|---|---|
| 0 | Lightning: the background flashes | 16, 41, 55 |
| 1 | Ducks roll downhill (?) | 16 levels |
| 2 | The background waves | 80 |
| 3 | A scratch runs over the picture, like an old film | 71 |
| 4 | Background colours are not tinted | 55 |
| 5 | Colours 0-15 and the sprites in the panel (80-111, shown as 224-255) are not tinted | most |
| 6 | Faster waves | none |

### Demo

    string id and string name of the EGG file; empty: the file of the demo
    byte   seed, byte level
    byte   number of tools used; each: word x, word y, word step
    byte   number of tool changes; each: byte tool, word step
    byte   number of moves; each: byte 5 + direction (-1, 0, 1), word step up to which it holds

### Information (`Z` 1)

    byte   version, 4 to 6
    byte   last level that is free without registration
    byte   number of episodes, byte number of help texts
    each episode:    string name, byte first level, byte last level
    string title, string author
    byte   1 primary, 0 secondary file
    string id: tells files apart, also in saved games
    each help text:  string name, byte first page, byte last page
    byte   number of demos

`Z` 255 is one digit. 0: the levels are always offered. 1, or no such block: only if the file is
the one with the actions (`G`). 2 in that file: only its own levels.

## EGGS.INI

Text. The lines after `[EGGS]` are paths of EGG files, the primary one first. Without any,
`EGGS\MAIN.EGG` is used.

## settings.dat

    byte  "!", byte 0
    6 bytes  options: sound, blood, left-handed (old, unused), smooth scroll, menu bounce, 360 x 240
    3 bytes  mouse button for walk, tool change, use: 0 left, 1 right, 2 middle
    3 bytes  ambience volume, speed, brightness
    byte     registered; if so: string name, word key + 1
    10 times word score, string name, word number of the game

Old files have no "!", no mouse buttons and no brightness; the game converts them.

## GAME-1.SG to GAME-5.SG

    "Ducks Saved Game v1.2", byte 0       plain text; without a "2" there is no last byte
    string name of the saved game
    string id, string name of the EGG file
    word   number of the game (ties it to the high scores)
    word   score, word score for the next extra life
    byte   level, byte lives, byte new level (1) or another try (0)
    byte   level to return to after a bonus level
