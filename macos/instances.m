#import <AppKit/AppKit.h>

static NSString * const ShowWindow = @"dev.picon.kuromaku.show-window";
extern void cuefloat_focus_requested(void);

void cuefloat_listen_for_reopen(void) {
    NSString *pid = [NSString stringWithFormat:@"%d", NSProcessInfo.processInfo.processIdentifier];
    [NSDistributedNotificationCenter.defaultCenter addObserverForName:ShowWindow
        object:pid queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *__unused note) {
            cuefloat_focus_requested();
        }];
}

void cuefloat_activate_pid(int target) {
    @autoreleasepool {
        NSRunningApplication *app = [NSRunningApplication runningApplicationWithProcessIdentifier:target];
            [app unhide];
            [app activateWithOptions:0];
            NSString *pid = [NSString stringWithFormat:@"%d", target];
            [NSDistributedNotificationCenter.defaultCenter postNotificationName:ShowWindow object:pid
                userInfo:nil deliverImmediately:YES];
    }
}

bool cuefloat_activate_existing(void) {
    @autoreleasepool {
        NSRunningApplication *selfApp = NSRunningApplication.currentApplication;
        for (NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications) {
            if (app.processIdentifier == selfApp.processIdentifier || app.terminated || !app.finishedLaunching) continue;
            if (![app.bundleIdentifier isEqualToString:selfApp.bundleIdentifier] &&
                ![app.executableURL isEqual:selfApp.executableURL]) continue;
            cuefloat_activate_pid(app.processIdentifier);
            return true;
        }
        return false;
    }
}
