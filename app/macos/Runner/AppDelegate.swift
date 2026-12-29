import Cocoa
import FlutterMacOS

private let engineName = "agon"
private let appIconName = "AppIcon"

@main
class AppDelegate: FlutterAppDelegate {
  private lazy var engine = FlutterEngine(name: engineName, project: nil)
  private var runnerPresence: RunnerPresenceChannel?
  private var windowChannel: WindowChannel?
  private var systemNotifications: SystemNotificationChannel?
  private var computerChannel: ComputerChannel?
  private var desktopSurface: DesktopSurfaceChannel?
  private var voiceChannel: VoiceChannel?

  override func applicationDidFinishLaunching(_ notification: Notification) {
    NSApp.applicationIconImage = NSImage(named: appIconName)
    let windows = WindowChannel(messenger: engine.binaryMessenger)
    windowChannel = windows
    runnerPresence = RunnerPresenceChannel(
      messenger: engine.binaryMessenger,
      menuBarItem: MenuBarItem(onOpen: windows.reopen),
      loginItem: LoginItem()
    )
    let notifications = SystemNotificationChannel(
      messenger: engine.binaryMessenger,
      onOpen: windows.showStartingWindow
    )
    systemNotifications = notifications
    prepareDesktop(windows: windows)
    engine.run(withEntrypoint: nil)
    notifications.reportForegroundAfterChange()
    RegisterGeneratedPlugins(registry: engine)
  }

  override func applicationShouldTerminateAfterLastWindowClosed(
    _ sender: NSApplication
  ) -> Bool {
    let isInMenuBar = runnerPresence?.keepsAppRunning ?? false
    let isOnDesktop = desktopSurface?.roundButton.isShown ?? false
    return !isInMenuBar && !isOnDesktop
  }

  private func prepareDesktop(windows: WindowChannel) {
    let cursor = AgonCursorPanel()
    let surface = DesktopSurfaceChannel(
      messenger: engine.binaryMessenger,
      cursor: cursor
    )
    windows.placePopup = surface.roundButton.placeBelow
    desktopSurface = surface
    computerChannel = ComputerChannel(
      messenger: engine.binaryMessenger,
      cursor: cursor
    )
    voiceChannel = VoiceChannel(messenger: engine.binaryMessenger)
  }

  override func applicationShouldHandleReopen(
    _ sender: NSApplication,
    hasVisibleWindows: Bool
  ) -> Bool {
    if !hasVisibleWindows {
      windowChannel?.reopen()
    }
    return true
  }

  override func applicationSupportsSecureRestorableState(
    _ app: NSApplication
  ) -> Bool {
    return true
  }

  @IBAction func openNewWindow(_ sender: Any?) {
    windowChannel?.openNewWindow()
  }
}
