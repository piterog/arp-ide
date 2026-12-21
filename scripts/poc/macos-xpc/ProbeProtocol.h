#import <Foundation/Foundation.h>

// Contrato fixo do experimento. Não é interface do aplicativo.
@protocol ArpProbe
- (void)pingWithReply:(void (^)(NSString *))reply;
@end
