import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../support/random_inputs.dart';
import '../node_backed/support/node_backed_harness.dart';
import 'support/startable_drafts.dart';
import 'support/twin_task_repositories.dart';

const int _sequenceIterations = 40;
const int _longestSequence = 16;

typedef _RunView = ({int number, bool isActive});

TaskDraft _randomSharedDoerDraft(Random random) {
  return replaceDraftDoer(
    randomTaskDraft(random),
    const OneAgentDoer(AgentKind.claudeCode),
  );
}

List<_RunView> _describeRuns(TaskRepository repository, TaskId taskId) {
  return <_RunView>[
    for (final Run run in repository.listRuns(taskId))
      (number: run.number, isActive: isRunActive(run)),
  ];
}

Future<TwinTaskIds> _createTwin(
  Random random,
  TwinTaskRepositories pair,
) async {
  final TaskDraft draft = _randomSharedDoerDraft(random);
  final Task fromFake = await pair.fake.createTask(draft);
  final Task fromNode = await pair.nodeBacked.createTask(draft);
  return (fake: fromFake.id, node: fromNode.id);
}

Future<void> _startOrCancel(
  TwinTaskRepositories pair,
  TwinTaskIds twin,
) async {
  final List<Run> fakeRuns = pair.fake.listRuns(twin.fake);
  final bool isBusy = fakeRuns.any(isRunActive);
  if (isBusy) {
    await pair.fake.cancelRun(fakeRuns.first.id);
    final RunId nodeRunId = pair.nodeBacked.listRuns(twin.node).first.id;
    await pair.nodeBacked.cancelRun(nodeRunId);
    return;
  }
  await pair.fake.startTask(twin.fake);
  await pair.nodeBacked.startTask(twin.node);
}

Future<({Run fake, Run node})> _retryLatest(
  TwinTaskRepositories pair,
  TwinTaskIds twin,
) async {
  final RunId fakeRunId = pair.fake.listRuns(twin.fake).first.id;
  final RunId nodeRunId = pair.nodeBacked.listRuns(twin.node).first.id;
  final Run fromFake = await pair.fake.retryRun(fakeRunId);
  final Run fromNode = await pair.nodeBacked.retryRun(nodeRunId);
  expect(fromFake.id, fakeRunId);
  expect(fromNode.id, nodeRunId);
  return (fake: fromFake, node: fromNode);
}

Future<List<TwinTaskIds>> _takeRandomStep(
  Random random,
  TwinTaskRepositories pair,
  List<TwinTaskIds> twins,
) async {
  if (twins.isEmpty || random.nextInt(4) == 0) {
    return <TwinTaskIds>[...twins, await _createTwin(random, pair)];
  }
  final TwinTaskIds twin = pickOne(random, twins);
  if (canRetryLatestRun(pair.fake, twin.fake) && random.nextBool()) {
    await _retryLatest(pair, twin);
  } else {
    await _startOrCancel(pair, twin);
  }
  return twins;
}

void _expectSameRuns(TwinTaskRepositories pair, List<TwinTaskIds> twins) {
  for (final TwinTaskIds twin in twins) {
    expect(
      _describeRuns(pair.fake, twin.fake),
      _describeRuns(pair.nodeBacked, twin.node),
    );
  }
}

void main() {
  test('test_next_run_number_property_numbers_runs_like_the_node', () async {
    final Random random = seededRandom(68501);

    for (int i = 0; i < _sequenceIterations; i += 1) {
      await runRandomTwinSequence(
        random,
        longestSequence: _longestSequence,
        takeStep: _takeRandomStep,
        expectAgreement: _expectSameRuns,
      );
    }
  });

  test('test_retry_run_property_keeps_the_run_like_the_node', () async {
    final Random random = seededRandom(68502);

    for (int i = 0; i < _sequenceIterations; i += 1) {
      final TwinTaskRepositories pair = buildTwinTaskRepositories();
      final TwinTaskIds twin = await _createTwin(random, pair);
      await _startOrCancel(pair, twin);
      await _startOrCancel(pair, twin);
      final int runCountBefore = pair.fake.listRuns(twin.fake).length;

      final ({Run fake, Run node}) retried = await _retryLatest(pair, twin);

      expect(retried.fake.number, retried.node.number);
      expect(isRunActive(retried.fake), isRunActive(retried.node));
      expect(pair.fake.listRuns(twin.fake).length, runCountBefore);
      expect(pair.nodeBacked.listRuns(twin.node).length, runCountBefore);
      pair.nodeBacked.dispose();
    }
  });

  test('test_start_task_property_first_runs_are_number_one_like_the_'
      'node', () async {
    final Random random = seededRandom(68503);

    for (int i = 0; i < _sequenceIterations; i += 1) {
      final TwinTaskRepositories pair = buildTwinTaskRepositories();
      final int taskCount = 1 + random.nextInt(_longestSequence ~/ 4);
      final List<TwinTaskIds> twins = <TwinTaskIds>[];

      for (int index = 0; index < taskCount; index += 1) {
        final TwinTaskIds twin = await _createTwin(random, pair);
        twins.add(twin);
        await _startOrCancel(pair, twin);
      }

      for (final TwinTaskIds twin in twins) {
        expect(pair.fake.listRuns(twin.fake).single.number, 1);
      }
      _expectSameRuns(pair, twins);
      pair.nodeBacked.dispose();
    }
  });
}
