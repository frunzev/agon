import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_workspaces.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/schedule.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/new_items/new_item_texts.dart';
import 'package:agent_orchestration/screens/shared/approval_policy_field.dart';
import 'package:agent_orchestration/screens/task_form/agent_place_field.dart';
import 'package:agent_orchestration/screens/task_form/schedule_fields.dart';
import 'package:agent_orchestration/screens/task_form/task_skills_field.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import 'support/random_work_form_pumps.dart';
import 'work_draft_form_scene.dart';
import 'work_draft_repeat_support.dart';
import 'work_draft_support.dart';

const String _deletedProjectLabel = 'Deleted project';

T _readSelected<T>(WidgetTester tester) {
  final SelectField<T> field = tester.widget(
    find.byWidgetPredicate((Widget widget) => widget is SelectField<T>),
  );
  return field.value;
}

void _expectShownSchedule(WidgetTester tester, Schedule? schedule) {
  if (schedule == null) {
    expect(find.byType(ScheduleFields), findsNothing);
    expect(findFieldInput(workTimeLabel), findsNothing);
    return;
  }

  final ScheduleFields fields = tester.widget(find.byType(ScheduleFields));
  expect(fields.repeat, describeRepeat(schedule));
  switch (schedule) {
    case HourlySchedule():
      expect(findFieldInput(workTimeLabel), findsNothing);
    case DailySchedule(:final ScheduleTime at):
      expect(
        readWorkFieldText(tester, workTimeLabel),
        formatScheduleClock(at),
      );
    case WeeklySchedule(:final Weekday on, :final ScheduleTime at):
      expect(fields.weekday, on);
      expect(
        readWorkFieldText(tester, workTimeLabel),
        formatScheduleClock(at),
      );
  }
}

String _describeShownProjectName(WorkFormScene scene) {
  final ProjectId shownProjectId = scene.shownWork.projectId!;
  for (final Project project in galleryProjects) {
    if (project.id == shownProjectId) {
      return project.name;
    }
  }
  return _deletedProjectLabel;
}

void _expectShownWorkFields(WidgetTester tester, WorkFormScene scene) {
  final DraftedWork work = scene.work;
  final DraftedWork shown = scene.shownWork;
  final TaskSkillsField skills = tester.widget(find.byType(TaskSkillsField));
  final AgentPlaceField place = tester.widget(find.byType(AgentPlaceField));
  final ApprovalPolicyField approval = tester.widget(
    find.byType(ApprovalPolicyField),
  );
  final String projectName = _describeShownProjectName(scene);

  expect(readWorkFieldText(tester, workTitleLabel), work.title);
  expect(readWorkFieldText(tester, workDetailsLabel), work.details);
  expect(_readSelected<ProjectId>(tester), shown.projectId);
  expect(_readSelected<TaskDoer>(tester), shown.doer);
  expect(_readSelected<RunnerTarget>(tester), work.runsOn);
  expect(place.place, work.agentPlace);
  expect(skills.skillIds, work.skills);
  expect(skills.usesAutomaticSkills, work.usesAutomaticSkills);
  expect(approval.selected, work.approvalPolicy);
  _expectShownSchedule(tester, shown.schedule);

  expect(find.text(projectName), findsWidgets);
  for (final String skillName in listSkillNames(scene.dependencies, work)) {
    expect(find.text(skillName), findsWidgets);
  }
}

void main() {
  testWidgets('test_work_draft_review_build_form_property_shows_every_field', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10405);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkFormScene scene = await pumpRandomHostileWorkForm(
        tester,
        random,
      );

      _expectShownWorkFields(tester, scene);
      expect(tester.takeException(), isNull, reason: 'round $i');
    }
  });

  testWidgets(
    'test_work_draft_review_build_form_property_approve_hands_back_shown',
    (WidgetTester tester) async {
      final Random random = seededRandom(10406);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final WorkFormScene scene = await pumpRandomHostileWorkForm(
          tester,
          random,
        );

        await tapReviewAction(tester, approveLabel);

        expect(scene.recorder.cancelCount, 0);
        if (scene.hasDeletedChoice) {
          expect(scene.recorder.approvedItems, isEmpty);
          continue;
        }
        expect(scene.recorder.approvedItems, hasLength(1));
        expectSameWork(scene.recorder.approvedItems.single, scene.shownWork);
      }
    },
  );

  testWidgets(
    'test_work_draft_review_build_form_property_cancel_only_leaves',
    (WidgetTester tester) async {
      final Random random = seededRandom(10407);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final WorkFormScene scene = await pumpRandomHostileWorkForm(
          tester,
          random,
        );

        await tapReviewAction(tester, cancelReviewLabel);

        expect(scene.recorder.cancelCount, 1);
        expect(scene.recorder.approvedItems, isEmpty);
        expect(scene.recorder.changedItems, isEmpty);
      }
    },
  );

  testWidgets(
    'test_work_draft_review_build_form_property_refusals_are_shown',
    (WidgetTester tester) async {
      final Random random = seededRandom(10408);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final DraftKind kind = pickOne(random, workDraftKinds);
        final String explanation = 'Refused ${randomWordPhrase(random)}'
            .trim();
        final WorkFormScene scene = await pumpWorkForm(
          tester,
          random: random,
          kind: kind,
          work: randomHostileWork(random, kind),
        );
        scene.recorder.approvalProblem = PeopleFacingRefusal(explanation);

        await tapReviewAction(tester, approveLabel);

        final Matcher shownRefusal = scene.hasDeletedChoice
            ? findsNothing
            : findsOneWidget;
        expect(find.text('$approveLabel did not work'), shownRefusal);
        expect(find.text(explanation), shownRefusal);
        expect(tester.takeException(), isNull);
      }
    },
  );
}
