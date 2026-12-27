import ApplicationServices
import Carbon.HIToolbox
import Cocoa

private let accessProblem =
  "Allow Agon in System Settings, Privacy & Security, Accessibility"
private let readingProblem = "The app in front does not say what it shows"
private let enhancedInterface = "AXEnhancedUserInterface" as CFString
private let labelAttributes = [
  kAXTitleAttribute,
  kAXDescriptionAttribute,
  kAXPlaceholderValueAttribute,
  kAXHelpAttribute,
]
private let outerRoles = [
  kAXWindowRole,
  kAXApplicationRole,
  kAXScrollAreaRole,
  "AXWebArea",
]
private let writableRoles = [
  kAXTextFieldRole,
  kAXTextAreaRole,
  kAXComboBoxRole,
]
private let mostLabelledParents = 4

enum ScreenElements {
  static func requireAccess() throws {
    if !AXIsProcessTrusted() {
      throw DesktopProblem(accessProblem)
    }
  }

  static func readFocused() throws -> [String: Any]? {
    try requireAccess()
    guard let application = NSWorkspace.shared.frontmostApplication else {
      return nil
    }
    let hasSecureInput = IsSecureEventInputEnabled()
    if application.processIdentifier == getpid() {
      return describe(
        of: application,
        label: "",
        holdsSecret: hasSecureInput
      )
    }

    let root = AXUIElementCreateApplication(application.processIdentifier)
    AXUIElementSetAttributeValue(root, enhancedInterface, kCFBooleanTrue)
    var focused: CFTypeRef?
    let answer = AXUIElementCopyAttributeValue(
      root,
      kAXFocusedUIElementAttribute as CFString,
      &focused
    )
    guard answer == .success || answer == .noValue else {
      throw DesktopProblem(readingProblem)
    }
    guard let focused else {
      return hasSecureInput
        ? describe(of: application, label: "", holdsSecret: true)
        : nil
    }

    let element = focused as! AXUIElement
    return describe(
      of: application,
      label: readLabel(of: element),
      holdsSecret: hasSecureInput || isPasswordField(element)
    )
  }

  static func find(at point: CGPoint) throws -> [String: Any]? {
    try requireAccess()
    var found: AXUIElement?
    let answer = AXUIElementCopyElementAtPosition(
      AXUIElementCreateSystemWide(),
      Float(point.x),
      Float(point.y),
      &found
    )
    guard answer == .success || answer == .noValue else {
      throw DesktopProblem(readingProblem)
    }
    guard let element = found else {
      return nil
    }

    var owner: pid_t = 0
    AXUIElementGetPid(element, &owner)
    return describe(
      of: NSRunningApplication(processIdentifier: owner),
      label: readLabel(of: element),
      holdsSecret: isPasswordField(element)
    )
  }

  private static func describe(
    of application: NSRunningApplication?,
    label: String,
    holdsSecret: Bool
  ) -> [String: Any] {
    return [
      "application": application?.localizedName ?? "",
      "label": label,
      "isPartOfThisApp": application?.processIdentifier == getpid(),
      "holdsSecret": holdsSecret,
    ]
  }

  private static func isPasswordField(_ element: AXUIElement) -> Bool {
    return readText(kAXSubroleAttribute, of: element)
      == kAXSecureTextFieldSubrole
  }

  private static func readLabel(of element: AXUIElement) -> String {
    var lines: [String] = []
    var current: AXUIElement? = element
    for _ in 0...mostLabelledParents {
      guard let shown = current else {
        break
      }
      let role = readText(kAXRoleAttribute, of: shown) ?? ""
      if outerRoles.contains(role) {
        break
      }
      if writableRoles.contains(role) {
        lines = []
      }
      lines += readOwnLines(of: shown, role: role)
      current = readParent(of: shown)
    }

    let ownLine = lines.first ?? ""
    let otherLines = lines.dropFirst().filter { line in !line.isEmpty }
    return ([ownLine] + otherLines).joined(separator: "\n")
  }

  private static func readOwnLines(
    of element: AXUIElement,
    role: String
  ) -> [String] {
    let isPlainText = role == kAXStaticTextRole
    let attributes =
      isPlainText ? labelAttributes + [kAXValueAttribute] : labelAttributes
    let lines = attributes.compactMap { attribute in
      readText(attribute, of: element)?
        .replacingOccurrences(of: "\n", with: " ")
    }
    let filledLines = lines.filter { line in !line.isEmpty }
    return filledLines.isEmpty ? [""] : filledLines
  }

  private static func readText(
    _ attribute: String,
    of element: AXUIElement
  ) -> String? {
    return readValue(attribute, of: element) as? String
  }

  private static func readParent(of element: AXUIElement) -> AXUIElement? {
    guard let parent = readValue(kAXParentAttribute, of: element) else {
      return nil
    }
    return (parent as! AXUIElement)
  }

  private static func readValue(
    _ attribute: String,
    of element: AXUIElement
  ) -> CFTypeRef? {
    var value: CFTypeRef?
    AXUIElementCopyAttributeValue(element, attribute as CFString, &value)
    return value
  }
}
