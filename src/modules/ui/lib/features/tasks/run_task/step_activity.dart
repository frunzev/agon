import 'package:agent_orchestration/features/tasks/shared/current_action_text.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';

const String _unassignedRunnerName = 'a runner';
const String _workingText = 'Working';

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

String? describeStepActivity({
  required Run run,
  required RunStep step,
  required Conversation conversation,
}) {
  final bool isWorking =
      conversation.agentActivity == AgentActivity.replying &&
      step.status == StepStatus.running;
  if (!isWorking) {
    return null;
  }
  return describeCurrentAction(run: run, step: step) ?? _workingText;
}
