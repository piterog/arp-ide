#import <Foundation/Foundation.h>
#import <dispatch/dispatch.h>
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>
#import "ProbeProtocol.h"

static BOOL permissionDenied(NSNumber *value) {
    return value.intValue == EACCES || value.intValue == EPERM;
}

static int probeContainment(id<ArpProbe> service) {
    char fixtureDir[PATH_MAX];
    int size = snprintf(fixtureDir, sizeof(fixtureDir), "%s/arp-xpc-fixture.XXXXXXXX",
                        NSTemporaryDirectory().fileSystemRepresentation);
    if (size < 0 || (size_t)size >= sizeof(fixtureDir) || !mkdtemp(fixtureDir)) {
        perror("fixture directory");
        return 1;
    }
    NSString *directory = [NSString stringWithUTF8String:fixtureDir];
    NSString *fixturePath = [directory stringByAppendingPathComponent:@"fixture"];
    NSString *sentinelPath = [directory stringByAppendingPathComponent:@"sentinel"];
    NSString *writePath = [directory stringByAppendingPathComponent:@"unwanted"];
    int fileFD = -1, serverFD = -1, outcome = 1;
    @try {
        if (![[NSData dataWithBytes:"fixture" length:7] writeToFile:fixturePath atomically:NO] ||
            ![[NSData dataWithBytes:"sentinel" length:8] writeToFile:sentinelPath atomically:NO]) {
            fprintf(stderr, "could not create fixtures\n");
            return 1;
        }
        fileFD = open(fixturePath.fileSystemRepresentation, O_RDONLY | O_CLOEXEC);
        serverFD = socket(AF_INET, SOCK_STREAM, 0);
        if (fileFD < 0 || serverFD < 0) {
            perror("fixture descriptor or socket");
            return 1;
        }
        struct sockaddr_in address = {0};
        address.sin_len = sizeof(address);
        address.sin_family = AF_INET;
        address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        if (bind(serverFD, (struct sockaddr *)&address, sizeof(address)) < 0 || listen(serverFD, 1) < 0) {
            perror("fixture server");
            return 1;
        }
        socklen_t addressSize = sizeof(address);
        if (getsockname(serverFD, (struct sockaddr *)&address, &addressSize) < 0) {
            perror("fixture server address");
            return 1;
        }
        NSFileHandle *handle = [[NSFileHandle alloc] initWithFileDescriptor:fileFD closeOnDealloc:NO];
        dispatch_semaphore_t done = dispatch_semaphore_create(0);
        __block NSDictionary *result = nil;
        [service probeFile:handle externalRead:sentinelPath externalWrite:writePath
                      port:@(ntohs(address.sin_port)) reply:^(NSDictionary *value) {
            result = value;
            dispatch_semaphore_signal(done);
        }];
        if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 15 * NSEC_PER_SEC)) != 0) {
            fprintf(stderr, "containment probe: timeout\n");
            return 1;
        }
        printf("received=%d read_errno=%d write_errno=%d network_errno=%d\n",
               [result[@"received"] boolValue], [result[@"readError"] intValue],
               [result[@"writeError"] intValue], [result[@"networkError"] intValue]);
        if ([result[@"received"] boolValue] && permissionDenied(result[@"readError"]) &&
            permissionDenied(result[@"writeError"]) && permissionDenied(result[@"networkError"])) {
            puts("XPC probe: fixture descriptor read; path and network operations denied");
            outcome = 0;
        } else {
            fprintf(stderr, "containment probe: unexpected or inconclusive result\n");
        }
    } @finally {
        if (fileFD >= 0) close(fileFD);
        if (serverFD >= 0) close(serverFD);
        NSError *cleanupError = nil;
        if (![[NSFileManager defaultManager] removeItemAtPath:directory error:&cleanupError]) {
            fprintf(stderr, "fixture cleanup failed: %s\n", cleanupError.localizedDescription.UTF8String);
            outcome = 1;
        }
    }
    return outcome;
}

static int probeGitVersion(id<ArpProbe> service) {
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block NSDictionary *result = nil;
    [service probeGitVersionWithReply:^(NSDictionary *value) {
        result = value;
        dispatch_semaphore_signal(done);
    }];
    if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 40 * NSEC_PER_SEC)) != 0) {
        fprintf(stderr, "sandboxed Git version probe: timeout\n");
        return 1;
    }
    NSString *reason = [result[@"reason"] isKindOfClass:[NSString class]] ? result[@"reason"] : @"missing result";
    printf("sandboxed Git version probe: ok=%d status=%d detail=%s\n",
           [result[@"ok"] boolValue], [result[@"status"] intValue], reason.UTF8String);
    return [result[@"ok"] boolValue] ? 0 : 1;
}

