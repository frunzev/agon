import Cocoa
import FlutterMacOS
import UserNotifications

private let channelName = "agent_orchestration/system_notifications"
private let showMethod = "show"
private let withdrawMethod = "withdraw"
private let openedMethod = "opened"
private let foregroundChangedMethod = "foregroundChanged"
private let identifierArgument = "identifier"
private let textArgument = "text"
private let badArgumentsCode = "bad_arguments"
private let badArgumentsMessage = "The notification has no identifier or text"
private let foregroundChanges: [Notification.Name] = [
  NSApplication.didBecomeActiveNotification,
  NSApplication.didResignActiveNotification,
  NSWindow.didBecomeMainNotification,
  NSWindow.willCloseNotification,
]

final class SystemNotificationChannel: NSObject {
  private let channel: FlutterMethodChannel
  private let onOpen: () -> Void
  private var waitingForPermission: Set<String> = []

  init(messenger: FlutterBinaryMessenger, onOpen: @escaping () -> Void) {
    channel = FlutterMethodChannel(
      name: channelName,
      binaryMessenger: messenger
    )
    self.onOpen = onOpen
    super.init()

    let center = UNUserNotificationCenter.current()
    center.delegate = self
    center.removeAllDeliveredNotifications()
    channel.setMethodCallHandler { [weak self] call, result in
      self?.handle(call, result: result)
    }
    for change in foregroundChanges {
      NotificationCenter.default.addObserver(
        self,
        selector: #selector(reportForegroundAfterChange),
        name: change,
        object: nil
      )
    }
  }

  @objc func reportForegroundAfterChange() {
    DispatchQueue.main.async { [weak self] in
      self?.reportForeground()
    }
  }

  private func reportForeground() {
    let hasOpenWindow = NSApp.windows.contains { window in
      window.isVisible && window.canBecomeMain
    }
    channel.invokeMethod(
      foregroundChangedMethod,
      arguments: NSApp.isActive && hasOpenWindow
    )
  }

  private func handle(
    _ call: FlutterMethodCall,
    result: @escaping FlutterResult
  ) {
    let arguments = call.arguments as? [String: String]
    let identifier = arguments?[identifierArgument]
    let text = arguments?[textArgument]

    switch (call.method, identifier, text) {
    case (showMethod, let identifier?, let text?):
      show(text, identifiedBy: identifier)
      result(nil)
    case (withdrawMethod, let identifier?, _):
      withdraw(identifier)
      result(nil)
    case (showMethod, _, _), (withdrawMethod, _, _):
      let error = FlutterError(
        code: badArgumentsCode,
        message: badArgumentsMessage,
        details: nil
      )
      result(error)
    default:
      result(FlutterMethodNotImplemented)
    }
  }

  private func show(_ text: String, identifiedBy identifier: String) {
    waitingForPermission.insert(identifier)
    let center = UNUserNotificationCenter.current()
    center.requestAuthorization(options: [.alert]) { [weak self] _, problem in
      if let problem {
        NSLog("Could not ask to show notifications: %@", "\(problem)")
      }
      DispatchQueue.main.async {
        self?.deliver(text, identifiedBy: identifier)
      }
    }
  }

  private func deliver(_ text: String, identifiedBy identifier: String) {
    let isStillWanted = waitingForPermission.remove(identifier) != nil
    guard isStillWanted else {
      return
    }

    let content = UNMutableNotificationContent()
    content.title = text
    let request = UNNotificationRequest(
      identifier: identifier,
      content: content,
      trigger: nil
    )
    UNUserNotificationCenter.current().add(request) { problem in
      if let problem {
        NSLog("Could not show a notification: %@", "\(problem)")
      }
    }
  }

  private func withdraw(_ identifier: String) {
    waitingForPermission.remove(identifier)
    UNUserNotificationCenter.current().removeDeliveredNotifications(
      withIdentifiers: [identifier]
    )
  }
}

extension SystemNotificationChannel: UNUserNotificationCenterDelegate {
  func userNotificationCenter(
    _ center: UNUserNotificationCenter,
    willPresent notification: UNNotification,
    withCompletionHandler completionHandler:
      @escaping (UNNotificationPresentationOptions) -> Void
  ) {
    completionHandler([.banner, .list])
  }

  func userNotificationCenter(
    _ center: UNUserNotificationCenter,
    didReceive response: UNNotificationResponse,
    withCompletionHandler completionHandler: @escaping () -> Void
  ) {
    let identifier = response.notification.request.identifier
    DispatchQueue.main.async { [weak self] in
      self?.onOpen()
      self?.channel.invokeMethod(openedMethod, arguments: identifier)
      completionHandler()
    }
  }
}
