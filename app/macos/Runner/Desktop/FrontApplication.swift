import Cocoa

final class FrontApplication {
  private var application: NSRunningApplication?

  func remember() {
    application = NSWorkspace.shared.frontmostApplication
  }

  func bringBack() {
    guard let application, application != .current else {
      return
    }

    if #available(macOS 14.0, *) {
      NSApp.yieldActivation(to: application)
      application.activate(from: .current)
    } else {
      application.activate()
    }
  }
}
