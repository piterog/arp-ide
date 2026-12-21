#import <Foundation/Foundation.h>

// Contrato fixo do experimento. Não é interface do aplicativo.
@protocol ArpProbe
- (void)pingWithReply:(void (^)(NSString *))reply;
- (void)probeFile:(NSFileHandle *)file
     externalRead:(NSString *)readPath
    externalWrite:(NSString *)writePath
             port:(NSNumber *)port
            reply:(void (^)(NSDictionary *))reply;
- (void)probeGitVersionWithReply:(void (^)(NSDictionary *))reply;
- (void)probeGitBundle:(NSFileHandle *)bundle reply:(void (^)(NSDictionary *))reply;
@end
