#import <AppKit/AppKit.h>

extern void cuefloat_open_settings(void);

static NSString *productName(void) {
    NSBundle *bundle = NSBundle.mainBundle;
    return [bundle objectForInfoDictionaryKey:@"CFBundleDisplayName"]
        ?: [bundle objectForInfoDictionaryKey:@"CFBundleName"] ?: @"CueFloat";
}

@interface CueFloatMenuTarget : NSObject
@end
@implementation CueFloatMenuTarget
- (void)openAbout:(id)sender {
    NSString *landing = @"https://picon.dev/cuefloat/";
    NSMutableParagraphStyle *style = [[NSMutableParagraphStyle alloc] init];
    style.alignment = NSTextAlignmentCenter;
    NSString *name = productName();
    NSString *attribution = [name isEqualToString:@"CueFloat"]
        ? @"Developed by DevPicon\nReleased Dec 11, 2026\n\n@DevPicon"
        : @"Based on CueFloat by devpicon";
    NSString *text = [NSString stringWithFormat:@"%@\n%@", attribution, landing];
    NSMutableAttributedString *credits = [[NSMutableAttributedString alloc]
        initWithString:text attributes:@{
            NSParagraphStyleAttributeName: style,
            NSFontAttributeName: [NSFont systemFontOfSize:NSFont.smallSystemFontSize],
            NSForegroundColorAttributeName: NSColor.labelColor
        }];
    [credits addAttribute:NSLinkAttributeName value:[NSURL URLWithString:landing]
                    range:[text rangeOfString:landing]];
    [NSApp orderFrontStandardAboutPanelWithOptions:@{
        NSAboutPanelOptionApplicationName: name,
        NSAboutPanelOptionCredits: credits
    }];
}
- (void)openSettings:(id)sender { cuefloat_open_settings(); }
@end

void cuefloat_set_menu_titles(const char *title, const char *aboutTitle) {
    static CueFloatMenuTarget *target;
    static NSMenuItem *settings;
    static NSMenuItem *about;
    NSMenu *menu = NSApp.mainMenu.itemArray.firstObject.submenu;
    if (!menu) return;
    if (!settings) {
        target = [CueFloatMenuTarget new];
        NSInteger index = [menu indexOfItemWithTarget:nil andAction:@selector(orderFrontStandardAboutPanel:)];
        if (index == -1) {
            about = [[NSMenuItem alloc] initWithTitle:@"" action:@selector(openAbout:) keyEquivalent:@""];
            [menu insertItem:about atIndex:0];
        } else {
            about = [menu itemAtIndex:index];
            about.action = @selector(openAbout:);
        }
        about.target = target;
        settings = [[NSMenuItem alloc] initWithTitle:@"" action:@selector(openSettings:) keyEquivalent:@","];
        settings.target = target;
        [menu insertItem:settings atIndex:[menu indexOfItem:about] + 1];
    }
    about.title = [[NSString stringWithUTF8String:aboutTitle]
        stringByReplacingOccurrencesOfString:@"CueFloat" withString:productName()];
    settings.title = [NSString stringWithFormat:@"%s…", title];
}
