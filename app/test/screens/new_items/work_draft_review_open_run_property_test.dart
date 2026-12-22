import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/new_items/draft_review.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/random_inputs.dart';
import '../support/planned_refusal.dart';
import '../support/shown_task_run_checks.dart';
import 'start_refusing_work_review.dart';
import 'work_draft_support.dart';

Future<Object?> _catchProblem(Future<void> Function() action) async {
  try {
    await action();
  } on Object catch (problem) {
    return problem;
  }
  return null;
}

void main() {
  test('test_start_and_open_run_property_opens_the_run_in_place', () async {
    final Random random = seededRandom(54401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StartRefusingWorkReview scene = buildStartRefusingWorkReview();
      final AppRoute listBelow = scene.navigation.routes.first;

      await scene.review.approve(randomUnscheduledWork(random));

      final TaskId createdId = scene.tasks.createdTasks.single.id;
      expect(scene.navigation.routes, hasLength(2));
      expect(scene.navigation.routes.first, listBelow);
      expectShowsRunOfTask(
        navigation: scene.navigation,
        tasks: scene.tasks,
        taskId: createdId,
      );
    }
  });

  test(
    'test_start_and_open_run_property_finish_retries_the_same_task',
    () async {
      final Random random = seededRandom(54402);

      for (int i = 0; i < propertyIterations; i += 1) {
        final StartRefusingWorkReview scene = buildStartRefusingWorkReview();
        scene.tasks.startProblem = randomExplainedRefusal(random).problem;
        final List<AppRoute> routesBefore = scene.navigation.routes;

        final Object? first = await _catchProblem(
          () => scene.review.approve(randomUnscheduledWork(random)),
        );
        final Object? second = await _catchProblem(
          (first! as UnfinishedApproval).finishApproval,
        );

        final TaskId createdId = scene.tasks.createdTasks.single.id;
        expect(second, isA<UnfinishedApproval>());
        expect(scene.tasks.startAttempts, <TaskId>[createdId, createdId]);
        expect(scene.navigation.routes, routesBefore);
      }
    },
  );

  test(
    'test_start_and_open_run_property_unexplained_is_not_wrapped',
    () async {
      final Random random = seededRandom(54403);

      for (int i = 0; i < propertyIterations; i += 1) {
        final StartRefusingWorkReview scene = buildStartRefusingWorkReview();
        scene.tasks.startProblem = randomExplainedRefusal(random).problem;
        final Object? first = await _catchProblem(
          () => scene.review.approve(randomUnscheduledWork(random)),
        );
        final FormatException unexplained = randomUnexplainedProblem(random);
        scene.tasks.startProblem = unexplained;

        final Object? second = await _catchProblem(
          (first! as UnfinishedApproval).finishApproval,
        );

        expect(second, same(unexplained));
        expect(scene.tasks.createdTasks, hasLength(1));
      }
    },
  );
}
