import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import 'forwarding_task_repository.dart';
import 'forwarding_workflow_repository.dart';
import 'held_save_repositories.dart';

final class OutOfOrderSaves {
  OutOfOrderSaves(this.random);

  final Random random;
  final List<Completer<void>> _waitingSaves = <Completer<void>>[];

  int get waitingCount => _waitingSaves.length;

  Future<Result> holdSave<Result>(HeldSave<Result> save) async {
    final Completer<void> release = Completer<void>();
    _waitingSaves.add(release);
    await release.future;
    return await save();
  }

  void releaseRandomSave() {
    final int position = random.nextInt(_waitingSaves.length);
    _waitingSaves.removeAt(position).complete();
  }
}

final class OutOfOrderTaskRepository extends ForwardingTaskRepository {
  OutOfOrderTaskRepository({required super.stored, required this.saves});

  final OutOfOrderSaves saves;

  @override
  Future<Task> updateTask(TaskId taskId, TaskDraft draft) {
    return saves.holdSave(() => stored.updateTask(taskId, draft));
  }
}

final class OutOfOrderWorkflowRepository extends ForwardingWorkflowRepository {
  OutOfOrderWorkflowRepository({required super.stored, required this.saves});

  final OutOfOrderSaves saves;

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) {
    return saves.holdSave(() => stored.saveWorkflow(workflow));
  }
}
