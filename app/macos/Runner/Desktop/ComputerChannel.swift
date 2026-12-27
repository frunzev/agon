import Cocoa
import FlutterMacOS

private let channelName = "agent_orchestration/computer"
private let problemCode = "computer"
private let argumentsProblem = "This step does not say everything it needs"

final class ComputerChannel {
  private let channel: FlutterMethodChannel
  private let cursor: AgonCursorPanel
  private let frontApplication = FrontApplication()

  init(messenger: FlutterBinaryMessenger, cursor: AgonCursorPanel) {
    channel = FlutterMethodChannel(
      name: channelName,
      binaryMessenger: messenger
    )
    self.cursor = cursor
    channel.setMethodCallHandler { [weak self] call, result in
      Task { @MainActor in
        await self?.answer(call, result: result)
      }
    }
  }

  @MainActor
  private func answer(
    _ call: FlutterMethodCall,
    result: FlutterResult
  ) async {
    do {
      result(try await carryOut(call))
    } catch let problem {
      let error = FlutterError(
        code: problemCode,
        message: problem.localizedDescription,
        details: nil
      )
      result(error)
    }
  }

  @MainActor
  private func carryOut(_ call: FlutterMethodCall) async throws -> Any? {
    let arguments = call.arguments as? [String: Any] ?? [:]
    switch call.method {
    case "takePicture":
      return FlutterStandardTypedData(bytes: try await ScreenPicture.take())
    case "readFocusedElement":
      frontApplication.remember()
      return try ScreenElements.readFocused()
    case "bringFormerApplicationToFront":
      frontApplication.bringBack()
      return nil
    case "findElementAt":
      return try ScreenElements.find(at: readPoint(arguments))
    case "openApplication":
      try await InstalledApplications.open(named: read("name", arguments))
      return nil
    case "movePointer":
      cursor.move(to: try readPoint(arguments))
      return nil
    default:
      return try useInput(call.method, arguments)
    }
  }

  @MainActor
  private func useInput(
    _ method: String,
    _ arguments: [String: Any]
  ) throws -> Any? {
    try ScreenElements.requireAccess()
    switch method {
    case "click":
      let point = try readPoint(arguments)
      cursor.move(to: point)
      try ComputerInput.click(at: point)
    case "typeText":
      try ComputerInput.type(read("text", arguments))
    case "pressKeys":
      try ComputerInput.press(KeyPress(names: read("keys", arguments)))
    case "scroll":
      try ComputerInput.scroll(
        at: readPoint(arguments),
        lines: read("lines", arguments)
      )
    default:
      return FlutterMethodNotImplemented
    }
    return nil
  }

  private func readPoint(_ arguments: [String: Any]) throws -> CGPoint {
    let x: Int = try read("x", arguments)
    let y: Int = try read("y", arguments)
    return CGPoint(x: x, y: y)
  }

  private func read<Value>(
    _ name: String,
    _ arguments: [String: Any]
  ) throws -> Value {
    guard let value = arguments[name] as? Value else {
      throw DesktopProblem(argumentsProblem)
    }
    return value
  }
}
