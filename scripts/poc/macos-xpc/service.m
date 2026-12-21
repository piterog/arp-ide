#import <Foundation/Foundation.h>
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>
#import "ProbeProtocol.h"

@interface ProbeService : NSObject <ArpProbe, NSXPCListenerDelegate>
@end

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
        if (connect(socketFD, (struct sockaddr *)&address, sizeof(address)) < 0) {
            networkError = errno;
        }
        close(socketFD);
    }
    reply(@{ @"received": @(received), @"readError": @(readError),
             @"writeError": @(writeError), @"networkError": @(networkError) });
}

// Apenas um comando fixo de versão, sem caminhos ou argumentos do cliente.
- (void)probeGitVersionWithReply:(void (^)(NSDictionary *))reply {
    NSTask *task = [NSTask new];
    task.executableURL = [NSURL fileURLWithPath:@"/usr/bin/git"];
    task.arguments = @[ @"--version" ];
    task.environment = @{ @"PATH": @"/usr/bin:/bin", @"HOME": @"/nonexistent",
                          @"GIT_CONFIG_NOSYSTEM": @"1", @"GIT_TERMINAL_PROMPT": @"0" };
    NSPipe *output = [NSPipe pipe];
    task.standardOutput = output;
    task.standardError = [NSFileHandle fileHandleWithNullDevice];
    NSError *error = nil;
    if (![task launchAndReturnError:&error]) {
        reply(@{ @"ok": @NO, @"reason": error.localizedDescription ?: @"launch failed" });
        return;
    }
    for (int tick = 0; tick < 100 && task.running; tick++) usleep(50000);
    if (task.running) {
        [task terminate];
        for (int tick = 0; tick < 20 && task.running; tick++) usleep(50000);
        reply(@{ @"ok": @NO, @"reason": task.running ? @"timeout; cleanup not confirmed" : @"timeout" });
        return;
    }
    int outputFD = output.fileHandleForReading.fileDescriptor;
    int flags = fcntl(outputFD, F_GETFL);
    if (flags < 0 || fcntl(outputFD, F_SETFL, flags | O_NONBLOCK) < 0) {
        reply(@{ @"ok": @NO, @"reason": @"cannot configure output" });
        return;
    }
    char outputBytes[256];
    ssize_t outputSize = read(outputFD, outputBytes, sizeof(outputBytes));
    if (outputSize < 0) {
        reply(@{ @"ok": @NO, @"reason": @"cannot read output" });
        return;
    }
    NSData *data = [NSData dataWithBytes:outputBytes length:(NSUInteger)outputSize];
    NSString *version = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding] ?: @"";
    BOOL ok = task.terminationReason == NSTaskTerminationReasonExit && task.terminationStatus == 0 &&
              [version hasPrefix:@"git version "];
    reply(@{ @"ok": @(ok), @"reason": version, @"status": @(task.terminationStatus) });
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
