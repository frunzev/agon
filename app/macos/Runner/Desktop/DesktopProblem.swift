import Foundation

struct DesktopProblem: LocalizedError {
  let errorDescription: String?

  init(_ explanation: String) {
    errorDescription = explanation
  }
}
