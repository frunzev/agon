import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';

enum AgonTurn { working, answered, stopped }

final class AgonChat {
  AgonChat({
    required List<ChatMessage> messages,
    required this.turn,
    this.choice,
    this.runsOn,
  }) : messages = List<ChatMessage>.unmodifiable(messages);

  final List<ChatMessage> messages;
  final AgonTurn turn;
  final AgentChoice? choice;
  final RunnerTarget? runsOn;

  List<String> get answers {
    return <String>[
      for (final ChatMessage message in messages)
        if (message.author == ChatAuthor.agent) message.text,
    ];
  }
}

AgonTurn findAgonTurn({
  required RunStatus status,
  required List<ChatMessage> messages,
}) {
  switch (status) {
    case RunStatus.failed:
    case RunStatus.cancelled:
      return AgonTurn.stopped;
    case RunStatus.queued:
    case RunStatus.running:
    case RunStatus.waitingForApproval:
      return AgonTurn.working;
    case RunStatus.done:
      if (messages.isEmpty) {
        return AgonTurn.stopped;
      }
      final bool isAnswered = messages.last.author != ChatAuthor.you;
      return isAnswered ? AgonTurn.answered : AgonTurn.working;
  }
}

AgonChat readTaskChat(Run run) {
  return AgonChat(
    messages: run.chat,
    turn: findAgonTurn(status: run.status, messages: run.chat),
  );
}
