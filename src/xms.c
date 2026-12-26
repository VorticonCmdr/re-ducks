/* TCC: -ml -2 -G -K */
#include <dos.h>
#include <stdlib.h>
#include "xms.h"

static void (far *xms_driver)(void) = NULL;

int xms_installed(void)
{
    _AX = 0x4300;
    geninterrupt(0x2f);
    if (_AL == 0x80)
        return 1;
    else
        return 0;
}

void xms_get_driver(void)
{
    asm {
        mov ax, 4310h
        int 2fh
        mov word ptr [xms_driver], bx
        mov word ptr [xms_driver + 2], es
    }
}

int xms_version(void)
{
    asm {
        mov ah, 0
        call dword ptr [xms_driver]
    }
}

unsigned xms_free_memory(void)
{
    asm {
        mov ah, 8
        call dword ptr [xms_driver]
        mov ax, dx
    }
}

int xms_alloc(unsigned *handle, unsigned kbytes)
{
    asm {
        mov ah, 9
        mov dx, kbytes
        call dword ptr [xms_driver]
        les di, handle
        mov es:[di], dx
    }
}

int xms_resize(unsigned handle, unsigned kbytes)
{
    asm {
        mov ah, 0fh
        mov bx, kbytes
        mov dx, handle
        call dword ptr [xms_driver]
    }
}

int xms_release(unsigned *handle)
{
    asm {
        mov ah, 0ah
        les di, handle
        mov dx, es:[di]
        call dword ptr [xms_driver]
        mov word ptr es:[di], 0
    }
}

int xms_move(XMS_MOVE *move)
{
    asm {
        push ds
        push es
        mov ax, ds
        mov es, ax
        mov ah, 0bh
        lds si, move
        call dword ptr es:[xms_driver]
        pop es
        pop ds
    }
}
