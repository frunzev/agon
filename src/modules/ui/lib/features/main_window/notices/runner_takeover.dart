import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_agents.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';

final class RunnerTakeover {
  RunnerTakeover({
    required this.movingTaskCount,
    required this.waitingTaskCount,
    required Set<DeviceId> takerIds,
  }) : takerIds = Set<DeviceId>.unmodifiable(takerIds);

  final int movingTaskCount;
  final int waitingTaskCount;
  final Set<DeviceId> takerIds;
}

RunnerTakeover findRunnerTakeover({
  required DeviceId lostRunnerId,
  required List<ListedTask> tasks,
  required List<Runner> runners,
  required List<Workflow> workflows,
  required List<Project> projects,
}) {
  final Set<DeviceId> takerIds = <DeviceId>{};
  int movingTaskCount = 0;
  int waitingTaskCount = 0;

  for (final ListedTask listed in tasks) {
    final Run? run = listed.latestRun;
    if (run == null || !isRunActive(run)) {
      continue;
    }
    final RunStep step = findCurrentStep(run);
    if (step.runner != lostRunnerId) {
      continue;
    }

    final Task task = listed.task;
    final RunnerTarget chosenTarget = findStepTarget(
      step: step,
      task: task,
      workflow: _findWorkflow(task.doer, workflows),
    );
    final RunnerTarget target = chosenTarget == SpecificRunner(lostRunnerId)
        ? const AnyFreeRunner()
        : chosenTarget;
    final Set<DeviceId> folderHolders = _findFolderHolders(task, projects);
    final List<DeviceId> takers = <DeviceId>[
      for (final Runner runner in runners)
        if (runner.deviceId != lostRunnerId &&
            folderHolders.every((DeviceId id) => id == runner.deviceId) &&
            canTakeStep(
              runner: runner,
              target: target,
              place: task.agentPlace,
            ))
          runner.deviceId,
    ];
    if (takers.isEmpty) {
      waitingTaskCount += 1;
    } else {
      movingTaskCount += 1;
      takerIds.addAll(takers);
    }
  }

  return RunnerTakeover(
    movingTaskCount: movingTaskCount,
    waitingTaskCount: waitingTaskCount,
    takerIds: takerIds,
  );
}

bool canTakeStep({
  required Runner runner,
  required RunnerTarget target,
  required AgentPlace place,
}) {
  final bool isReady =
      runner.online &&
      runner.acceptingNewRuns &&
      choosePlace(runner.offers, place) != null;
  if (!isReady) {
    return false;
  }
  return switch (target) {
    AnyFreeRunner() => true,
    SpecificRunner(:final DeviceId deviceId) => runner.deviceId == deviceId,
    RunnerWithLabels(:final List<String> labels) => labels.every(
      runner.labels.contains,
    ),
  };
}

Workflow? _findWorkflow(TaskDoer doer, List<Workflow> workflows) {
  for (final Workflow workflow in workflows) {
    if (doer == WorkflowDoer(workflow.id)) {
      return workflow;
    }
  }
  return null;
}

Set<DeviceId> _findFolderHolders(Task task, List<Project> projects) {
  return <DeviceId>{
    for (final Project project in projects)
      if (project.id == task.projectId)
        for (final Repository repository in project.repositories)
          ?parseLocalFolderAddress(repository.address)?.deviceId,
  };
}
