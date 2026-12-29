const Duration _waitStep = Duration(milliseconds: 100);
const Duration _waitLimit = Duration(seconds: 20);

Future<void> waitUntilTheHostAnswers(
  bool Function() isReached, {
  required String lateAnswerProblem,
}) async {
  final DateTime deadline = DateTime.now().add(_waitLimit);
  while (!isReached()) {
    if (DateTime.now().isAfter(deadline)) {
      throw StateError(lateAnswerProblem);
    }
    await Future<void>.delayed(_waitStep);
  }
}
