final class PendingSimulatedDraft {
  PendingSimulatedDraft({required this.workflow, required this.pollsLeft});

  final Map<String, Object?> workflow;
  int pollsLeft;
  bool isDone = false;
  bool isCancelled = false;
}

String runIdOfTask(Object? taskId) => 'run-of-$taskId';
