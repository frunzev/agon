import Carbon.HIToolbox
import CoreGraphics

private let modifierFlags: [String: CGEventFlags] = [
  "command": .maskCommand,
  "control": .maskControl,
  "option": .maskAlternate,
  "shift": .maskShift,
]
private let namedKeyCodes: [String: Int] = [
  "enter": kVK_Return,
  "tab": kVK_Tab,
  "escape": kVK_Escape,
  "space": kVK_Space,
  "backspace": kVK_Delete,
  "delete": kVK_ForwardDelete,
  "up": kVK_UpArrow,
  "down": kVK_DownArrow,
  "left": kVK_LeftArrow,
  "right": kVK_RightArrow,
  "home": kVK_Home,
  "end": kVK_End,
  "page_up": kVK_PageUp,
  "page_down": kVK_PageDown,
]
private let keyCodeCount: UInt16 = 128
private let longestKeyText = 4

struct KeyPress {
  let keyCode: CGKeyCode
  let flags: CGEventFlags

  init(names: [String]) throws {
    let modifiers = names.compactMap { name in modifierFlags[name] }
    let keys = names.filter { name in modifierFlags[name] == nil }
    guard keys.count == 1, let foundCode = findKeyCode(named: keys[0]) else {
      let pressed = names.joined(separator: " + ")
      throw DesktopProblem("There are no keys \(pressed) on this keyboard")
    }

    keyCode = foundCode
    flags = CGEventFlags(modifiers)
  }
}

private func findKeyCode(named name: String) -> CGKeyCode? {
  if let namedCode = namedKeyCodes[name] {
    return CGKeyCode(namedCode)
  }
  guard let layout = readKeyboardLayout() else {
    return nil
  }
  return (0..<keyCodeCount).first { code in
    readKeyText(code: code, layout: layout) == name
  }
}

private func readKeyboardLayout() -> Data? {
  guard
    let inputSource = TISCopyCurrentASCIICapableKeyboardLayoutInputSource(),
    let layout = TISGetInputSourceProperty(
      inputSource.takeRetainedValue(),
      kTISPropertyUnicodeKeyLayoutData
    )
  else {
    return nil
  }
  return Unmanaged<CFData>.fromOpaque(layout).takeUnretainedValue() as Data
}

private func readKeyText(code: UInt16, layout: Data) -> String {
  var deadKeyState: UInt32 = 0
  var length = 0
  var characters = [UniChar](repeating: 0, count: longestKeyText)

  layout.withUnsafeBytes { bytes in
    let keyboardLayout = bytes.bindMemory(to: UCKeyboardLayout.self)
    _ = UCKeyTranslate(
      keyboardLayout.baseAddress,
      code,
      UInt16(kUCKeyActionDown),
      0,
      UInt32(LMGetKbdType()),
      OptionBits(kUCKeyTranslateNoDeadKeysMask),
      &deadKeyState,
      longestKeyText,
      &length,
      &characters
    )
  }
  return String(utf16CodeUnits: characters, count: length)
}
