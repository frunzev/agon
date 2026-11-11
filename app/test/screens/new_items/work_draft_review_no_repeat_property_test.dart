import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

import '../../support/random_inputs.dart';
import '../../support/random_schedules.dart';
import 'random_drafts.dart';
import 'work_draft_form_scene.dart';
import 'work_draft_support.dart';

const List<String> _scheduleLabels = <String>['Repeat', 'On', 'At'];

Finder _findFieldBlock(String label) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is FormFieldBlock && widget.label == label,
  );
}

DraftedWork _randomTaskDraftWithSchedule(Random random) {
  final DraftedWork work = randomListedWork(random, DraftKind.task);
  return rebuildWork(
    work,
    title: work.title,
    projectId: work.projectId,
    schedule: random.nextBool() ? randomSchedule(random) : null,
  );
}

void main() {
  testWidgets('test_build_form_property_task_review_has_no_repeat_fields', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(57001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DraftKind kind = pickOne(random, workDraftKinds);
      final DraftedWork work = kind == DraftKind.task
          ? _randomTaskDraftWithSchedule(random)
          : randomListedWork(random, kind);

      await pumpWorkForm(tester, random: random, kind: kind, work: work);

      final Matcher repeatShown = kind == DraftKind.job
          ? findsOneWidget
          : findsNothing;
      expect(_findFieldBlock('Repeat'), repeatShown, reason: '$kind');
      if (kind == DraftKind.task) {
        for (final String label in _scheduleLabels) {
          expect(_findFieldBlock(label), findsNothing);
        }
      }
    }
  });

  testWidgets('test_build_form_property_task_review_reports_no_schedule', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(57002);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DraftedWork work = _randomTaskDraftWithSchedule(random);
      final WorkFormScene scene = await pumpWorkForm(
        tester,
        random: random,
        kind: DraftKind.task,
        work: work,
      );

      await tester.enterText(
        find.byType(TextField).first,
        'Edited ${work.title}',
      );
      await tester.pump();

      final DraftedItem changed = scene.recorder.changedItems.last;
      expect((changed as DraftedWork).schedule, isNull);
      expect(scene.shownWork.schedule, isNull);
    }
  });

  test('test_approve_property_task_draft_never_becomes_a_job', () async {
    final Random random = seededRandom(57003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ApprovalScene scene = setUpWorkApproval(DraftKind.task);
      final List<Task> jobsBefore = scene.dependencies.jobRepository
          .listJobs();
      final DraftedWork work = _randomTaskDraftWithSchedule(random);

      await scene.review.approve(work);

      final Task created = findOnlyNewWork(
        scene.dependencies,
        scene.idsBefore,
      );
      expect(created.schedule, isNull);
      expect(scene.dependencies.jobRepository.listJobs(), jobsBefore);
      expect(scene.navigation.currentRoute, isA<TaskRunRoute>());
    }
  });
}
