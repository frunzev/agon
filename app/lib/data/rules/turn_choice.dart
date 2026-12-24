import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/run.dart';

AgentChoice findTurnChoice({
  required AgentChoice stepChoice,
  required List<ChatMessage> messages,
}) {
  for (final ChatMessage message in messages.reversed) {
    final AgentChoice? choice = message.choice;
    if (message.author == ChatAuthor.you &&
        choice != null &&
        choice.agent == stepChoice.agent) {
      return choice;
    }
  }
  return stepChoice;
}
