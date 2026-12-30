import Cocoa

private let cursorSize = NSSize(width: 72, height: 40)
private let moveDuration: TimeInterval = 0.2
private let restDuration: TimeInterval = 3

final class AgonCursorPanel {
  private let panel = FloatingPanel(size: cursorSize, level: .screenSaver)
  private let imageView = NSImageView()
  private var hiding: DispatchWorkItem?

  init() {
    panel.ignoresMouseEvents = true
    imageView.imageAlignment = .alignTopLeft
    imageView.imageScaling = .scaleProportionallyUpOrDown
    panel.contentView = imageView
  }

  func look(like picture: Data) {
    imageView.image = NSImage(data: picture)
  }

  func move(to point: CGPoint) {
    guard let screen = NSScreen.screens.first else {
      return
    }

    let corner = NSPoint(
      x: point.x,
      y: screen.frame.maxY - point.y - cursorSize.height
    )
    let frame = NSRect(origin: corner, size: cursorSize)
    if panel.isVisible {
      NSAnimationContext.runAnimationGroup { context in
        context.duration = moveDuration
        panel.animator().setFrame(frame, display: true)
      }
    } else {
      panel.setFrame(frame, display: true)
      panel.orderFrontRegardless()
    }
    hideAfterRest()
  }

  func hide() {
    hiding?.cancel()
    panel.orderOut(nil)
  }

  private func hideAfterRest() {
    hiding?.cancel()
    let nextHiding = DispatchWorkItem { [weak self] in
      self?.panel.orderOut(nil)
    }
    hiding = nextHiding
    DispatchQueue.main.asyncAfter(
      deadline: .now() + restDuration,
      execute: nextHiding
    )
  }
}
