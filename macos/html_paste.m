#import <AppKit/AppKit.h>

extern bool cuefloat_editor_has_focus(void);
extern bool cuefloat_paste_html(const char *html);

void cuefloat_install_html_paste(void *viewPtr) {
    __weak NSView *view = (__bridge NSView *)viewPtr;
    [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown handler:^NSEvent *(NSEvent *event) {
        NSEventModifierFlags shortcuts = NSEventModifierFlagCommand | NSEventModifierFlagControl |
            NSEventModifierFlagShift | NSEventModifierFlagOption;
        if (event.window != view.window || (event.modifierFlags & shortcuts) != NSEventModifierFlagCommand ||
            ![event.charactersIgnoringModifiers.lowercaseString isEqualToString:@"v"] ||
            !cuefloat_editor_has_focus()) return event;

        NSString *html = [NSPasteboard.generalPasteboard stringForType:NSPasteboardTypeHTML];
        const char *bytes = html.UTF8String;
        return bytes && cuefloat_paste_html(bytes) ? nil : event;
    }];
}
