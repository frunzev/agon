import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/schedule.dart';
import 'package:agent_orchestration/screens/new_items/work_draft_review.dart';
import 'package:agent_orchestration/screens/task_form/task_form.dart';
import 'package:agent_orchestration/screens/task_form/task_form_values.dart';
import 'package:agent_orchestration/widgets/forms/form_action.dart';

import '../../support/random_inputs.dart';
import 'new_item_harness.dart';
import 'random_drafts.dart';
import 'work_draft_form_scene.dart';
import 'work_draft_repeat_support.dart';
import 'work_draft_support.dart';

TaskForm _buildUnpumpedForm(DraftKind kind, DraftedWork work) {
  final AppDependencies dependencies = buildGalleryDependencies();
  final WorkDraftReview review = buildRecordingWorkReview(
    kind: kind,
    dependencies: dependencies,
    navigation: openDraftingNavigation(kind),
    chosenTargets: <RunnerTarget>[],
  );
  final Widget form = review.buildForm(
    work,
    FormCallbackRecorder().buildCallbacks(),
  );
  if (form is! TaskForm) {
    throw StateError('A work review shows the task form, not $form');
  }
  return form;
}

void main() {
  test('test_is_job_property_only_job_forms_offer_repeating_choices', () {
    final Random random = seededRandom(10401);
    for (int i = 0; i < propertyIterations ~/ 4; i += 1) {
      final DraftKind kind = pickOne(random, workDraftKinds);

      final TaskForm form = _buildUnpumpedForm(
        kind,
        randomListedWork(random, kind),
      );

      final bool isJob = kind == DraftKind.job;
      expect(form.repeatChoices.contains(RepeatChoice.none), isFalse);
      expect(form.repeatChoices.toSet(), <RepeatChoice>{
        if (isJob) RepeatChoice.hourly,
        if (isJob) RepeatChoice.daily,
        if (isJob) RepeatChoice.weekly,
      });
    }
  });

  test('test_is_job_property_unscheduled_jobs_start_on_the_design_week', () {
    final Random random = seededRandom(10402);
    for (int i = 0; i < propertyIterations ~/ 4; i += 1) {
      final DraftKind kind = pickOne(random, workDraftKinds);

      final TaskForm form = _buildUnpumpedForm(
        kind,
        randomUnscheduledWork(random),
      );

      final TaskFormValues values = form.initialValues;
      final bool isJob = kind == DraftKind.job;
      expect(values.repeat, isJob ? RepeatChoice.weekly : RepeatChoice.none);
      expect(form.repeatChoices.contains(values.repeat), isJob);
      expect(values.toSchedule() == null, !isJob);
      expect(values.weekday, Weekday.monday);
      expect(values.timeText, defaultScheduleTimeText);
    }
  });

  test('test_is_job_property_only_job_drafts_keep_their_repeat', () {
    final Random random = seededRandom(10403);
    for (int i = 0; i < propertyIterations ~/ 4; i += 1) {
      final DraftKind kind = pickOne(random, workDraftKinds);
      final DraftedWork work = randomScheduledWork(random);

      final TaskForm form = _buildUnpumpedForm(kind, work);

      final bool isJob = kind == DraftKind.job;
      final RepeatChoice expectedRepeat = isJob
          ? describeRepeat(work.schedule)
          : RepeatChoice.none;
      expect(form.initialValues.repeat, expectedRepeat);
      expect(form.repeatChoices.contains(expectedRepeat), isJob);
      expect(form.initialValues.toSchedule() == null, !isJob);
    }
  });

  test('test_work_draft_review_build_form_property_ends_cancel_approve', () {
    final Random random = seededRandom(10404);
    for (int i = 0; i < propertyIterations ~/ 4; i += 1) {
      final DraftKind kind = pickOne(random, workDraftKinds);

      final TaskForm form = _buildUnpumpedForm(
        kind,
        randomListedWork(random, kind),
      );

      final List<FormAction<TaskFormValues>> actions = form.actions;
      expect(actions, hasLength(2));
      expect(actions.first, isA<LeaveFormAction<TaskFormValues>>());
      expect(actions.last, isA<SubmitFormAction<TaskFormValues>>());
    }
  });
}
