/* Offline native fixture. No shell, plugins, sockets or provider accounts. */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "control.h"
#ifndef PROVIDER
#error provider required
#endif
static int marker(const char *suffix) {
    char path[4096];
    if (snprintf(path, sizeof path, "%s/%s-%s", CONTROL_ROOT, PROVIDER, suffix) >= (int)sizeof path) return 0;
    int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC | O_NOFOLLOW, 0600);
    if (fd < 0) return 0;
    char text[64]; int n = snprintf(text, sizeof text, "%ld\n", (long)getpid());
    int ok = write(fd, text, (size_t)n) == n;
    return close(fd) == 0 && ok;
}
int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "--version") == 0) {
        if (!marker("version")) return 21;
#ifdef CLAUDE
        puts("1.2.3 (Claude Code)");
#else
        puts("codex-cli 1.2.3");
#endif
        return 0;
    }
#ifndef CLAUDE
    const char *output = NULL;
    for (int i = 1; i + 1 < argc; ++i) if (strcmp(argv[i], "-o") == 0) output = argv[i+1];
#endif
    char buf[4096]; size_t total = 0, n;
    while ((n = fread(buf, 1, sizeof buf, stdin)) > 0) {
        total += n; if (total > 1024 * 1024) return 22;
    }
    if (ferror(stdin) || total == 0 || !marker("started")) return 23;
    char pause[4096];
    if (snprintf(pause, sizeof pause, "%s/%s-pause", CONTROL_ROOT, PROVIDER) >= (int)sizeof pause) return 24;
    while (access(pause, F_OK) == 0) usleep(10000);
    if (errno != ENOENT) return 25;
#ifdef CLAUDE
    puts("{\"type\":\"result\",\"is_error\":false,\"structured_output\":{\"summary\":\"demo: Sugestão sintética\",\"body\":\"Resultado offline da fixture US5.\"}}");
#else
    if (!output) return 26;
    int fd = open(output, O_WRONLY | O_CREAT | O_TRUNC | O_NOFOLLOW, 0600);
    if (fd < 0) return 27;
    const char answer[] = "{\"summary\":\"demo: Sugestão sintética\",\"body\":\"Resultado offline da fixture US5.\"}";
    if (write(fd, answer, sizeof answer - 1) != (ssize_t)(sizeof answer - 1) || close(fd) != 0) return 28;
#endif
    return marker("completed") ? 0 : 29;
}
