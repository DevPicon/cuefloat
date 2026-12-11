#import <AppKit/AppKit.h>

extern void cuefloat_setting_changed(const char *key, double value);

static NSString *const AppearanceKey = @"SettingsAppearance";

static NSInteger appearanceIndex(void) {
    NSString *domain = NSBundle.mainBundle.bundleIdentifier ?: @"dev.picon.kuromaku";
    NSInteger index = CFPreferencesGetAppIntegerValue((__bridge CFStringRef)AppearanceKey,
        (__bridge CFStringRef)domain, NULL);
    return index == 1 || index == 2 ? index : 0;
}

void cuefloat_apply_appearance(void) {
    NSInteger index = appearanceIndex();
    NSApp.appearance = index == 0 ? nil : [NSAppearance appearanceNamed:
        index == 1 ? NSAppearanceNameAqua : NSAppearanceNameDarkAqua];
}

@interface CueFloatSettings : NSObject
@property (strong) NSWindow *window;
@property (copy) NSDictionary *labels;
@property (strong) NSMutableDictionary<NSString *, NSControl *> *controls;
@property (strong) NSMutableDictionary<NSString *, NSTextField *> *values;
@end

@implementation CueFloatSettings
- (NSPopUpButton *)popup:(NSArray *)items key:(NSString *)key selected:(NSInteger)index {
    NSPopUpButton *popup = [[NSPopUpButton alloc] initWithFrame:NSZeroRect pullsDown:NO];
    [popup addItemsWithTitles:items];
    [popup selectItemAtIndex:index];
    popup.identifier = key;
    popup.target = self;
    popup.action = @selector(changed:);
    [popup setAccessibilityLabel:self.labels[key]];
    return popup;
}

- (NSView *)slider:(NSString *)key min:(double)min max:(double)max {
    NSSlider *slider = [NSSlider sliderWithValue:min minValue:min maxValue:max target:self action:@selector(changed:)];
    slider.identifier = key;
    slider.continuous = YES;
    [slider.widthAnchor constraintEqualToConstant:160].active = YES;
    [slider setAccessibilityLabel:self.labels[key]];
    self.controls[key] = slider;
    NSTextField *value = [NSTextField labelWithString:@""];
    value.alignment = NSTextAlignmentRight;
    value.textColor = NSColor.secondaryLabelColor;
    value.font = [NSFont monospacedDigitSystemFontOfSize:NSFont.systemFontSize weight:NSFontWeightRegular];
    [value.widthAnchor constraintEqualToConstant:52].active = YES;
    self.values[key] = value;
    NSStackView *row = [NSStackView stackViewWithViews:@[slider, value]];
    row.spacing = 8;
    return row;
}

- (void)setValue:(double)value forSetting:(NSString *)key {
    self.controls[key].doubleValue = value;
    NSString *suffix = [key isEqual:@"background"] ? @" %" : ([key isEqual:@"text_size"] ? @" pt" : @"");
    self.values[key].stringValue = [NSString stringWithFormat:@"%.0f%@", value, suffix];
}

- (NSButton *)checkbox:(NSString *)key selected:(BOOL)selected {
    NSButton *box = [NSButton checkboxWithTitle:self.labels[key] target:self action:@selector(changed:)];
    box.identifier = key;
    box.state = selected ? NSControlStateValueOn : NSControlStateValueOff;
    self.controls[key] = box;
    return box;
}

- (void)changed:(NSControl *)sender {
    NSString *key = sender.identifier;
    if ([key isEqual:@"appearance"]) {
        NSInteger index = ((NSPopUpButton *)sender).indexOfSelectedItem;
        NSString *domain = NSBundle.mainBundle.bundleIdentifier ?: @"dev.picon.kuromaku";
        CFPreferencesSetAppValue((__bridge CFStringRef)AppearanceKey, (__bridge CFNumberRef)@(index),
            (__bridge CFStringRef)domain);
        CFPreferencesAppSynchronize((__bridge CFStringRef)domain);
        cuefloat_apply_appearance();
        return;
    }
    if ([key isEqual:@"protection"] && sender.integerValue) {
        NSAlert *alert = [NSAlert new];
        alert.messageText = self.labels[@"restart_action"];
        alert.informativeText = self.labels[@"restart_note"];
        [alert addButtonWithTitle:self.labels[@"restart_action"]];
        NSButton *cancel = [alert addButtonWithTitle:self.labels[@"cancel"]];
        cancel.keyEquivalent = @"\033";
        sender.integerValue = 0;
        [alert beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result) {
            if (result == NSAlertFirstButtonReturn) cuefloat_setting_changed("protection", 1);
        }];
        return;
    }
    double value = [sender isKindOfClass:NSPopUpButton.class] ?
        ((NSPopUpButton *)sender).indexOfSelectedItem : sender.doubleValue;
    if (self.values[key]) {
        value = round(value);
        [self setValue:value forSetting:key];
    }
    cuefloat_setting_changed(key.UTF8String, value);
}

