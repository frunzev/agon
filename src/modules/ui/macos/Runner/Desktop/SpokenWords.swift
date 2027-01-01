import AVFoundation
import Speech

private let bufferSize: AVAudioFrameCount = 1024
private let notOnThisMacProblem =
  "This Mac cannot turn your language into text by itself"
private let noMicrophoneProblem = "This Mac has no microphone"
private let refusedProblem =
  "Allow Agon in System Settings, Privacy & Security, "
  + "Microphone and Speech Recognition"

final class SpokenWords {
  private let engine = AVAudioEngine()
  private var recognition: SFSpeechRecognitionTask?

  static func requireAccess() async throws {
    let speechAnswer = await withCheckedContinuation { continuation in
      SFSpeechRecognizer.requestAuthorization { answer in
        continuation.resume(returning: answer)
      }
    }
    let mayRecord = await AVCaptureDevice.requestAccess(for: .audio)
    if speechAnswer != .authorized || !mayRecord {
      throw DesktopProblem(refusedProblem)
    }
  }

  func start(
    onHeard: @escaping (String) -> Void,
    onFailed: @escaping (Error) -> Void
  ) throws {
    stop()
    guard
      let recognizer = SFSpeechRecognizer(),
      recognizer.supportsOnDeviceRecognition
    else {
      throw DesktopProblem(notOnThisMacProblem)
    }

    let request = SFSpeechAudioBufferRecognitionRequest()
    request.requiresOnDeviceRecognition = true
    request.shouldReportPartialResults = true
    try listen(into: request)
    try engine.start()

    recognition = recognizer.recognitionTask(with: request) {
      [weak self] heard, problem in
      guard let self, self.recognition != nil else {
        return
      }
      if let heard {
        onHeard(heard.bestTranscription.formattedString)
      } else if let problem {
        self.stop()
        onFailed(problem)
      }
    }
  }

  func stop() {
    let ended = recognition
    recognition = nil
    ended?.cancel()
    engine.stop()
    engine.inputNode.removeTap(onBus: 0)
  }

  private func listen(
    into request: SFSpeechAudioBufferRecognitionRequest
  ) throws {
    let microphone = engine.inputNode
    let format = microphone.outputFormat(forBus: 0)
    guard format.sampleRate > 0, format.channelCount > 0 else {
      throw DesktopProblem(noMicrophoneProblem)
    }

    microphone.installTap(
      onBus: 0,
      bufferSize: bufferSize,
      format: format
    ) { buffer, _ in
      request.append(buffer)
    }
    engine.prepare()
  }
}
