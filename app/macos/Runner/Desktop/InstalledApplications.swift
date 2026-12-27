import Cocoa

private let applicationExtension = "app"

enum InstalledApplications {
  static func open(named name: String) async throws {
    guard let application = find(named: name) else {
      throw DesktopProblem("There is no app \(name) on this computer")
    }

    try await NSWorkspace.shared.openApplication(
      at: application,
      configuration: NSWorkspace.OpenConfiguration()
    )
  }

  private static func find(named name: String) -> URL? {
    let wanted = name.lowercased()
    let applications = list()
    let sameName = applications.first { application in
      readName(of: application) == wanted
    }
    let sameEnding = applications.first { application in
      readName(of: application).hasSuffix(" \(wanted)")
    }
    return sameName ?? sameEnding
  }

  private static func readName(of application: URL) -> String {
    return application.deletingPathExtension().lastPathComponent.lowercased()
  }

  private static func list() -> [URL] {
    let folders = FileManager.default.urls(
      for: .allApplicationsDirectory,
      in: .allDomainsMask
    )
    return folders.flatMap { folder in
      let contents = try? FileManager.default.contentsOfDirectory(
        at: folder,
        includingPropertiesForKeys: nil
      )
      return (contents ?? []).filter { item in
        item.pathExtension == applicationExtension
      }
    }
  }
}
