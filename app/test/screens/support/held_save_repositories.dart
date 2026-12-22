import 'dart:async';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/task.dart';

import 'forwarding_library_repositories.dart';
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

final class HeldRuleRepository extends ForwardingRuleRepository {
  HeldRuleRepository({required super.stored, required this.saveHold});

  final SaveHold saveHold;

  @override
  Future<Rule> createRule(RuleDraft draft) {
    return saveHold.waitThenSave(() => stored.createRule(draft));
  }

  @override
  Future<Rule> updateRule(RuleId ruleId, RuleDraft draft) {
    return saveHold.waitThenSave(() => stored.updateRule(ruleId, draft));
  }
}

final class HeldJobRepository extends ForwardingJobRepository {
  HeldJobRepository({required super.stored, required this.saveHold});

  final SaveHold saveHold;

  @override
  Future<Task> createJob(JobDraft draft) {
    return saveHold.waitThenSave(() => stored.createJob(draft));
  }

  @override
  Future<Task> updateJob(TaskId jobId, JobDraft draft) {
    return saveHold.waitThenSave(() => stored.updateJob(jobId, draft));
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
