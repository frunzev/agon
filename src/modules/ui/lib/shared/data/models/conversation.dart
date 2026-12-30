import 'package:agent_orchestration/shared/data/models/run.dart';

enum AgentActivity { idle, replying }

final class Conversation {
  Conversation({
    required List<ChatMessage> messages,
    required this.linkLostAt,
    required this.agentActivity,
  }) : messages = List<ChatMessage>.unmodifiable(messages);

  final List<ChatMessage> messages;
  final DateTime? linkLostAt;
  final AgentActivity agentActivity;
}
