// swift macos/tests/resize_drag.swift <PID of the frontmost test instance>
// Requires Accessibility access. Uses a fresh, expanded CueFloat window.
import AppKit
import ApplicationServices

func attribute(_ element: AXUIElement, _ key: String) -> CFTypeRef {
    var value: CFTypeRef?
    precondition(AXUIElementCopyAttributeValue(element, key as CFString, &value) == .success)
    return value!
}

let app = AXUIElementCreateApplication(Int32(CommandLine.arguments[1])!)
let window = (attribute(app, kAXWindowsAttribute) as! [AXUIElement])[0]

func frame() -> CGRect {
    var origin = CGPoint.zero
    var size = CGSize.zero
    precondition(AXValueGetValue(attribute(window, kAXPositionAttribute) as! AXValue, .cgPoint, &origin))
    precondition(AXValueGetValue(attribute(window, kAXSizeAttribute) as! AXValue, .cgSize, &size))
    return CGRect(origin: origin, size: size)
}

let original = frame()
let start = CGPoint(x: original.maxX - 22, y: original.maxY - 22)
func send(_ type: CGEventType, _ dx: CGFloat, _ dy: CGFloat) {
    let point = CGPoint(x: start.x + dx, y: start.y + dy)
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)!.post(tap: .cghidEventTap)
    Thread.sleep(forTimeInterval: 0.12)
}

send(.mouseMoved, 0, 0)
send(.leftMouseDown, 0, 0)
var passed = true
// One press through a reversal, a large movement outside the old hit area,
// the native minimum, a return to the starting point and release.
for (dx, dy) in [(-25, -18), (-85, -50), (35, 20), (-390, -190), (-60, -36), (0, 0)] {
    send(.leftMouseDragged, CGFloat(dx), CGFloat(dy))
    let actual = frame()
    let minHeight = original.height - 320 + 190
    let expected = CGSize(width: max(360, original.width + CGFloat(dx)),
                          height: max(minHeight, original.height + CGFloat(dy)))
    print("Drag (\(dx), \(dy)): \(actual)")
    passed = passed && actual.origin == original.origin && actual.size == expected
}
send(.leftMouseUp, 0, 0)
send(.mouseMoved, -40, -20)
if !passed || frame() != original { exit(1) }
