import 'package:agent_orchestration/features/tasks/shared/step_round_text.dart';
import 'package:agent_orchestration/features/tasks/shared/step_text.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/known_subscriptions.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_agents.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';

const String agonRecipient = '@agon';
const String _separator = ' · ';
const String _agonDetail = 'Runs everything in the app';
const String _takeoverDetail = 'Takes over this task';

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

List<AgentSubscription> listOtherAgents({
  required Task task,
  required RunStep step,
  required AgentCatalog catalog,
  required List<Runner> runners,
}) {
  final TaskDoer doer = task.doer;
  if (doer is! OneAgentDoer) {
    return const <AgentSubscription>[];
  }

  final List<Runner> possibleRunners = _listPossibleRunners(
    task: task,
    step: step,
    runners: runners,
  );
  return <AgentSubscription>[
    for (final AgentOffer offer in catalog.offers)
      for (final AgentSubscription subscription in listAddedSubscriptions(
        offer.agent,
        possibleRunners,
      ))
        if (subscription != doer.choice.subscription) subscription,
  ];
}

List<Runner> _listPossibleRunners({
  required Task task,
  required RunStep step,
  required List<Runner> runners,
}) {
  final RunnerTarget target = task.runsOn;
  final DeviceId? holder =
      step.runner ?? (target is SpecificRunner ? target.deviceId : null);
  return <Runner>[
    for (final Runner runner in runners)
      if (holder == null || runner.deviceId == holder) runner,
  ];
}

List<SelectEntry<String>> listStepEntries({
  required Run run,
  required Task task,
  required Workflow? workflow,
  required List<AgentSubscription> otherAgents,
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
  for (final AgentSubscription agent in otherAgents) {
    entries.add(
      SelectOption<String>(
        value: agent.label,
        label: agent.label,
        detail: _takeoverDetail,
        leading: buildAgentMonogram(agent.agent),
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
