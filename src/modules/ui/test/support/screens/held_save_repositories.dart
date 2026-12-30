import 'dart:async';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import 'forwarding_task_repository.dart';

typedef HeldSave<Result> = Future<Result> Function();

final class SaveHold {
  Completer<void>? hold;
  int saveCount = 0;

  Future<Result> waitThenSave<Result>(HeldSave<Result> save) async {
    saveCount += 1;
    final Completer<void>? currentHold = hold;
    if (currentHold != null) {
      await currentHold.future;
    }
    return await save();
  }
}

final class HeldTaskRepository extends ForwardingTaskRepository {
  HeldTaskRepository({required super.stored, required this.saveHold});

  final SaveHold saveHold;

  @override
  Future<Task> createTask(TaskDraft draft) {
    return saveHold.waitThenSave(() => stored.createTask(draft));
  }

  @override
  Future<Task> updateTask(TaskId taskId, TaskDraft draft) {
    return saveHold.waitThenSave(() => stored.updateTask(taskId, draft));
  }
}
