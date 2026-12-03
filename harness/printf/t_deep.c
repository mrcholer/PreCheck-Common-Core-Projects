/* Deep differential testing. Every generated argument matches its conversion.
 * The reference is libc snprintf in the C locale; no student implementation. */
#include "../core.h"
#include "proto.h"
#include <fcntl.h>
#include <sys/stat.h>
#include <errno.h>
#include <signal.h>

#define CAP (2u << 20)
static char reference[CAP];
static int capture_fd = -1;

static int capture_start(void)
{
    if (capture_fd < 0)
        capture_fd = pt_tmpfd();
    int saved = dup(STDOUT_FILENO);
    EXPECT_TRUE(capture_fd >= 0 && saved >= 0 && fflush(stdout) == 0
        && ftruncate(capture_fd, 0) == 0 && lseek(capture_fd, 0, SEEK_SET) == 0
        && dup2(capture_fd, STDOUT_FILENO) >= 0,
        "capture stdout", "capture error", "%s", pt_sh->call);
    return saved;
}

static void capture_end(int saved)
{
    DISARM();
    int rc = fflush(stdout);
    int restored = dup2(saved, STDOUT_FILENO);
    close(saved);
    EXPECT_TRUE(rc == 0 && restored >= 0, "restore stdout", "capture error", "%s", pt_sh->call);
}

static void compare(int n, int actual)
{
    struct stat st;
    size_t got;
    EXPECT_TRUE(n >= 0 && (size_t)n < CAP, "valid reference length", "reference overflow", "%s", pt_sh->call);
    EXPECT_INT(n, actual, "%s (return value)", pt_sh->call);
    EXPECT_TRUE(fstat(capture_fd, &st) == 0, "read capture size", "fstat failed", "%s", pt_sh->call);
    EXPECT_INT(n, st.st_size, "%s (stdout length)", pt_sh->call);
    const unsigned char *data = pt_slurp(capture_fd, &got);
    EXPECT_INT(n, got, "%s (captured length)", pt_sh->call);
    EXPECT_MEM(reference, data, got, "%s (stdout mismatch)", pt_sh->call);
}

/* Keep macro-local names distinct from arguments, and use static reference
 * storage to avoid consuming the runner's intentionally limited stack. */