- (void)show:(NSDictionary *)state {
    self.labels = state[@"labels"];
    self.controls = [NSMutableDictionary new];
    self.values = [NSMutableDictionary new];
    if (!self.window) {
        self.window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 460, 360)
            styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable
            backing:NSBackingStoreBuffered defer:NO];
        self.window.releasedWhenClosed = NO;
        self.window.level = NSFloatingWindowLevel;
        [self.window center];
    }
    self.window.title = self.labels[@"settings"];
    NSArray *keys = @[@"language", @"appearance", @"speed", @"text_size", @"background"];
    NSArray *widgets = @[[self popup:state[@"languages"] key:@"language" selected:[state[@"language"] integerValue]],
        [self popup:self.labels[@"themes"] key:@"appearance" selected:appearanceIndex()],
        [self slider:@"speed" min:8 max:180], [self slider:@"text_size" min:16 max:64],
        [self slider:@"background" min:0 max:100]];
    NSMutableArray *rows = [NSMutableArray new];
    for (NSUInteger i = 0; i < keys.count; i++) {
        [rows addObject:@[[NSTextField labelWithString:self.labels[keys[i]]], widgets[i]]];
        if (self.values[keys[i]]) [self setValue:[state[keys[i]] doubleValue] forSetting:keys[i]];
    }
    NSGridView *grid = [NSGridView gridViewWithViews:rows];
    grid.columnSpacing = 18;
    grid.rowSpacing = 12;
    [grid columnAtIndex:0].xPlacement = NSGridCellPlacementTrailing;
    [grid columnAtIndex:1].xPlacement = NSGridCellPlacementLeading;
    grid.yPlacement = NSGridCellPlacementCenter;
    NSBox *divider = [NSBox new];
    divider.boxType = NSBoxSeparator;
    NSTextField *note = [NSTextField wrappingLabelWithString:self.labels[@"restart_note"]];
    note.font = [NSFont systemFontOfSize:NSFont.smallSystemFontSize];
    note.textColor = NSColor.secondaryLabelColor;
    note.preferredMaxLayoutWidth = 390;
    [note.widthAnchor constraintEqualToConstant:390].active = YES;
    NSStackView *stack = [NSStackView stackViewWithViews:@[grid, divider,
        [self checkbox:@"multiple" selected:[state[@"multiple"] boolValue]],
        [self checkbox:@"protection" selected:[state[@"protected"] boolValue]], note]];
    stack.orientation = NSUserInterfaceLayoutOrientationVertical;
    stack.alignment = NSLayoutAttributeLeading;
    stack.spacing = 12;
    stack.edgeInsets = NSEdgeInsetsMake(20, 24, 20, 24);
    [divider.widthAnchor constraintEqualToConstant:390].active = YES;
    self.window.contentView = stack;
    [self.window setContentSize:stack.fittingSize];
    [self.window makeKeyAndOrderFront:nil];
}
@end

static CueFloatSettings *settings;
void cuefloat_show_preferences(const char *json) {
    NSData *data = [NSData dataWithBytes:json length:strlen(json)];
    NSDictionary *state = [NSJSONSerialization JSONObjectWithData:data options:0 error:NULL];
    if (!settings) settings = [CueFloatSettings new];
    [settings show:state];
}
void cuefloat_sync_reading(double speed, double size, double opacity) {
    [settings setValue:speed forSetting:@"speed"];
    [settings setValue:size forSetting:@"text_size"];
    [settings setValue:opacity forSetting:@"background"];
}
void cuefloat_settings_error(const char *message) {
    NSAlert *alert = [NSAlert new];
    alert.messageText = @(message);
    [alert beginSheetModalForWindow:settings.window completionHandler:nil];
}
