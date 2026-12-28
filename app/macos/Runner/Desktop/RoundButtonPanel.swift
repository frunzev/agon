import Cocoa

private let buttonSide: CGFloat = 52
private let screenMargin: CGFloat = 16

final class RoundButtonPanel: NSObject {
  private let panel = FloatingPanel(
    size: NSSize(width: buttonSide, height: buttonSide),
    level: .statusBar
  )
  private let button = NSButton()
  private let onPressed: () -> Void

  init(onPressed: @escaping () -> Void) {
    self.onPressed = onPressed
    super.init()

    button.isBordered = false
    button.imageScaling = .scaleProportionallyUpOrDown
    button.target = self
    button.action = #selector(reportPress)
    button.setAccessibilityLabel("Agon")
    panel.contentView = button
    panel.hasShadow = true
  }

  var isShown: Bool {
    return panel.isVisible
  }

  func show(picture: Data) {
    button.image = NSImage(data: picture)
    if let screen = NSScreen.screens.first {
      panel.setFrameTopLeftPoint(
        NSPoint(
          x: screen.visibleFrame.maxX - buttonSide - screenMargin,
          y: screen.visibleFrame.maxY - screenMargin
        )
      )
    }
    panel.orderFrontRegardless()
  }

  func hide() {
    panel.orderOut(nil)
  }

  func placeBelow(_ window: NSWindow) {
    window.setFrameTopLeftPoint(
      NSPoint(
        x: panel.frame.maxX - window.frame.width,
        y: panel.frame.minY - screenMargin
      )
    )
  }

  @objc private func reportPress() {
    onPressed()
  }
}
