/* TCC: -ml -2 -G */
#include <dos.h>
#include <conio.h>
#include "stub.h"

extern unsigned dsp_write_port, dsp_read_status_port, dsp_read_port;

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

STUB(sub_14a21)
STUB(sub_14a65)
STUB(sub_14c8a)
STUB(sub_14c9f)
STUB(sub_14cb0)
STUB(sub_14cbc)
STUB(sub_14cd9)
STUB(sub_14d26)
STUB(sub_14d75)
STUB(sub_14e74)
STUB(sub_14eb0)
STUB(sub_14ed7)
STUB(sub_14f07)
STUB(sub_15138)
STUB(sub_15176)
STUB(sub_151d2)
STUB(sub_15267)
STUB(sub_15298)
STUB(sub_152c6)
STUB(sub_1531e)
STUB(sub_1533d)
STUB(sub_15353)
STUB(sub_1536c)
STUB(sub_153a8)
STUB(sub_155a5)
STUB(sub_155be)
STUB(sub_156cc)
STUB(sub_15768)
STUB(sub_1579b)
STUB(sub_157c1)
STUB(sub_157f6)
STUB(sub_1580c)
STUB(sub_1589c)
STUB(sub_15917)
STUB(sub_15969)
STUB(sub_1599a)
