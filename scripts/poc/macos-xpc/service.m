#import <Foundation/Foundation.h>
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/socket.h>
#include <unistd.h>
#import "ProbeProtocol.h"

@interface ProbeService : NSObject <ArpProbe, NSXPCListenerDelegate>
@end

// Apenas invocado com argumentos fixos pelo serviço experimental.
static NSDictionary *runFixtureGit(NSString *executable, NSArray<NSString *> *arguments) {
    NSTask *task = [NSTask new];
    task.executableURL = [NSURL fileURLWithPath:executable];
    task.arguments = arguments;
    task.environment = @{ @"PATH": @"/usr/bin:/bin", @"HOME": @"/nonexistent",
                          @"GIT_CONFIG_NOSYSTEM": @"1", @"GIT_TERMINAL_PROMPT": @"0" };
    NSPipe *output = [NSPipe pipe];
    task.standardOutput = output;
    // Fixtures são sintéticas: capturar também stderr para não ocultar o diagnóstico.
    task.standardError = output;
    NSError *error = nil;
    if (![task launchAndReturnError:&error]) {
        return @{ @"ok": @NO, @"reason": error.localizedDescription ?: @"launch failed" };
    }
    for (int tick = 0; tick < 100 && task.running; tick++) usleep(50000);
    if (task.running) {
        [task terminate];
        for (int tick = 0; tick < 20 && task.running; tick++) usleep(50000);
        return @{ @"ok": @NO, @"reason": task.running ? @"timeout; cleanup not confirmed" : @"timeout" };
    }
    int outputFD = output.fileHandleForReading.fileDescriptor;
    int flags = fcntl(outputFD, F_GETFL);
    if (flags < 0 || fcntl(outputFD, F_SETFL, flags | O_NONBLOCK) < 0) {
        return @{ @"ok": @NO, @"reason": @"cannot configure output" };
    }
    char outputBytes[4096];
    ssize_t outputSize = read(outputFD, outputBytes, sizeof(outputBytes));
    if (outputSize < 0) {
        return @{ @"ok": @NO, @"reason": @"cannot read output" };
    }
    NSData *data = [NSData dataWithBytes:outputBytes length:(NSUInteger)outputSize];
    NSString *text = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding] ?: @"";
    BOOL ok = task.terminationReason == NSTaskTerminationReasonExit && task.terminationStatus == 0;
    return @{ @"ok": @(ok), @"reason": text, @"status": @(task.terminationStatus) };
}

// Caminhos fixos do runner de teste, não são entradas nem política do ArP.
static NSString *fixtureBundledGit(void) {
    NSURL *directory = [[NSBundle mainBundle].executableURL URLByDeletingLastPathComponent];
    return [directory.path stringByAppendingPathComponent:@"ArpFixtureGit"];
}

static NSArray<NSString *> *fixtureGitCandidates(void) {
    return @[ fixtureBundledGit(), @"/usr/bin/git", @"/Library/Developer/CommandLineTools/usr/bin/git",
              @"/Applications/Xcode.app/Contents/Developer/usr/bin/git", @"/opt/homebrew/bin/git" ];
}

@implementation ProbeService
- (void)pingWithReply:(void (^)(NSString *))reply {
    reply(@"arp-xpc-probe-ok");
}

