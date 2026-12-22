import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../support/random_inputs.dart';
import 'support/refusals.dart';
import 'support/twin_task_repositories.dart';

const int _sequenceIterations = 30;
const int _longestSequence = 14;

typedef _TaskView = ({String title, String details, String status, bool busy});

bool _refusesWithAnyError(Object error) => true;

_TaskView _describe(TaskRepository repository, TaskId taskId) {
  final Task task = repository.findTask(taskId);
  return (
    title: task.title,
    details: task.details,
    status: task.status.name,
    busy: repository.listRuns(taskId).any(isRunActive),
  );
}

bool _isBusy(TaskRepository repository, TaskId taskId) {
  return repository.listRuns(taskId).any(isRunActive);
}

Future<List<TwinTaskIds>> _takeStep(
  Random random,
  TwinTaskRepositories pair,
  List<TwinTaskIds> twins,
) async {
  if (twins.isEmpty || random.nextInt(4) == 0) {
    final TaskDraft draft = randomOneAgentTaskDraft(random);
    final Task fromFake = await pair.fake.createTask(draft);
    final Task fromNode = await pair.nodeBacked.createTask(draft);
    return <TwinTaskIds>[...twins, (fake: fromFake.id, node: fromNode.id)];
  }

  final TwinTaskIds twin = pickOne(random, twins);
  switch (random.nextInt(4)) {
    case 0:
      final TaskDraft draft = randomOneAgentTaskDraft(random);
      await pair.fake.updateTask(twin.fake, draft);
      await pair.nodeBacked.updateTask(twin.node, draft);
    case 1:
      if (_isBusy(pair.fake, twin.fake)) {
        await pair.fake.cancelRun(pair.fake.listRuns(twin.fake).first.id);
        await pair.nodeBacked.cancelRun(
          pair.nodeBacked.listRuns(twin.node).first.id,
        );
      } else {
        await pair.fake.startTask(twin.fake);
        await pair.nodeBacked.startTask(twin.node);
      }
    case 2:
      if (canRetryLatestRun(pair.fake, twin.fake)) {
        await pair.fake.retryRun(pair.fake.listRuns(twin.fake).first.id);
        await pair.nodeBacked.retryRun(
          pair.nodeBacked.listRuns(twin.node).first.id,
        );
      }
    default:
      final bool isFakeRefused = await isRefused(
        () => pair.fake.deleteTask(twin.fake),
        isRefusal: _refusesWithAnyError,
      );
      final bool isNodeRefused = await isRefused(
        () => pair.nodeBacked.deleteTask(twin.node),
        isRefusal: _refusesWithAnyError,
      );
      expect(isFakeRefused, isNodeRefused);
      if (!isFakeRefused) {
        return <TwinTaskIds>[
          for (final TwinTaskIds kept in twins)
            if (kept != twin) kept,
        ];
      }
  }
  return twins;
}

void _expectSameTasks(TwinTaskRepositories pair, List<TwinTaskIds> twins) {
  expect(pair.fake.listTasks().length, twins.length);
  expect(pair.nodeBacked.listTasks().length, twins.length);
  for (final TwinTaskIds twin in twins) {
    expect(
      _describe(pair.fake, twin.fake),
      _describe(pair.nodeBacked, twin.node),
    );
  }
}

void main() {
  test('test_fake_task_repository_property_work_agrees_with_the_node_'
      'backed_repository', () async {
    final Random random = seededRandom(67301);

    for (int i = 0; i < _sequenceIterations; i += 1) {
      await runRandomTwinSequence(
        random,
        longestSequence: _longestSequence,
        takeStep: _takeStep,
        expectAgreement: _expectSameTasks,
      );
    }
  });
}
