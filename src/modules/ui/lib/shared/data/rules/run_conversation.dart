import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

Conversation buildConversationFromRun(Run run) {
  return Conversation(
    messages: run.chat,
    linkLostAt: run.linkLostAt,
    agentActivity: _describeAgentActivity(run),
  );
}

AgentActivity _describeAgentActivity(Run run) {
  for (final RunStep step in run.steps) {
    if (step.status == StepStatus.running) {
      return AgentActivity.replying;
    }
  }
  return AgentActivity.idle;
}
