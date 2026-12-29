import CoreGraphics

private let refusedProblem = "macOS did not let Agon do this"

enum ComputerInput {
  static func click(at point: CGPoint) throws {
    let userPosition = CGEvent(source: nil)?.location

    try postMouse(.leftMouseDown, at: point)
    try postMouse(.leftMouseUp, at: point)

    if let userPosition {
      CGWarpMouseCursorPosition(userPosition)
    }
  }

  static func type(_ text: String) throws {
    for character in text {
      let units = Array(String(character).utf16)
      for isKeyDown in [true, false] {
        let event = try makeKeyEvent(keyCode: 0, isKeyDown: isKeyDown)
        event.keyboardSetUnicodeString(
          stringLength: units.count,
          unicodeString: units
        )
        post(event)
      }
    }
  }

  static func press(_ keyPress: KeyPress) throws {
    for isKeyDown in [true, false] {
      let event = try makeKeyEvent(
        keyCode: keyPress.keyCode,
        isKeyDown: isKeyDown
      )
      event.flags = keyPress.flags
      post(event)
    }
  }

  static func scroll(at point: CGPoint, lines: Int) throws {
    guard
      let event = CGEvent(
        scrollWheelEvent2Source: nil,
        units: .line,
        wheelCount: 1,
        wheel1: Int32(clamping: -lines),
        wheel2: 0,
        wheel3: 0
      )
    else {
      throw DesktopProblem(refusedProblem)
    }

    event.location = point
    post(event)
  }

  private static func postMouse(
    _ type: CGEventType,
    at point: CGPoint
  ) throws {
    guard
      let event = CGEvent(
        mouseEventSource: nil,
        mouseType: type,
        mouseCursorPosition: point,
        mouseButton: .left
      )
    else {
      throw DesktopProblem(refusedProblem)
    }
    post(event)
  }

  private static func makeKeyEvent(
    keyCode: CGKeyCode,
    isKeyDown: Bool
  ) throws -> CGEvent {
    guard
      let event = CGEvent(
        keyboardEventSource: nil,
        virtualKey: keyCode,
        keyDown: isKeyDown
      )
    else {
      throw DesktopProblem(refusedProblem)
    }
    return event
  }

  private static func post(_ event: CGEvent) {
    event.post(tap: .cghidEventTap)
  }
}
