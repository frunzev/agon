import FlutterMacOS

private let channelName = "agent_orchestration/voice"
private let startListeningMethod = "startListening"
private let stopListeningMethod = "stopListening"
private let heardMethod = "heard"
private let failedMethod = "failed"
private let problemCode = "voice"

final class VoiceChannel {
  private let channel: FlutterMethodChannel
  private let words = SpokenWords()

  init(messenger: FlutterBinaryMessenger) {
    channel = FlutterMethodChannel(
      name: channelName,
      binaryMessenger: messenger
    )
    channel.setMethodCallHandler { [weak self] call, result in
      self?.handle(call, result: result)
    }
  }

  private func handle(
    _ call: FlutterMethodCall,
    result: @escaping FlutterResult
  ) {
    switch call.method {
    case startListeningMethod:
      Task { @MainActor in
        await self.startListening(result: result)
      }
    case stopListeningMethod:
      words.stop()
      result(nil)
    default:
      result(FlutterMethodNotImplemented)
    }
  }

  @MainActor
  private func startListening(result: FlutterResult) async {
    do {
      try await SpokenWords.requireAccess()
      try words.start(
        onHeard: { [channel] text in
          channel.invokeMethod(heardMethod, arguments: text)
        },
        onFailed: { [channel] problem in
          channel.invokeMethod(
            failedMethod,
            arguments: problem.localizedDescription
          )
        }
      )
      result(nil)
    } catch let problem {
      let error = FlutterError(
        code: problemCode,
        message: problem.localizedDescription,
        details: nil
      )
      result(error)
    }
  }
}