static int expectBundleRejected(id<ArpProbe> service, int fd, const char *label) {
    NSFileHandle *handle = [[NSFileHandle alloc] initWithFileDescriptor:fd closeOnDealloc:NO];
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block NSDictionary *result = nil;
    [service probeGitBundle:handle reply:^(NSDictionary *value) {
        result = value;
        dispatch_semaphore_signal(done);
    }];
    if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 15 * NSEC_PER_SEC)) != 0) {
        fprintf(stderr, "%s bundle rejection: timeout\n", label);
        return 1;
    }
    BOOL rejected = ![result[@"ok"] boolValue] &&
        [result[@"reason"] isEqualToString:@"invalid bundle descriptor or size"];
    printf("%s bundle rejected: %s\n", label, rejected ? "yes" : "no");
    return rejected ? 0 : 1;
}

static int probeInvalidBundles(id<ArpProbe> service) {
    int pipeFD[2];
    if (pipe(pipeFD)) { perror("fixture pipe"); return 1; }
    int pipeResult = expectBundleRejected(service, pipeFD[0], "pipe");
    int closeRead = close(pipeFD[0]);
    int closeWrite = close(pipeFD[1]);
    if (closeRead || closeWrite) {
        perror("fixture pipe close");
        return 1;
    }

    char fixturePath[PATH_MAX];
    int length = snprintf(fixturePath, sizeof(fixturePath), "%s/arp-oversized.XXXXXXXX",
                          NSTemporaryDirectory().fileSystemRepresentation);
    if (length < 0 || (size_t)length >= sizeof(fixturePath)) {
        fprintf(stderr, "oversized fixture path too long\n");
        return 1;
    }
    int fd = mkstemp(fixturePath);
    if (fd < 0) { perror("oversized fixture"); return 1; }
    int result = 1;
    if (ftruncate(fd, 2 * 1024 * 1024 + 1) == 0) {
        result = expectBundleRejected(service, fd, "oversized");
    } else {
        perror("oversized fixture resize");
    }
    if (close(fd)) { perror("oversized fixture close"); result = 1; }
    if (unlink(fixturePath)) { perror("oversized fixture cleanup"); result = 1; }
    return pipeResult || result ? 1 : 0;
}

static int probeGitBundle(id<ArpProbe> service) {
    const char *path = getenv("ARP_XPC_BUNDLE");
    if (!path || !*path) {
        fprintf(stderr, "Git bundle probe: fixture missing\n");
        return 1;
    }
    int bundleFD = open(path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
    if (bundleFD < 0) {
        perror("Git bundle fixture");
        return 1;
    }
    NSFileHandle *handle = [[NSFileHandle alloc] initWithFileDescriptor:bundleFD closeOnDealloc:NO];
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block NSDictionary *result = nil;
    [service probeGitBundle:handle reply:^(NSDictionary *value) {
        result = value;
        dispatch_semaphore_signal(done);
    }];
    long timeout = dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 40 * NSEC_PER_SEC));
    close(bundleFD);
    if (timeout != 0) {
        fprintf(stderr, "Git bundle probe: timeout\n");
        return 1;
    }
    NSString *reason = [result[@"reason"] isKindOfClass:[NSString class]] ? result[@"reason"] : @"missing result";
    printf("sandboxed Git bundle probe: ok=%d status=%d detail=%s\n",
           [result[@"ok"] boolValue], [result[@"status"] intValue], reason.UTF8String);
    return [result[@"ok"] boolValue] ? 0 : 1;
}

int main(void) {
    @autoreleasepool {
        NSXPCConnection *connection = [[NSXPCConnection alloc]
            initWithServiceName:@"local.arp.xpcprobe.service"];
        connection.remoteObjectInterface = [NSXPCInterface interfaceWithProtocol:@protocol(ArpProbe)];
        [connection resume];

        dispatch_semaphore_t done = dispatch_semaphore_create(0);
        __block NSString *response = nil;
        __block NSError *failure = nil;
        id<ArpProbe> service = [connection remoteObjectProxyWithErrorHandler:^(NSError *error) {
            failure = error;
            dispatch_semaphore_signal(done);
        }];
        [service pingWithReply:^(NSString *value) {
            response = value;
            dispatch_semaphore_signal(done);
        }];

        long result = dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 15 * NSEC_PER_SEC));
        if (result != 0) {
            fprintf(stderr, "XPC probe: timeout\n");
            [connection invalidate];
            return 1;
        }
        if (failure || ![response isEqualToString:@"arp-xpc-probe-ok"]) {
            fprintf(stderr, "XPC probe failed: %s\n", failure ? failure.localizedDescription.UTF8String : "unexpected response");
            [connection invalidate];
            return 1;
        }
        puts("XPC probe: fixed reply received");
        int outcome = probeContainment(service);
        int invalidBundleOutcome = probeInvalidBundles(service);
        int gitVersionOutcome = probeGitVersion(service);
        int gitBundleOutcome = probeGitBundle(service);
        [connection invalidate];
        return outcome || invalidBundleOutcome || gitVersionOutcome || gitBundleOutcome ? 1 : 0;
    }
}
