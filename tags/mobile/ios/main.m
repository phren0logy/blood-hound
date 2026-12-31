// The smallest app around Blood's stock controller. Testing only: it browses an
// invented catalogue copied from the app bundle into this app's own container.
#import "BloodViewController.h"

@interface FibrilTrial : UIResponder <UIApplicationDelegate, UIWindowSceneDelegate>
@property(nonatomic) UIWindow *window;
@end

@implementation FibrilTrial
// iOS 27 refuses to launch an app that does not create its window in a scene.
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session options:(UISceneConnectionOptions *)options {
    NSFileManager *files = NSFileManager.defaultManager;
    NSError *error = nil;
    NSURL *support = [files URLForDirectory:NSApplicationSupportDirectory inDomain:NSUserDomainMask appropriateForURL:nil create:YES error:&error];
    NSURL *lab = [support URLByAppendingPathComponent:@"FibrilLab"];
    NSURL *sample = [NSBundle.mainBundle URLForResource:@"FibrilLab" withExtension:nil];
    if (!support || (![files fileExistsAtPath:lab.path] && (!sample || ![files copyItemAtURL:sample toURL:lab error:&error]))) {
        NSLog(@"Cannot prepare the trial catalogue: %@", error);
        return;
    }
    // On a phone the container sits behind the /var link. Fibril refuses links.
    char *real = realpath(lab.fileSystemRepresentation, NULL);
    if (!real) { NSLog(@"Cannot resolve the trial catalogue"); return; }
    setenv("FIBRIL_TRIAL_DIR", real, 1);
    free(real);
    self.window = [[UIWindow alloc] initWithWindowScene:(UIWindowScene *)scene];
    self.window.rootViewController = [[BloodViewController alloc] initWithSnapshotURL:[support URLByAppendingPathComponent:@"layouts"]];
    [self.window makeKeyAndVisible];
}
@end

int main(int argc, char **argv) {
    @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass(FibrilTrial.class)); }
}
