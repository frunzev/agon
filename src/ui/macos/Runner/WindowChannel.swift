import Cocoa
import FlutterMacOS

private let channelName = "agent_orchestration/windows"
private let openNewWindowMethod = "openNewWindow"
private let reopenMethod = "reopen"
private let showStartingWindowMethod = "showStartingWindow"
private let keepOnTopMethod = "keepOnTop"
private let stopKeepingOnTopMethod = "stopKeepingOnTop"
private let showAsPopupMethod = "showAsPopup"
private let showAppearanceMethod = "showAppearance"
private let darkAppearance = "dark"
private let lightAppearance = "light"
private let windowArgument = "window"
private let unknownWindowCode = "unknown_window"
private let unknownWindowMessage = "No open window matches this address"
private let titleBarButtons: [NSWindow.ButtonType] = [
  .closeButton, .miniaturizeButton, .zoomButton,
]

final class WindowChannel {
  var placePopup: ((NSWindow) -> Void)?
  private let channel: FlutterMethodChannel

  init(messenger: FlutterBinaryMessenger) {
    channel = FlutterMethodChannel(
      name: channelName,
      binaryMessenger: messenger
    )
    channel.setMethodCallHandler { [weak self] call, result in
      self?.handle(call, result: result)
    }
  }

  func openNewWindow() {
    channel.invokeMethod(openNewWindowMethod, arguments: nil)
  }

  func reopen() {
    NSApp.activate(ignoringOtherApps: true)
    channel.invokeMethod(reopenMethod, arguments: nil)
  }

  func showStartingWindow() {
    NSApp.activate(ignoringOtherApps: true)
    channel.invokeMethod(showStartingWindowMethod, arguments: nil)
  }

  private func handle(
    _ call: FlutterMethodCall,
    result: @escaping FlutterResult
  ) {
    switch call.method {
    case keepOnTopMethod:
      change(call, result: result) { window in window.level = .floating }
    case stopKeepingOnTopMethod:
      change(call, result: result) { window in window.level = .normal }
    case showAsPopupMethod:
      change(call, result: result, by: showAsPopup)
    case showAppearanceMethod:
      NSApp.appearance = findAppearance(named: call.arguments as? String)
      result(nil)
    default:
      result(FlutterMethodNotImplemented)
    }
  }

  private func findAppearance(named name: String?) -> NSAppearance? {
    switch name {
    case darkAppearance:
      return NSAppearance(named: .darkAqua)
    case lightAppearance:
      return NSAppearance(named: .aqua)
    default:
      return nil
    }
  }

  private func showAsPopup(_ window: NSWindow) {
    window.level = .floating
    window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
    window.titleVisibility = .hidden
    window.titlebarAppearsTransparent = true
    window.styleMask.insert(.fullSizeContentView)
    for button in titleBarButtons {
      window.standardWindowButton(button)?.isHidden = true
    }
    placePopup?(window)
  }

  private func change(
    _ call: FlutterMethodCall,
    result: FlutterResult,
    by changeWindow: (NSWindow) -> Void
  ) {
    guard let window = findWindow(named: call) else {
      let error = FlutterError(
        code: unknownWindowCode,
        message: unknownWindowMessage,
        details: nil
      )
      result(error)
      return
    }

    changeWindow(window)
    result(nil)
  }

  private func findWindow(named call: FlutterMethodCall) -> NSWindow? {
    let arguments = call.arguments as? [String: Any]
    guard let address = arguments?[windowArgument] as? Int else {
      return nil
    }

    return NSApp.windows.first { window in
      let windowAddress = Unmanaged.passUnretained(window).toOpaque()
      return Int(bitPattern: windowAddress) == address
    }
  }
}
