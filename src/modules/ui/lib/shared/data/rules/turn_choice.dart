import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

AgentChoice findTurnChoice({
  required AgentChoice stepChoice,
  required List<ChatMessage> messages,
}) {
  for (final ChatMessage message in messages.reversed) {
    final AgentChoice? choice = message.choice;
    if (message.author == ChatAuthor.you &&
        choice != null &&
        choice.subscription == stepChoice.subscription) {
      return choice;
    }
  }
  return stepChoice;
}