#define DIFF(label, fmt, ...) do { \
    const char *df_fmt = (fmt); \
    int df_n = snprintf(reference, CAP, df_fmt, ##__VA_ARGS__); \
    CALLING("%s | format=\"%s\" | expected=\"%s\"", (label), pt_esc(df_fmt), \
        df_n >= 0 && (size_t)df_n < CAP ? pt_escn(reference, (size_t)df_n) : "<overflow>"); \
    int df_saved = capture_start(); \
    ARM(); \
    int df_actual = ft_printf(df_fmt, ##__VA_ARGS__); \
    capture_end(df_saved); \
    compare(df_n, df_actual); \
} while (0)

#define M(name) TEST("ft_printf", "printf", name, T_SPEC)
#define B(name) TEST("ft_printf", "bonus", name, T_SPEC)

M("deep: each conversion independently, including signed/unsigned limits")
{
    DIFF("signed min", "%d", INT_MIN);
    DIFF("signed max", "%i", INT_MAX);
    DIFF("unsigned max", "%u", UINT_MAX);
    DIFF("lower hex max", "%x", UINT_MAX);
    DIFF("upper hex max", "%X", UINT_MAX);
    DIFF("zero signed", "%d", 0);
    DIFF("zero integer", "%i", 0);
    DIFF("zero unsigned", "%u", 0u);
    DIFF("zero hex", "%x", 0u);
    DIFF("zero HEX", "%X", 0u);
    DIFF("empty string", "%s", "");
    DIFF("nul char", "%c", 0);
    DIFF("null pointer", "%p", (void *)0);
    DIFF("percent", "%%");
}

M("deep: powers of ten and sixteen, both sides of every digit transition")
{
    for (unsigned base = 10; base <= 16; base += 6)
    {
        uint64_t power = 1;
        while (power <= UINT_MAX)
        {
            for (int delta = -2; delta <= 2; ++delta)
            {
                int64_t v = (int64_t)power + delta;
                if (v < 0 || v > UINT_MAX) continue;
                unsigned u = (unsigned)v;
                DIFF(pt_fmt("base=%u, value=%u", base, u), "%u|%x|%X", u,u,u);
                if (u <= INT_MAX)
                {
                    int d = (int)u;
                    DIFF(pt_fmt("signed value=%d", d), "%d|%i|%d|%i", d,d,-d,-d);
                }
            }
            power *= base;
        }
    }
}

M("deep: bit patterns, each bit, complements and neighbors")
{
    for (unsigned bit = 0; bit < sizeof(unsigned) * CHAR_BIT; ++bit)
    {
        unsigned u = 1u << bit;
        unsigned values[] = {u, u-1u, u+1u, ~u, ~u+1u};
        for (size_t k = 0; k < sizeof(values)/sizeof(*values); ++k)
        {
            unsigned v = values[k];
            DIFF(pt_fmt("bit=%u value=%u", bit,v), "%u:%x:%X", v,v,v);
        }
    }
}

M("deep: signed character promotions and modulo-256 output")
{
    int values[] = {INT_MIN, INT_MIN+1,-65536,-1025,-513,-257,-256,-255,-129,-128,-1,0,1,127,128,255,256,257,511,512,1024,65535,INT_MAX};
    for (size_t k = 0; k < sizeof(values)/sizeof(*values); ++k)
    {
        int v = values[k];
        DIFF(pt_fmt("character argument=%d", v), "%c|%d|%c",v,v,v);
    }
}

M("deep: exhaustive short percent/text patterns")
{
    /* Three tokens per position: literal a, literal newline, valid %%.
     * No malformed lone percent signs or unsupported conversions. */
    for (unsigned code = 0; code < 729; ++code)
    {
        char f[13];
        size_t j = 0;
        unsigned x = code;
        for (unsigned k = 0; k < 6; ++k, x /= 3)
        {
            if (x % 3 == 2) { f[j++] = '%'; f[j++] = '%'; }
            else f[j++] = x % 3 ? '\n' : 'a';
        }
        f[j] = 0;
        DIFF(pt_fmt("pattern=%u", code), f);
    }
}

M("deep: NUL output at beginning, middle, end and between conversions")
{
    DIFF("leading NUL", "%c%s%d", 0,"abc",123);
    DIFF("middle NUL", "%s%c%u", "abc",0,123u);
    DIFF("trailing NUL", "%x%c", 255u,0);
    DIFF("many NUL bytes", "%c%c%c%c%c%c%c%c",0,0,0,0,0,0,0,0);
    DIFF("mixed binary", "%c%c%s%c%%",255,0,"\x80\xfe",0);
}

M("deep: guarded format and string at page boundaries, both directions")
{
    size_t lengths[] = {0,1,2,3,7,8,15,16,31,32,63,64,127,128,255,256,4095,4096,4097,8191,8192};
    for (size_t i = 0; i < sizeof(lengths)/sizeof(*lengths); ++i)
    {
        size_t mark = pt_gb_mark(), len = lengths[i];
        char *s = pt_gb_alloc(len+1), *f = pt_gb_alloc(len+3);
        for (size_t j = 0; j < len; ++j)
        {
            s[j] = (char)(1 + j % 255);
            f[j] = 'z';
        }
        s[len] = 0;
        memcpy(f+len, "%s", 3);
        pt_gb_protect(s); pt_gb_protect(f);
        DIFF(pt_fmt("guard length=%zu", len), f, s);
        pt_gb_reset(mark);
    }
}

M("deep: randomized binary strings with percent literals and embedded terminators")
{
    char s[513];
    for (unsigned i = 0; i < 512; ++i)
    {
        size_t len = pt_rand() % 512;
        for (size_t k = 0; k < len; ++k)
            s[k] = (char)(1 + pt_rand() % 255);
        s[len] = 0;
        if (len && (i & 1)) s[pt_rand() % len] = 0;
        DIFF(pt_fmt("seeded string case=%u len=%zu",i,len), "[%s]%%[%c]", s, (int)(i % 256));
    }
}

M("deep: seeded format permutations with correctly typed mixed arguments")
{
    char f[128];
    int object = 42;
    const char *sep[] = {"", ":", "%%", "\t", "\n", " %% "};
    for (unsigned i = 0; i < 1024; ++i)
    {
        unsigned u = pt_rand();
        int d = (int)(u & INT_MAX);
        if (i & 1) d = -d;
        const char *a = sep[pt_rand()%6], *b = sep[pt_rand()%6];
        switch (i % 4)
        {
            case 0:
                snprintf(f,sizeof(f),"%%d%s%%s%s%%X%%c%%p%%%%",a,b);
                DIFF(pt_fmt("mixed case=%u d=%d u=%u",i,d,u),f,d,"abc%%",u,(int)(u%256),(void *)&object);
                break;
            case 1:
                snprintf(f,sizeof(f),"%%p%s%%u%s%%c%%i%%s",a,b);
                DIFF(pt_fmt("mixed case=%u d=%d u=%u",i,d,u),f,(void *)&object,u,(int)(u%256),d,"");
                break;
            case 2:
                snprintf(f,sizeof(f),"%%s%s%%x%s%%d%%p%%u",a,b);
                DIFF(pt_fmt("mixed case=%u d=%d u=%u",i,d,u),f,"longer\ntext",u,d,(void *)0,u);
                break;
            default:
                snprintf(f,sizeof(f),"%%c%s%%X%s%%s%%i%%x",a,b);
                DIFF(pt_fmt("mixed case=%u d=%d u=%u",i,d,u),f,0,u,"%",d,u);
        }
    }
}

M("deep: 64 mixed variadic arguments, register/stack transitions")
{
    int o = 0;
#define GROUP "%d%c%s%p%u%x%X%i|"
#define ARGS(v) (v), (v), "str%", (void *)&o, (unsigned)(v), (unsigned)(v), (unsigned)(v), -(v)
    DIFF("64 typed arguments", GROUP GROUP GROUP GROUP GROUP GROUP GROUP GROUP,
        ARGS(1),ARGS(2),ARGS(3),ARGS(4),ARGS(5),ARGS(6),ARGS(7),ARGS(8));
#undef ARGS
#undef GROUP
}

M("deep: pointer offsets and distinct pointer objects")
{
    unsigned char data[512] = {0};
    for (unsigned i = 0; i < sizeof(data); ++i)
        DIFF(pt_fmt("object offset=%u", i), "%p/%p/%p", (void *)(data+i), (void *)data, (void *)0);
}

M("deep: pointer argument must never be dereferenced")
{
    /* One-past an allocated, guarded object is a valid pointer value. */
    char *data = pt_gb_alloc(64);
    DIFF("one-past guarded object", "%p", (void *)(data+64));
    pt_gb_protect(data);
    DIFF("read-only guarded object", "%p", (void *)data);
}

M("deep: repeated calls reset counters and parser state")
{
    for (unsigned i = 0; i < 500; ++i)
    {
        DIFF(pt_fmt("iteration=%u",i), "%u%%", i);
        DIFF("empty after output", "");
        DIFF("binary after empty", "%c", 0);
    }
}

M("deep: one MiB string and literal format [stress]")
{
    size_t len = 1u << 20;
    char *s = pt_gb_alloc(len+1);
    memset(s,'q',len); s[len]=0; pt_gb_protect(s);
    DIFF("one MiB %s", "%s", s);
    DIFF("one MiB literal format", s);
}

static void numeric_shard(unsigned part)
{
    for (unsigned k = part * 8192u; k < (part+1u)*8192u; ++k)
    {
        int d = (int)k - 32768;
        DIFF(pt_fmt("16-bit shard=%u value=%u signed=%d",part,k,d), "%d|%i|%u|%x|%X",d,d,k,k,k);
    }
}
#define SHARD(i) M("deep: exhaustive 16-bit numeric shard " #i " [stress]") { numeric_shard(i); }
SHARD(0) SHARD(1) SHARD(2) SHARD(3) SHARD(4) SHARD(5) SHARD(6) SHARD(7)
#undef SHARD

static void allocation_scenario(void)
{
    int object = 0;
    const char *f = "%s|%d|%u|%x|%p|%%";
    int n = snprintf(reference,CAP,f,"allocation",INT_MIN,UINT_MAX,255u,(void *)&object);
    CALLING("allocation-failure scenario: mixed valid conversions");
    int saved = capture_start();
    ARM();
    int actual = ft_printf(f,"allocation",INT_MIN,UINT_MAX,255u,(void *)&object);
    capture_end(saved);
    if (!pt_fired() || actual >= 0)
        compare(n,actual);
    else
    {
        size_t got;
        const unsigned char *data = pt_slurp(capture_fd,&got);
        EXPECT_TRUE(got <= (size_t)n, "no excessive output on allocation failure", "too many bytes", "%s",pt_sh->call);
        EXPECT_MEM(reference,data,got,"%s (partial output must be a prefix)",pt_sh->call);
    }
    /* Nested runner's stdout has been restored. Verify no persistent state
     * after a failed allocation once the injection counter is reset. */
    extern int pt_fail_at;
    pt_fail_at = 0;
    DIFF("recovery after allocation injection", "%d:%s",42,"ok");
}

TEST("ft_printf","printf","deep: allocation failure and recovery [stress]",T_CONV)
{
    pt_inject_sweep(allocation_scenario);
}

static void error_case(int mode)
{
    int saved = dup(STDOUT_FILENO), fd = -1, ends[2];
    EXPECT_TRUE(saved >= 0, "duplicate stdout", "dup failed", "write failure setup");
    fflush(stdout);
    if (mode == 0)
        close(STDOUT_FILENO);
    else if (mode == 1)
    {
        EXPECT_TRUE(pipe(ends)==0,"pipe created","pipe failed","write failure setup");
        close(ends[0]);
        fd=ends[1];
        EXPECT_TRUE(dup2(fd,STDOUT_FILENO)>=0,"redirected","dup2 failed","write failure setup");
        close(fd);
    }
    else
    {
        fd=open("/dev/full",O_WRONLY);
        EXPECT_TRUE(fd>=0 && dup2(fd,STDOUT_FILENO)>=0,"redirected","open failed","write failure setup");
        close(fd);
    }
    CALLING("write error mode=%d: mixed conversions",mode);
    ARM();
    int actual=ft_printf("%s:%d:%%","abc",42);
    DISARM();
    (void)fflush(stdout); clearerr(stdout);
    EXPECT_TRUE(dup2(saved,STDOUT_FILENO)>=0,"stdout restored","dup2 failed","write failure recovery");
    close(saved);
    EXPECT_TRUE(actual<0,"negative return",pt_fmt("%d",actual),"%s",pt_sh->call);
    DIFF("successful call after write error","%s:%d","ok",42);
}
M("deep: closed stdout and recovery") { error_case(0); }
M("deep: broken pipe and recovery") { error_case(1); }
M("deep: full device and recovery") { error_case(2); }

B("deep bonus: full signed flag/width/precision matrix")
{
    const char *flags[]={"","-","0","+"," ","+0"," 0","-0","-+","- ","+ "};
    int widths[]={0,1,2,5,12,32};
    int prec[]={-1,0,1,2,5,12};
    int values[]={0,1,-1,9,-9,10,-10,INT_MIN,INT_MAX};
    char f[64];
    for (size_t a=0;a<sizeof(flags)/sizeof(*flags);++a)
    for (size_t b=0;b<sizeof(widths)/sizeof(*widths);++b)
    for (size_t c=0;c<sizeof(prec)/sizeof(*prec);++c)
    {
        char width[16]="", precision[16]="";
        if(widths[b]) snprintf(width,sizeof(width),"%d",widths[b]);
        if(prec[c]>=0) snprintf(precision,sizeof(precision),".%d",prec[c]);
        snprintf(f,sizeof(f),"[%%%s%s%sd][%%%s%s%si]",flags[a],width,precision,flags[a],width,precision);
        for(size_t k=0;k<sizeof(values)/sizeof(*values);++k)
            DIFF(pt_fmt("signed value=%d",values[k]),f,values[k],values[k]);
    }
}

B("deep bonus: unsigned/hex flags, prefixes and precision matrix")
{
    const char *flags[]={"","-","0","-0","#","#0","#-","#-0"};
    int widths[]={0,1,4,10,16};
    int prec[]={-1,0,1,4,10};
    unsigned values[]={0,1,15,16,255,256,UINT_MAX};
    char f[96];
    for(size_t a=0;a<sizeof(flags)/sizeof(*flags);++a)
    for(size_t b=0;b<sizeof(widths)/sizeof(*widths);++b)
    for(size_t c=0;c<sizeof(prec)/sizeof(*prec);++c)
    {
        char width[16]="", precision[16]="";
        if(widths[b]) snprintf(width,sizeof(width),"%d",widths[b]);
        if(prec[c]>=0) snprintf(precision,sizeof(precision),".%d",prec[c]);
        snprintf(f,sizeof(f),"[%%%s%s%sx][%%%s%s%sX]",flags[a],width,precision,flags[a],width,precision);
        for(size_t k=0;k<sizeof(values)/sizeof(*values);++k)
            DIFF(pt_fmt("hex value=%u",values[k]),f,values[k],values[k]);
        if(a<4)
        {
            snprintf(f,sizeof(f),"[%%%s%s%su]",flags[a],width,precision);
            for(size_t k=0;k<sizeof(values)/sizeof(*values);++k)
                DIFF(pt_fmt("unsigned value=%u",values[k]),f,values[k]);
        }
    }
}

B("deep bonus: precision-limited strings without a terminating NUL")
{
    for(size_t n=1;n<=64;++n)
    {
        size_t mark=pt_gb_mark();
        char *s=pt_gb_alloc(n), f[64];
        memset(s,'x',n); pt_gb_protect(s);
        snprintf(f,sizeof(f),"[%%80.%zus][%%-80.%zus]",n,n);
        DIFF(pt_fmt("nonterminated string length=%zu",n),f,s,s);
        pt_gb_reset(mark);
    }
}

B("deep bonus: character and string field width matrix")
{
    char f[64];
    const char *strings[]={"","a","abcdef","\x80\xff","hello\t\n"};
    for(int width=1;width<=64;++width)
    {
        snprintf(f,sizeof(f),"[%%%dc][%%-%dc][%%%ds][%%-%ds]",width,width,width,width);
        for(size_t k=0;k<sizeof(strings)/sizeof(*strings);++k)
            DIFF(pt_fmt("width=%d string=%zu",width,k),f,0,255,strings[k],strings[k]);
    }
}
B("deep bonus: long widths and numeric precisions [stress]")
{
    DIFF("large width", "[%70000d][%-70000s]",INT_MIN,"x");
    DIFF("large precision", "[%.70000x][%#.70000X]",UINT_MAX,UINT_MAX);
    DIFF("large padding of NUL", "[%70000c]",0);
}