// Recebe somente dados da fixture criada pelo cliente experimental.
- (void)probeFile:(NSFileHandle *)file
     externalRead:(NSString *)readPath
    externalWrite:(NSString *)writePath
             port:(NSNumber *)port
            reply:(void (^)(NSDictionary *))reply {
    char buffer[8] = {0};
    ssize_t count = pread(file.fileDescriptor, buffer, sizeof(buffer), 0);
    BOOL received = count == 7 && memcmp(buffer, "fixture", 7) == 0;

    int readFD = open(readPath.fileSystemRepresentation, O_RDONLY | O_CLOEXEC);
    int readError = readFD < 0 ? errno : 0;
    if (readFD >= 0) close(readFD);

    int writeFD = open(writePath.fileSystemRepresentation, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
    int writeError = writeFD < 0 ? errno : 0;
    if (writeFD >= 0) {
        close(writeFD);
        unlink(writePath.fileSystemRepresentation);
    }

    int socketFD = socket(AF_INET, SOCK_STREAM, 0);
    int networkError = 0;
    if (socketFD < 0) {
        networkError = errno;
    } else {
        struct sockaddr_in address = {0};
        address.sin_len = sizeof(address);
        address.sin_family = AF_INET;
        address.sin_port = htons(port.unsignedShortValue);
        address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        if (connect(socketFD, (struct sockaddr *)&address, sizeof(address)) < 0) networkError = errno;
        close(socketFD);
    }
    reply(@{ @"received": @(received), @"readError": @(readError),
             @"writeError": @(writeError), @"networkError": @(networkError) });
}

- (void)probeGitVersionWithReply:(void (^)(NSDictionary *))reply {
    BOOL bundledOK = NO;
    NSMutableString *details = [NSMutableString string];
    for (NSString *candidate in fixtureGitCandidates()) {
        NSDictionary *result = runFixtureGit(candidate, @[ @"--version" ]);
        BOOL ok = [result[@"ok"] boolValue] && [result[@"reason"] containsString:@"git version "];
        if ([candidate isEqualToString:fixtureBundledGit()]) {
            bundledOK = ok && [result[@"reason"] containsString:@"git version 2.56.1"];
        }
        [details appendFormat:@"%@ ok=%d status=%@ detail=%@\n", candidate, ok,
         result[@"status"] ?: @"unavailable", result[@"reason"] ?: @"missing result"];
    }
    reply(@{ @"ok": @(bundledOK), @"reason": details });
}

// Copia apenas uma fixture limitada, recebida por descritor, ao espaço próprio.
- (void)probeGitBundle:(NSFileHandle *)bundle reply:(void (^)(NSDictionary *))reply {
    struct stat metadata;
    if (fstat(bundle.fileDescriptor, &metadata) != 0 || !S_ISREG(metadata.st_mode) ||
        metadata.st_size <= 0 || metadata.st_size > 2 * 1024 * 1024) {
        reply(@{ @"ok": @NO, @"reason": @"invalid bundle descriptor or size" });
        return;
    }
    NSMutableData *data = [NSMutableData dataWithLength:(NSUInteger)metadata.st_size];
    size_t offset = 0;
    while (offset < data.length) {
        ssize_t count = pread(bundle.fileDescriptor, (char *)data.mutableBytes + offset, data.length - offset, (off_t)offset);
        if (count <= 0) {
            reply(@{ @"ok": @NO, @"reason": @"bundle read failed" });
            return;
        }
        offset += (size_t)count;
    }
    char fixtureDir[PATH_MAX];
    int length = snprintf(fixtureDir, sizeof(fixtureDir), "%s/arp-git-fixture.XXXXXXXX",
                          NSTemporaryDirectory().fileSystemRepresentation);
    if (length < 0 || (size_t)length >= sizeof(fixtureDir) || !mkdtemp(fixtureDir)) {
        reply(@{ @"ok": @NO, @"reason": @"sandbox temporary directory failed" });
        return;
    }
    NSString *directory = [NSString stringWithUTF8String:fixtureDir];
    NSString *path = [directory stringByAppendingPathComponent:@"fixture.bundle"];
    NSMutableDictionary *answer;
    if (![data writeToFile:path options:NSDataWritingWithoutOverwriting error:nil]) {
        answer = [@{ @"ok": @NO, @"reason": @"cannot create bundle fixture" } mutableCopy];
    } else {
        BOOL bundledOK = NO;
        NSMutableString *details = [NSMutableString string];
        for (NSString *candidate in fixtureGitCandidates()) {
            NSDictionary *result = runFixtureGit(candidate, @[ @"bundle", @"list-heads", path ]);
            BOOL ok = [result[@"ok"] boolValue] && [result[@"reason"] containsString:@"refs/heads/main"];
            if ([candidate isEqualToString:fixtureBundledGit()]) bundledOK = ok;
            [details appendFormat:@"%@ ok=%d status=%@ detail=%@\n", candidate, ok,
             result[@"status"] ?: @"unavailable", result[@"reason"] ?: @"missing result"];
        }
        answer = [@{ @"ok": @(bundledOK), @"reason": details } mutableCopy];
    }
    NSError *cleanup = nil;
    if (![[NSFileManager defaultManager] removeItemAtPath:directory error:&cleanup]) {
        answer[@"ok"] = @NO;
        answer[@"reason"] = @"sandbox fixture cleanup failed";
    }
    reply(answer);
}

- (BOOL)listener:(NSXPCListener *)listener
    shouldAcceptNewConnection:(NSXPCConnection *)connection {
    (void)listener;
    connection.exportedInterface = [NSXPCInterface interfaceWithProtocol:@protocol(ArpProbe)];
    connection.exportedObject = self;
    [connection resume];
    return YES;
}
@end

int main(void) {
    @autoreleasepool {
        ProbeService *service = [ProbeService new];
        NSXPCListener *listener = [NSXPCListener serviceListener];
        listener.delegate = service;
        [listener resume];
        [[NSRunLoop currentRunLoop] run];
    }
    return 0;
}
