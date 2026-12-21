#import <Foundation/Foundation.h>
#import "ProbeProtocol.h"

@interface ProbeService : NSObject <ArpProbe, NSXPCListenerDelegate>
@end

@implementation ProbeService
- (void)pingWithReply:(void (^)(NSString *))reply {
    reply(@"arp-xpc-probe-ok");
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
