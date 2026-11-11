import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/schedule.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/job_repository.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/screens/new_items/draft_review.dart';
import 'package:agent_orchestration/screens/task_form/task_form.dart';
import 'package:agent_orchestration/screens/task_form/task_form_options.dart';
import 'package:agent_orchestration/screens/task_form/task_form_values.dart';
import 'package:agent_orchestration/screens/tasks/created_task_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

typedef TaskFormOptionsBuilder = TaskFormOptions Function(
  RunnerTarget chosenTarget,
);

final class WorkDraftReview implements DraftReview {
  const WorkDraftReview({
    required this.kind,
    required this.buildOptions,
    required this.taskRepository,
    required this.jobRepository,
    required this.navigation,
  });

  final DraftKind kind;
  final TaskFormOptionsBuilder buildOptions;
  final TaskRepository taskRepository;
  final JobRepository jobRepository;
  final AppNavigation navigation;

  bool get _isJob => kind == DraftKind.job;

  @override
  Widget buildForm(DraftedItem item, DraftFormCallbacks callbacks) {
    final DraftedWork work = _requireWork(item);
    final TaskFormOptions options = buildOptions(work.runsOn);

    return TaskForm(
      initialValues: _describeInitialValues(work, options),
      options: options,
      repeatChoices: _isJob ? jobRepeatChoices : noRepeatChoices,
      onRouteOpened: navigation.openRoute,
      onChanged: (TaskFormValues values) =>
          _reportReadableWork(values, callbacks),
      actions: buildReviewActions<TaskFormValues>(
        onCancelled: callbacks.onCancelled,
        onApproved: (TaskFormValues values) =>
            callbacks.onApproved(values.toDraftedWork()),
      ),
    );
  }

  @override
  Future<void> approve(DraftedItem item) async {
    final AppRoute savedForm = navigation.currentRoute;
    final DraftedWork work = _requireWork(item);
    if (_isJob) {
      await _createJob(work);
      navigation.closeSavedForm(savedForm: savedForm);
      return;
    }

    final Task task = await taskRepository.createTask(work.toTaskDraft());
    await _startAndOpenRun(taskId: task.id, savedForm: savedForm);
  }

  TaskFormValues _describeInitialValues(
    DraftedWork work,
    TaskFormOptions options,
  ) {
    final TaskFormValues draftedValues = TaskFormValues.fromDraftedWork(
      work: work,
      options: options,
      unscheduledRepeat: RepeatChoice.weekly,
    );
    if (_isJob) {
      return draftedValues;
    }
    return draftedValues.copyWith(repeat: RepeatChoice.none);
  }

  Future<Task> _createJob(DraftedWork work) {
    final Schedule? schedule = work.schedule;
    if (schedule == null) {
      throw PeopleFacingRefusal('The job ${work.title} has no schedule');
    }
    return jobRepository.createJob(
      JobDraft(task: work.toTaskDraft(), schedule: schedule),
    );
  }

  Future<void> _startAndOpenRun({
    required TaskId taskId,
    required AppRoute savedForm,
  }) async {
    final Run run;
    try {
      run = await startCreatedTask(
        taskRepository: taskRepository,
        taskId: taskId,
      );
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      throw UnfinishedApproval(
        explanation,
        finishApproval: () =>
            _startAndOpenRun(taskId: taskId, savedForm: savedForm),
      );
    }
    navigation.replaceSavedForm(
      savedForm: savedForm,
      destination: TaskRunRoute(run.id),
    );
  }

  void _reportReadableWork(
    TaskFormValues values,
    DraftFormCallbacks callbacks,
  ) {
    final bool isTimeReadable = values.describeTimeProblem() == null;
    if (isTimeReadable) {
      callbacks.onChanged(values.toDraftedWork());
    }
  }

  DraftedWork _requireWork(DraftedItem item) {
    if (item is! DraftedWork) {
      throw ArgumentError.value(item, 'item', 'Not a task or job draft');
    }
    return item;
  }
}
