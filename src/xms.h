/* Extended memory, and the BLASTER environment variable. */

typedef struct {
    unsigned long length;
    unsigned src_handle;
    unsigned long src_ofs;
    unsigned dst_handle;
    unsigned long dst_ofs;
} XMS_MOVE;

int xms_installed(void);
void xms_get_driver(void);
int xms_version(void);
unsigned xms_free_memory(void);
int xms_alloc(unsigned *handle, unsigned kbytes);
int xms_resize(unsigned handle, unsigned kbytes);
int xms_release(unsigned *handle);
int xms_move(XMS_MOVE *move);

int detect_settings(unsigned *baseio, unsigned *irq, unsigned *dma, unsigned *dma16);
