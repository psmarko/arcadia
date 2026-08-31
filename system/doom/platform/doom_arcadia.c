#define DOOM_IMPLEMENTATION

#include "PureDOOM.h"
#include "ego.h"

static void arcadia_print(const char* str)
{
    ego_uart_put_str(str);
}

static void* arcadia_malloc(int size)
{
    return ego_alloc_alloc((unsigned int)size);
}

static void arcadia_free(void* ptr)
{
    ego_alloc_free(ptr);
}

extern const unsigned char __doom_wad_start[];
extern const unsigned char __doom_wad_end[];

typedef struct {
    int position;
    int open;
} arcadia_file_t;

static arcadia_file_t wad_file;

static int arcadia_is_wad_name(const char* filename) {
    const char* expected = "./doom1.wad";

    while (*filename && *filename == *expected) {
        ++filename;
        ++expected;
    }

    return *filename == *expected;
}

static int arcadia_wad_size(void) {
    return (int)(__doom_wad_end - __doom_wad_start);
}

static void* arcadia_open(const char* filename, const char* mode) {
    if (!arcadia_is_wad_name(filename) || !mode || mode[0] != 'r' || wad_file.open) return 0;

    wad_file.position = 0;
    wad_file.open = 1;
    return &wad_file;
}

static void arcadia_close(void* handle) {
    if (handle == &wad_file) wad_file.open = 0;
}

static int arcadia_read(void* handle, void* buf, int count) {
    arcadia_file_t* file = (arcadia_file_t*)handle;
    if (file != &wad_file || !file->open || !buf || count < 0) return -1;

    int available = arcadia_wad_size() - file->position;

    if (count > available) count = available;

    unsigned char* dst = (unsigned char*) buf;
    for (int index = 0; index < count; ++index)
        dst[index] = __doom_wad_start[file->position + index];

    file->position += count;
    return count;
}

static int arcadia_write(void* handle, const void* buf, int count) {
    return -1;
}

static int arcadia_seek(void* handle, int offset, doom_seek_t origin) {
    arcadia_file_t* file = (arcadia_file_t*)handle;
    if (file != &wad_file || !file->open) return -1;

    int base;
    if (origin == DOOM_SEEK_SET) base = 0;
    else if (origin == DOOM_SEEK_CUR) base = file->position;
    else if (origin == DOOM_SEEK_END) base = arcadia_wad_size();
    else return -1;

    if (offset >= 0) {
        if (offset > arcadia_wad_size() - base) return -1;
    } else if (offset < -base) {
        return -1;
    }

    file->position = base + offset;
    return 0;
}

static int arcadia_tell(void* handle)
{
    arcadia_file_t* file = (arcadia_file_t*)handle;
    if (file != &wad_file || !file->open) return -1;

    return file->position;
}

static int arcadia_eof(void* handle)
{
    arcadia_file_t* file = (arcadia_file_t*)handle;
    if (file != &wad_file || !file->open) return 1;

    return file->position >= arcadia_wad_size();
}


#define F 100000000u

static void arcadia_gettime(int* sec, int* usec)
{
    // 100MHz makes DOOM "playable" since it thinks
    // it is running faster than it is, and doesn't
    // need to play catch up on every update given
    // we are not simulating fast enough.
    unsigned int cycles = ego_timer_cycles();

    if (sec) *sec = (int)(cycles / F);
    if (usec) *usec = (int)((cycles % F) / (F / 1000000u));
}

static void arcadia_exit(int code)
{
    ego_sim_exit((unsigned char)code);
}

static char* arcadia_getenv(const char* var)
{
    return ".";
}

void doom_arcadia_setup(void)
{
    doom_set_print(arcadia_print);
    doom_set_malloc(arcadia_malloc, arcadia_free);
    doom_set_file_io(arcadia_open, arcadia_close, arcadia_read, arcadia_write, arcadia_seek, arcadia_tell, arcadia_eof);
    doom_set_gettime(arcadia_gettime);
    doom_set_exit(arcadia_exit);
    doom_set_getenv(arcadia_getenv);
}
