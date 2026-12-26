import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/run_step_agents.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/step_round_text.dart';
import 'package:agent_orchestration/presentation/step_text.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

const String agonRecipient = '@agon';
const String _separator = ' · ';
const String _agonDetail = 'Runs everything in the app';

String describeStepChoice({
  required RunStep step,
  required Task task,
  required Workflow? workflow,
  required DeviceNames deviceNames,
  required DateTime now,
}) {
  final WorkflowAgent? agent = findRunStepAgent(
    step: step,
    workflow: workflow,
  );
  final List<TextSegment> work = agent?.stepKind == StepKind.person
      ? describePersonStepSubtitle(step: step, now: now)
      : describeStepSubtitle(
          step: step,
          target: findStepTarget(step: step, task: task, workflow: workflow),
          deviceNames: deviceNames,
          now: now,
        );
  return <String>[
    joinSegmentTexts(work),
    ?describeStepRound(step: step, workflow: workflow),
    ?describeStepOutcome(step.outcome),
  ].join(_separator);
}

AgentChoice? findStepChoice({
  required RunStep step,
  required TaskDoer doer,
  required Workflow? workflow,
}) {
  return switch (doer) {
    OneAgentDoer() => doer.choice,
    WorkflowDoer() => findRunStepAgent(step: step, workflow: workflow)?.choice,
  };
}

List<SelectEntry<String>> listStepEntries({
  required Run run,
  required Task task,
  required Workflow? workflow,
  required DeviceNames deviceNames,
  required DateTime now,
}) {
  final List<SelectEntry<String>> entries = <SelectEntry<String>>[];
  for (final RunStep step in run.steps) {
    final AgentChoice? choice = findStepChoice(
      step: step,
      doer: task.doer,
      workflow: workflow,
    );
    entries.add(
      SelectOption<String>(
        value: step.name,
        label: step.name,
        detail: describeStepChoice(
          step: step,
          task: task,
          workflow: workflow,
          deviceNames: deviceNames,
          now: now,
        ),
        leading: choice == null ? null : buildAgentMonogram(choice.agent),
      ),
    );
  }
  entries.add(
    const SelectOption<String>(
      value: agonRecipient,
      label: productName,
      detail: _agonDetail,
      leading: AppIcon(AppIconKind.agon),
    ),
  );
  return entries;
}
