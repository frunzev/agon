import Cocoa
import ScreenCaptureKit

private let oldSystemProblem = "Agon needs macOS 14 to see the screen"
private let accessProblem =
  "Allow Agon in System Settings, Privacy & Security, Screen Recording"
private let noScreenProblem = "The main screen cannot be found"
private let pictureProblem = "The picture of the screen cannot be made"

enum ScreenPicture {
  static func take() async throws -> Data {
    guard #available(macOS 14.0, *) else {
      throw DesktopProblem(oldSystemProblem)
    }
    if !CGPreflightScreenCaptureAccess() {
      throw DesktopProblem(accessProblem)
    }

    let content = try await SCShareableContent.current
    let mainDisplay = CGMainDisplayID()
    guard
      let display = content.displays.first(where: { display in
        display.displayID == mainDisplay
      })
    else {
      throw DesktopProblem(noScreenProblem)
    }

    let image = try await SCScreenshotManager.captureImage(
      contentFilter: leaveOutThisApp(display: display, content: content),
      configuration: measureInPoints(display: display)
    )
    let picture = NSBitmapImageRep(cgImage: image)
    guard let png = picture.representation(using: .png, properties: [:])
    else {
      throw DesktopProblem(pictureProblem)
    }
    return png
  }

  private static func leaveOutThisApp(
    display: SCDisplay,
    content: SCShareableContent
  ) -> SCContentFilter {
    let thisApp = content.applications.filter { application in
      application.processID == getpid()
    }
    return SCContentFilter(
      display: display,
      excludingApplications: thisApp,
      exceptingWindows: []
    )
  }

  private static func measureInPoints(
    display: SCDisplay
  ) -> SCStreamConfiguration {
    let configuration = SCStreamConfiguration()
    configuration.width = display.width
    configuration.height = display.height
    configuration.showsCursor = false
    return configuration
  }
}
