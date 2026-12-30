import 'package:agent_orchestration/shared/data/models/run.dart';

List<ChatMessage> markMessagesRead({
  required List<ChatMessage> chat,
  required int readCount,
  required DateTime at,
}) {
  final List<ChatMessage> markedChat = <ChatMessage>[];
  int userMessagesSeen = 0;

  for (final ChatMessage message in chat) {
    if (message.author != ChatAuthor.you) {
      markedChat.add(message);
      continue;
    }

    userMessagesSeen += 1;
    final bool isNewlyRead =
        userMessagesSeen <= readCount && message.readAt == null;
    markedChat.add(isNewlyRead ? message.withReadAt(at) : message);
  }
  return markedChat;
}

Run listSlashCommands({
  required Run run,
  required String stepName,
  required List<String> commands,
}) {
  final List<RunStep> steps = <RunStep>[];
  for (final RunStep step in run.steps) {
    if (step.name == stepName) {
      steps.add(step.withSlashCommands(commands));
    } else {
      steps.add(step);
    }
  }
  return run.withProgress(
    nextStatus: run.status,
    nextSteps: steps,
    nextFinishedAt: run.finishedAt,
  );
}
