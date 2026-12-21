#import <Foundation/Foundation.h>
#import <dispatch/dispatch.h>
#include <stdio.h>
#import "ProbeProtocol.h"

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
        [connection invalidate];
    }
    return 0;
}
