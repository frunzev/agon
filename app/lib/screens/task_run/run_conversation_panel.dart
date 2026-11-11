import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation.dart';

const String _unassignedRunnerName = 'Agent';

String describeStepRunnerName({
  required RunStep step,
  required DeviceNames deviceNames,
}) {
  final DeviceId? runner = step.runner;
  if (runner == null) {
    return _unassignedRunnerName;
  }
  return deviceNames.describeDevice(runner);
}

AgentActivity describeStepActivity({
  required RunStep step,
  required Conversation conversation,
}) {
  final bool isStepReplying =
      conversation.agentActivity == AgentActivity.replying &&
      step.status == StepStatus.running;
  return isStepReplying ? AgentActivity.replying : AgentActivity.idle;
}

class RunConversationPanel extends StatelessWidget {
  const RunConversationPanel({
    required this.run,
    required this.shownStep,
    required this.conversation,
    required this.runnerName,
    required this.onSend,
    super.key,
  });

  final Run run;
  final RunStep shownStep;
  final Conversation conversation;
  final String runnerName;
  final MessageSending onSend;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(
          child: ConversationView(
            entries: buildStepConversation(
              run: run,
              step: shownStep,
              messages: conversation.messages,
            ),
            runnerName: runnerName,
            agentActivity: describeStepActivity(
              step: shownStep,
              conversation: conversation,
            ),
          ),
        ),
        ChatComposer(onSend: onSend),
      ],
    );
  }
}
