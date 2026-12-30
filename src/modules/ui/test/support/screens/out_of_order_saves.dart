import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

import '../app_harness.dart';
import 'forwarding_task_repository.dart';
import 'forwarding_workflow_repository.dart';
import 'held_save_repositories.dart';

final class OutOfOrderSaves {
  OutOfOrderSaves(this.random);

  final Random random;
  final List<Completer<void>> _waitingSaves = <Completer<void>>[];
  int startOrSignCount = 0;
  Workflow? lastSavedWorkflow;
  Workflow? signedWorkflow;

  int get waitingCount => _waitingSaves.length;

  Future<Result> holdSave<Result>(HeldSave<Result> save) async {
    final Completer<void> release = Completer<void>();
    _waitingSaves.add(release);
    await release.future;
    return await save();
  }

  void releaseRandomSave() => _takeRandomSave().complete();

  void refuseRandomSave(String reason) {
    _takeRandomSave().completeError(PeopleFacingRefusal(reason));
  }

  Completer<void> _takeRandomSave() {
    return _waitingSaves.removeAt(random.nextInt(_waitingSaves.length));
  }
}

AppDependencies holdSettingSaves(
  AppDependencies stored,
  OutOfOrderSaves saves,
) {
  return replaceRepositories(
    stored,
    taskRepository: OutOfOrderTaskRepository(
      stored: stored.taskRepository,
      saves: saves,
    ),
    workflowRepository: OutOfOrderWorkflowRepository(
      stored: stored.workflowRepository,
      saves: saves,
    ),
  );
}

final class OutOfOrderTaskRepository extends ForwardingTaskRepository {
  OutOfOrderTaskRepository({required super.stored, required this.saves});

  final OutOfOrderSaves saves;

  @override
  Future<Task> updateTask(TaskId taskId, TaskDraft draft) {
    return saves.holdSave(() => stored.updateTask(taskId, draft));
  }

  @override
  Future<Run> startTask(TaskId taskId) {
    saves.startOrSignCount += 1;
    return super.startTask(taskId);
  }
}

final class OutOfOrderWorkflowRepository extends ForwardingWorkflowRepository {
  OutOfOrderWorkflowRepository({required super.stored, required this.saves});

  final OutOfOrderSaves saves;

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) {
    return saves.holdSave(() async {
      final Workflow saved = await stored.saveWorkflow(workflow);
      saves.lastSavedWorkflow = saved;
      return saved;
    });
  }

  @override
  Future<Workflow> signWorkflow(Workflow shown) {
    saves
      ..startOrSignCount += 1
      ..signedWorkflow = shown;
    return super.signWorkflow(shown);
  }
}
