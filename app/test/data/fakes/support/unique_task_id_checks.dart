import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';

void expectTaskIdsAreUnique(FakeTaskRepository repository) {
  final List<Task> everything = repository.listTasksAndJobs();
  final Set<TaskId> ids = <TaskId>{
    for (final Task task in everything) task.id,
  };
  expect(ids.length, everything.length);
}
