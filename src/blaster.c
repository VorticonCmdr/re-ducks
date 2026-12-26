/* TCC: -ml -2 -G -K */
#include <stdlib.h>
#include <string.h>
#include "blaster.h"

int get_setting(char *settings, char id, int hex, unsigned *value)
{
    char *p;
    char buf[128];
    char number[128];

    strcpy(buf, settings);
    if (strchr(buf, id)) {
        p = strchr(buf, id) + 1;
        if (strchr(p, ' '))
            *strchr(p, ' ') = 0;
        if (hex)
            strcpy(number, "0x");
        else
            strcpy(number, "");
        strcat(number, p);
        *value = strtoul(number, NULL, 0);
        return 1;
    } else {
        value = NULL;
        return 0;
    }
}

int detect_settings(unsigned *baseio, unsigned *irq, unsigned *dma, unsigned *dma16)
{
    char settings[128];

    if (!getenv("BLASTER"))
        return 0;
    strupr(strcpy(settings, getenv("BLASTER")));
    if (!get_setting(settings, 'A', 1, baseio))
        return 0;
    if (!get_setting(settings, 'I', 0, irq))
        return 0;
    if (!get_setting(settings, 'D', 0, dma))
        return 0;
    get_setting(settings, 'H', 0, dma16);
    return 1;
}
