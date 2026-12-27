import Cocoa
import FlutterMacOS

private let channelName = "agent_orchestration/desktop_surface"
private let showRoundButtonMethod = "showRoundButton"
private let hideRoundButtonMethod = "hideRoundButton"
private let askForAccessMethod = "askForAccess"
private let roundButtonPressedMethod = "roundButtonPressed"
private let buttonPictureArgument = "button"
private let cursorPictureArgument = "cursor"
private let missingPictureCode = "missing_picture"
private let missingPictureMessage = "The round button has no picture"

final class DesktopSurfaceChannel {
  let roundButton: RoundButtonPanel
  private let channel: FlutterMethodChannel
  private let cursor: AgonCursorPanel

  init(messenger: FlutterBinaryMessenger, cursor: AgonCursorPanel) {
    let channel = FlutterMethodChannel(
      name: channelName,
      binaryMessenger: messenger
    )
    self.channel = channel
    self.cursor = cursor
    roundButton = RoundButtonPanel {
      channel.invokeMethod(roundButtonPressedMethod, arguments: nil)
    }
    channel.setMethodCallHandler { [weak self] call, result in
      self?.handle(call, result: result)
    }
  }

  private func handle(
    _ call: FlutterMethodCall,
    result: @escaping FlutterResult
  ) {
    switch call.method {
    case showRoundButtonMethod:
      showRoundButton(call, result: result)
    case hideRoundButtonMethod:
      roundButton.hide()
      cursor.hide()
      result(nil)
    case askForAccessMethod:
      askForAccess()
      result(nil)
    default:
      result(FlutterMethodNotImplemented)
    }
  }

  private func showRoundButton(
    _ call: FlutterMethodCall,
    result: FlutterResult
  ) {
    let arguments = call.arguments as? [String: Any]
    guard
      let button = arguments?[buttonPictureArgument]
        as? FlutterStandardTypedData,
      let cursorPicture = arguments?[cursorPictureArgument]
        as? FlutterStandardTypedData
    else {
      let error = FlutterError(
        code: missingPictureCode,
        message: missingPictureMessage,
        details: nil
      )
      result(error)
      return
    }

    cursor.look(like: cursorPicture.data)
    roundButton.show(picture: button.data)
    result(nil)
  }

  private func askForAccess() {
    let prompt = kAXTrustedCheckOptionPrompt.takeUnretainedValue()
    AXIsProcessTrustedWithOptions([prompt: true] as CFDictionary)
    CGRequestScreenCaptureAccess()
  }
}
