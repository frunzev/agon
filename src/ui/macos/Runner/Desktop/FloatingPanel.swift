import Cocoa

final class FloatingPanel: NSPanel {
  init(size: NSSize, level: NSWindow.Level) {
    super.init(
      contentRect: NSRect(origin: .zero, size: size),
      styleMask: [.borderless, .nonactivatingPanel],
      backing: .buffered,
      defer: true
    )
    self.level = level
    collectionBehavior = [
      .canJoinAllSpaces, .fullScreenAuxiliary, .stationary,
    ]
    backgroundColor = .clear
    isOpaque = false
    hasShadow = false
    hidesOnDeactivate = false
  }
}
