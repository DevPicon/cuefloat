#import <AppKit/AppKit.h>

// AppKit keeps dispatching a drag to the view that received the mouse-down,
// including while the pointer is outside the resizing window.
@interface CueFloatResizeGrip : NSView
@property NSRect initialFrame;
@property NSPoint initialPointer;
@end

@implementation CueFloatResizeGrip
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }

- (void)mouseDown:(NSEvent *)event {
    self.initialFrame = self.window.frame;
    self.initialPointer = [self.window convertPointToScreen:event.locationInWindow];
}

- (void)mouseDragged:(NSEvent *)event {
    NSWindow *window = self.window;
    NSPoint pointer = [window convertPointToScreen:event.locationInWindow];
    NSRect frame = self.initialFrame;
    NSSize minimum = [window frameRectForContentRect:(NSRect){NSZeroPoint, window.contentMinSize}].size;
    frame.size.width = MAX(minimum.width, NSWidth(frame) + pointer.x - self.initialPointer.x);
    frame.size.height = MAX(minimum.height, NSHeight(frame) + self.initialPointer.y - pointer.y);
    frame.origin.y = NSMaxY(self.initialFrame) - frame.size.height;
    [window setFrame:frame display:YES animate:NO];
}

- (void)drawRect:(NSRect)dirty {
    [[NSColor lightGrayColor] setStroke];
    NSBezierPath *path = [NSBezierPath bezierPath];
    path.lineWidth = 2;
    for (NSInteger inset = 5; inset <= 11; inset += 6) {
        [path moveToPoint:NSMakePoint(NSWidth(self.bounds) - inset - 1, 1)];
        [path lineToPoint:NSMakePoint(NSWidth(self.bounds) - 1, inset + 1)];
    }
    [path stroke];
}
@end

static __weak CueFloatResizeGrip *installedGrip;

void cuefloat_install_grip(void *viewPtr) {
    NSView *parent = (__bridge NSView *)viewPtr;
    CueFloatResizeGrip *grip = [[CueFloatResizeGrip alloc] initWithFrame:NSZeroRect];
    grip.translatesAutoresizingMaskIntoConstraints = NO;
    [parent addSubview:grip];
    [NSLayoutConstraint activateConstraints:@[
        [grip.rightAnchor constraintEqualToAnchor:parent.rightAnchor constant:-12],
        [grip.bottomAnchor constraintEqualToAnchor:parent.bottomAnchor constant:-12],
        [grip.widthAnchor constraintEqualToConstant:34],
        [grip.heightAnchor constraintEqualToConstant:28]
    ]];
    installedGrip = grip;
}

void cuefloat_set_grip_hidden(bool hidden) { installedGrip.hidden = hidden; }
void cuefloat_set_grip_title(const char *title) { installedGrip.toolTip = @(title); }
