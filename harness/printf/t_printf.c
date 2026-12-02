#include "../core.h"
#include "proto.h"
#include <fcntl.h>
#include <sys/stat.h>

static void verify(int fd, int saved, int n, int actual, const char *ref)
{
    struct stat st;
    size_t got = 0;
    DISARM();
    int flush = fflush(stdout);
    int restored = dup2(saved, STDOUT_FILENO);
    close(saved);
    EXPECT_TRUE(flush == 0 && restored >= 0, "stdout restored", "capture error", "%s", pt_sh->call);
    EXPECT_TRUE(n >= 0 && n < 131072, "reference fits buffer", "reference overflow", "%s", pt_sh->call);
    EXPECT_INT(n, actual, "%s (return value)", pt_sh->call);
    EXPECT_TRUE(fstat(fd, &st) == 0, "capture readable", "fstat failed", "%s", pt_sh->call);
    EXPECT_INT(n, st.st_size, "%s (stdout length)", pt_sh->call);
    const unsigned char *data = pt_slurp(fd, &got);
    EXPECT_INT(n, got, "%s (captured length)", pt_sh->call);
    EXPECT_MEM(ref, data, got, "%s (stdout; expected \"%s\")", pt_sh->call, pt_escn(ref, got));
    close(fd);
}

#define CHECK(fmt, ...) do { \
    char ref[131072]; \
    const char *format = (fmt); \
    int n = snprintf(ref, sizeof(ref), format, ##__VA_ARGS__); \
    CALLING("ft_printf(\"%s\", %s) -> \"%s\"", pt_esc(format), #__VA_ARGS__, \
        n >= 0 && n < (int)sizeof(ref) ? pt_escn(ref, (size_t)n) : "<overflow>"); \
    int fd = pt_tmpfd(), saved = dup(STDOUT_FILENO); \
    EXPECT_TRUE(fd >= 0 && saved >= 0 && fflush(stdout) == 0 && dup2(fd, STDOUT_FILENO) >= 0, "stdout captured", "capture failed", "%s", pt_sh->call); \
    ARM(); \
    int actual = ft_printf(format, ##__VA_ARGS__); \
    verify(fd, saved, n, actual, ref); \
} while (0)

TEST("ft_printf", "printf", "empty and literal formats, percent escapes", T_SPEC)
{
    CHECK("");
    CHECK("Hello, 42!\n\t");
    CHECK("%%");
    CHECK("%%%%%%");
    CHECK("a%%b%%c");
}
TEST("ft_printf", "printf", "all 256 character bytes, including NUL", T_SPEC)
{
    for (int c = 0; c <= UCHAR_MAX; ++c)
        CHECK("[%c]-%c", c, c);
    CHECK("%c%c%c", 0, 255, 0);
    CHECK("%c", -1);
    CHECK("%c", 256);
}
TEST("ft_printf", "printf", "guarded format and strings, empty and high bytes", T_SPEC)
{
    const char *s = pt_gb_ro_str("hello\x80\xff");
    const char *f = pt_gb_ro_str("%s:%s");
    CHECK("%s", "");
    CHECK("%s", "a\tb\n%%");
    CHECK("[%s]", s);
    CHECK(f, "left", "");
    CHECK("%s", "abc\0ignored");
}
TEST("ft_printf", "printf", "signed decimal and integer boundaries", T_SPEC)
{
    const int a[] = {INT_MIN, INT_MIN+1,-1000000000,-100,-10,-1,0,1,9,10,99,100,INT_MAX-1,INT_MAX};
    for (size_t i = 0; i < sizeof(a)/sizeof(*a); ++i)
        CHECK("%d|%i", a[i], a[i]);
}
TEST("ft_printf", "printf", "unsigned and hexadecimal boundaries", T_SPEC)
{
    const unsigned a[] = {0,1,9,10,15,16,255,256,(unsigned)INT_MAX,(unsigned)INT_MAX+1u,UINT_MAX};
    for (size_t i = 0; i < sizeof(a)/sizeof(*a); ++i)
        CHECK("%u|%x|%X", a[i], a[i], a[i]);
}
TEST("ft_printf", "printf", "null, stack, heap and interior pointers", T_SPEC)
{
    int x = 0;
    char *p = malloc(32);
    EXPECT_TRUE(p != NULL, "allocation", "NULL", "harness allocation");
    CHECK("%p|%p|%p|%p", (void *)0,(void *)&x,(void *)p,(void *)(p+17));
    free(p);
}
TEST("ft_printf", "printf", "mixed conversions and repeated calls", T_SPEC)
{
    int x = 0;
    for (int i = 0; i < 32; ++i)
    {
        CHECK("%c:%s:%p:%d:%i:%u:%x:%X:%%", i,"42",(void *)&x,-i,i,(unsigned)i,(unsigned)i,(unsigned)i);
        CHECK("%%");
        CHECK("%s", "");
    }
}
TEST("ft_printf", "printf", "40 arguments across register and stack boundaries", T_SPEC)
{
    CHECK("%d %d %d %d %d %d %d %d %d %d "
          "%d %d %d %d %d %d %d %d %d %d "
          "%d %d %d %d %d %d %d %d %d %d "
          "%d %d %d %d %d %d %d %d %d %d",
          1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,
          21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40);
}
TEST("ft_printf", "printf", "seeded differential numeric fuzzing", T_SPEC)
{
    for (int i = 0; i < (pt_stress ? 3000 : 250); ++i)
    {
        unsigned u = pt_rand();
        int d = (int)(u & INT_MAX);
        if (u & 1u) d = -d;
        CHECK("%d/%i/%u/%x/%X", d,-d,u,u,u);
    }
}
TEST("ft_printf", "printf", "70000-byte string, return count beyond 16 bits", T_SPEC)
{
    size_t n = 70000;
    char *s = pt_gb_alloc(n + 1);
    memset(s, 'q', n);
    s[n] = 0;
    pt_gb_protect(s);
    CHECK("%s!", s);
}
TEST("ft_printf", "printf", "NULL string (platform convention)", T_CONV)
{
    const char *s = NULL;
    CHECK("[%s]", s);
}
TEST("ft_printf", "printf", "write failure returns negative", T_SPEC)
{
    int fd = open("/dev/full", O_WRONLY), saved = dup(STDOUT_FILENO);
    EXPECT_TRUE(fd >= 0 && saved >= 0 && dup2(fd, STDOUT_FILENO) >= 0, "redirected", "redirect failed", "write error setup");
    close(fd);
    CALLING("ft_printf(\"abc\") on /dev/full");
    ARM();
    int actual = ft_printf("abc");
    DISARM();
    (void)fflush(stdout);
    clearerr(stdout);
    EXPECT_TRUE(dup2(saved, STDOUT_FILENO) >= 0, "restored", "restore failed", "%s", pt_sh->call);
    close(saved);
    EXPECT_TRUE(actual < 0, "negative return", pt_fmt("%d", actual), "%s", pt_sh->call);
}
TEST("ft_printf", "bonus", "width and alignment for strings, characters and pointers", T_SPEC)
{
    int x = 0;
    CHECK("[%10s][%-10s][%5c][%-5c]", "hi","hi",'a',0);
    CHECK("[%25p][%-25p]", (void *)&x,(void *)&x);
    CHECK("[%3s]", "longer");
}
TEST("ft_printf", "bonus", "string precision and width", T_SPEC)
{
    CHECK("[%.0s][%.3s][%10.3s][%-10.3s]", "abc","abcdef","abcdef","abcdef");
    CHECK("[%.s][%.12s]", "abc","short");
}
TEST("ft_printf", "bonus", "numeric width, zero padding and signs", T_SPEC)
{
    CHECK("[%010d][%-10i][%+d][% d]", -42,-42,42,42);
    CHECK("[%+010d][% 010d][%010u]", 42,42,UINT_MAX);
    CHECK("[%08x][%-8X][%10u]", 42u,42u,42u);
}
TEST("ft_printf", "bonus", "numeric precision and zero suppression", T_SPEC)
{
    CHECK("[%.0d][%.0i][%.0u][%.0x][%.0X]", 0,0,0u,0u,0u);
    CHECK("[%10.6d][%-10.6i][%10.6u][%.12x][%.12X]", -42,42,42u,42u,42u);
    CHECK("[%08.4d][%08.4u]", 42,42u);
}
TEST("ft_printf", "bonus", "alternate hex and conflicting flags", T_SPEC)
{
    CHECK("[%#x][%#X][%#x][%#X]",42u,42u,0u,0u);
    CHECK("[%#010x][%#-10X][%#12.8x]",42u,42u,42u);
    CHECK("[%+ d][%-08d][%+.0d]",42,-42,0);
}
TEST("ft_printf", "bonus", "seeded combined flags", T_SPEC)
{
    for (int i = 0; i < 150; ++i)
    {
        unsigned u = pt_rand();
        int d = (int)(u & INT_MAX);
        CHECK("%+12.8d|%#014x|%-12.4X|% 12i|%012u",-d,u,u,d,u);
    }
}
