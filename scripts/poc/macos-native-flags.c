/* Prova isolada em fixture temporária; não é implementação do ArP. */
#define _DARWIN_C_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>

#if defined(__APPLE__) && defined(O_RESOLVE_BENEATH) && defined(O_NOFOLLOW_ANY)

static int path_for(char *out, size_t capacity, const char *root, const char *suffix) {
    int n = snprintf(out, capacity, "%s/%s", root, suffix);
    return n >= 0 && (size_t)n < capacity ? 0 : -1;
}

static int remove_fixture(const char *path, int directory) {
    int status = directory ? rmdir(path) : unlink(path);
    if (status == 0 || errno == ENOENT) return 0;
    perror("fixture cleanup");
    return -1;
}

int main(void) {
    const char *tmp = getenv("TMPDIR");
    if (!tmp || !*tmp) tmp = "/tmp";
    char base[PATH_MAX], root[PATH_MAX], outside[PATH_MAX], nested[PATH_MAX];
    char original[PATH_MAX], moved[PATH_MAX], moved_file[PATH_MAX], secret[PATH_MAX];
    char link_path[PATH_MAX], dir_link[PATH_MAX], hard_path[PATH_MAX], added_link[PATH_MAX];
    int n = snprintf(base, sizeof(base), "%s/arp-native-flags.XXXXXXXX", tmp);
    if (n < 0 || (size_t)n >= sizeof(base) || !mkdtemp(base)) {
        perror("mkdtemp");
        return 1;
    }
    if (path_for(root, sizeof(root), base, "root") ||
        path_for(outside, sizeof(outside), base, "outside") ||
        path_for(nested, sizeof(nested), root, "nested") ||
        path_for(original, sizeof(original), nested, "file") ||
        path_for(moved, sizeof(moved), outside, "moved") ||
        path_for(moved_file, sizeof(moved_file), moved, "file") ||
        path_for(secret, sizeof(secret), outside, "secret") ||
        path_for(link_path, sizeof(link_path), root, "link") ||
        path_for(dir_link, sizeof(dir_link), root, "dirlink") ||
        path_for(hard_path, sizeof(hard_path), root, "hard") ||
        path_for(added_link, sizeof(added_link), outside, "added-link")) {
        fprintf(stderr, "fixture path too long\n");
        if (rmdir(base)) perror("fixture cleanup");
        return 1;
    }

    int root_fd = -1, file_fd = -1, result = 1;
    int flags = O_RDONLY | O_CLOEXEC | O_NOFOLLOW_ANY | O_RESOLVE_BENEATH;
#ifdef O_UNIQUE
    int unique_flag = O_UNIQUE, unique_available = 1;
#else
    int unique_flag = 0, unique_available = 0;
    printf("INCONCLUSIVE: O_UNIQUE unavailable in SDK; remaining flags will still be tested.\n");
#endif
    if (mkdir(root, 0700) || mkdir(outside, 0700) || mkdir(nested, 0700)) goto cleanup;
    int initial = open(original, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
    if (initial < 0) goto cleanup;
    if (write(initial, "fixture", 7) != 7) { close(initial); goto cleanup; }
    if (close(initial)) goto cleanup;
    int sentinel = open(secret, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
    if (sentinel < 0) goto cleanup;
    if (write(sentinel, "outside", 7) != 7) { close(sentinel); goto cleanup; }
    if (close(sentinel)) goto cleanup;
    if (symlink("../outside/secret", link_path)) goto cleanup;
    if (symlink("../outside", dir_link)) goto cleanup;
    root_fd = open(root, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (root_fd < 0) goto cleanup;

    file_fd = openat(root_fd, "nested/file", flags | unique_flag);
    if (file_fd < 0) { perror("native flags: regular open"); goto cleanup; }
    close(file_fd); file_fd = -1;
    int forbidden = openat(root_fd, "link", flags);
    if (forbidden >= 0) { close(forbidden); fprintf(stderr, "symlink was followed\n"); goto cleanup; }
    forbidden = openat(root_fd, "dirlink/secret", flags);
    if (forbidden >= 0) { close(forbidden); fprintf(stderr, "intermediate symlink was followed\n"); goto cleanup; }
    forbidden = openat(root_fd, "../outside/secret", flags);
    if (forbidden >= 0) { close(forbidden); fprintf(stderr, "path escaped root\n"); goto cleanup; }
    if (link(original, hard_path)) goto cleanup;
    if (unique_available) {
        forbidden = openat(root_fd, "nested/file", flags | unique_flag);
        if (forbidden >= 0) { close(forbidden); fprintf(stderr, "existing hardlink accepted\n"); goto cleanup; }
    }
    if (unlink(hard_path)) goto cleanup;

    file_fd = openat(root_fd, "nested/file", flags | unique_flag);
    if (file_fd < 0) { perror("native flags: unique open"); goto cleanup; }
    errno = 0;
    int linked = link(original, added_link);
    printf("hardlink after %s open: %s (errno=%d)\n", unique_available ? "O_UNIQUE" : "regular",
           linked == 0 ? "allowed" : "rejected", linked == 0 ? 0 : errno);
    if (rename(nested, moved)) goto cleanup;
    char buffer[8] = {0};
    if (read(file_fd, buffer, sizeof(buffer)) != 7 || memcmp(buffer, "fixture", 7)) {
        fprintf(stderr, "opened file not readable after move\n");
        goto cleanup;
    }
    printf("Native open checks passed; opened descriptor survived parent move.\n");
    printf("Mount boundaries, writes, ACL and general concurrency remain untested.\n");
    result = unique_available ? 0 : 77;

cleanup:
    if (result == 1) perror("native flags probe");
    if (file_fd >= 0 && close(file_fd)) { perror("file close"); result = 1; }
    if (root_fd >= 0 && close(root_fd)) { perror("root close"); result = 1; }
    if (remove_fixture(added_link, 0)) result = 1;
    if (remove_fixture(hard_path, 0)) result = 1;
    if (remove_fixture(link_path, 0)) result = 1;
    if (remove_fixture(dir_link, 0)) result = 1;
    if (remove_fixture(secret, 0)) result = 1;
    if (remove_fixture(original, 0)) result = 1;
    if (remove_fixture(moved_file, 0)) result = 1;
    if (remove_fixture(nested, 1)) result = 1;
    if (remove_fixture(moved, 1)) result = 1;
    if (remove_fixture(root, 1)) result = 1;
    if (remove_fixture(outside, 1)) result = 1;
    if (remove_fixture(base, 1)) result = 1;
    return result;
}

#else

int main(void) {
    fprintf(stderr, "INCONCLUSIVE: native Darwin flags unavailable in this SDK/platform.\n");
    return 77;
}

#endif
