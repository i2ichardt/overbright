/* wine_exit_note.c: preloaded (LD_PRELOAD) into the Wine runs of scripts/checks/wine_smoke.sh.
 *
 * A Windows program under Wine ends by closing its connection to the wineserver and then calling the C
 * library's exit(), which runs the Unix libraries' exit handlers (the Vulkan driver's among them). Once the
 * connection is closed the wineserver counts the program as ended and, if its Unix process is still there about
 * half a second later, sends it SIGKILL (server/process.c, process_sigkill). On a busy machine the exit handlers
 * can take that long, so a program that finished its work shows up with rc 137 although it exited with 0.
 *
 * This file changes nothing of that: exit() first writes the status it was given to
 * $OB_WINE_EXIT_NOTE/<pid> ("status=<n> exe=<program name>"; the file is made at the process's start), then
 * carries on as before. wine_smoke.sh reads the note when a run ends with rc 137: a program that reached exit()
 * has one, one killed before has none.
 *
 * Built by wine_smoke.sh into its output folder with the system's C compiler (cc -shared -fPIC). */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

/* The note file is made when the process starts: making a file can wait on a busy disk, and at exit the
 * program is already inside Wine's half second. exit() then only fills it in (one write). A note that stays
 * empty (a program killed before exit, or one that never calls it) says nothing. */
static int note_fd = -1;

__attribute__((constructor)) static void note_open(void)
{
    const char *dir = getenv("OB_WINE_EXIT_NOTE");
    if (!dir || !*dir) return;
    char path[4096];
    snprintf(path, sizeof path, "%s/%d", dir, (int)getpid());
    note_fd = open(path, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
}

void exit(int status)
{
    if (note_fd >= 0) {
        char cmd[4096], line[600];
        const char *name = "?";
        int fd = open("/proc/self/cmdline", O_RDONLY | O_CLOEXEC);
        if (fd >= 0) {
            ssize_t n = read(fd, cmd, sizeof cmd - 1);
            close(fd);
            if (n > 0) {
                cmd[n] = 0; /* the first argument: the program as it was started (a Unix or a Windows path) */
                name = cmd;
                for (const char *p = cmd; *p; p++)
                    if (*p == '/' || *p == '\\') name = p + 1;
            }
        }
        int len = snprintf(line, sizeof line, "status=%d exe=%.400s\n", status & 0xff, name);
        if (pwrite(note_fd, line, (size_t)len, 0) < 0) { /* nothing to do: the note is only a hint */ }
    }
    void (*real_exit)(int) = (void (*)(int))dlsym(RTLD_NEXT, "exit");
    if (real_exit) real_exit(status);
    _exit(status);
}
