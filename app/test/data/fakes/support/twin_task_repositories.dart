import 'dart:math';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../../support/random_inputs.dart';
import '../../../support/workflow_repositories.dart';
import '../../node_backed/support/node_backed_harness.dart';
import '../../node_backed/support/simulated_node_replies.dart';
import '../../node_backed/support/simulated_work_node.dart';
import 'startable_drafts.dart';
import 'task_inputs.dart';

typedef TwinTaskRepositories = ({
  FakeTaskRepository fake,
  NodeBackedTaskRepository nodeBacked,
});

typedef TwinTaskIds = ({TaskId fake, TaskId node});

typedef TwinTaskStep = Future<List<TwinTaskIds>> Function(
  Random random,
  TwinTaskRepositories pair,
  List<TwinTaskIds> twins,
);

typedef TwinTaskAgreement = void Function(
  TwinTaskRepositories pair,
  List<TwinTaskIds> twins,
);

TwinTaskRepositories buildTwinTaskRepositories() {
  final SimulatedWorkNode simulated = SimulatedWorkNode(
    thisDeviceId: taskClockDevice.value,
  );
  final NodeBackedJobRepository jobs = NodeBackedJobRepository(
    channel: buildSimulatedChannel(simulated.answer),
    workspaceRepository: buildSingleWorkspaceRepository(),
    clock: FixedClock(taskClockMoment),
  );
  final NodeBackedTaskRepository nodeBacked = NodeBackedTaskRepository(
    clock: const SystemClock(),
    channel: buildSimulatedChannel(simulated.answer),
    workspaceRepository: buildSingleWorkspaceRepository(),
    livePollInterval: Duration.zero,
    jobRepository: jobs,
  );
  final FakeTaskRepository fake = buildTaskRepository(
    tasks: const <Task>[],
    runs: const <Run>[],
    workflows: buildGalleryWorkflowRepository(),
  );
  return (fake: fake, nodeBacked: nodeBacked);
}

TaskDraft randomOneAgentTaskDraft(Random random) {
  final TaskDraft draft = randomTaskDraft(random);
  final AgentKind agent = pickOne(random, AgentKind.values);
  return replaceDraftDoer(draft, OneAgentDoer(agent));
}

bool canRetryLatestRun(TaskRepository repository, TaskId taskId) {
  final List<Run> runs = repository.listRuns(taskId);
  if (runs.isEmpty || runs.any(isRunActive)) {
    return false;
  }
  final RunStatus status = runs.first.status;
  return status == RunStatus.failed || status == RunStatus.cancelled;
}

Future<void> runRandomTwinSequence(
  Random random, {
  required int longestSequence,
  required TwinTaskStep takeStep,
  required TwinTaskAgreement expectAgreement,
}) async {
  final TwinTaskRepositories pair = buildTwinTaskRepositories();
  List<TwinTaskIds> twins = <TwinTaskIds>[];
  final int stepCount = 1 + random.nextInt(longestSequence);

  for (int step = 0; step < stepCount; step += 1) {
    twins = await takeStep(random, pair, twins);
    expectAgreement(pair, twins);
  }
  pair.nodeBacked.dispose();
}
