import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_tasks.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

import '../../support/app_harness.dart';
import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';

const List<String> _scheduleLabels = <String>['Repeat', 'On', 'At'];
const String _titleLabel = 'What should be done?';

Finder _findFieldBlock(String label) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is FormFieldBlock && widget.label == label,
  );
}

AppRoute _randomTaskFormRoute(Random random) {
  return pickOne(random, <AppRoute>[
    const NewTaskRoute(),
    const NewWorkflowTaskRoute(GalleryWorkflowIds.release),
    EditTaskRoute(pickOne(random, galleryTasks).id),
  ]);
}

AppRoute _randomSavableTaskRoute(Random random) {
  return pickOne(random, <AppRoute>[
    const NewTaskRoute(),
    EditTaskRoute(pickOne(random, galleryTasks).id),
  ]);
}

Future<AppNavigation> _openForm(
  WidgetTester tester, {
  required AppRoute route,
  required AppDependencies dependencies,
  required Size size,
}) async {
  final AppNavigation navigation = await pumpApp(
    tester,
    size: size,
    route: SectionRoute(route.section),
    dependencies: dependencies,
  );
  navigation.openRoute(route);
  await pumpFrames(tester);
  return navigation;
}

Future<void> _submit(
  WidgetTester tester, {
  required String title,
  required String actionLabel,
}) async {
  await enterFieldText(tester, label: _titleLabel, text: title);
  await tapVisible(tester, find.text(actionLabel));
  await pumpFrames(tester);
}

Task _findTaskTitled(AppDependencies dependencies, String title) {
  return dependencies.taskRepository.listTasks().singleWhere(
    (Task task) => task.title == title,
  );
}

Size _randomSize(Random random) {
  return pickOne(random, <Size>[phoneSize, desktopSize]);
}

void main() {
  testWidgets('test_task_form_screen_property_has_no_repeat_fields', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(56001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute route = _randomTaskFormRoute(random);

      await _openForm(
        tester,
        route: route,
        dependencies: buildGalleryDependencies(),
        size: _randomSize(random),
      );

      expect(_findFieldBlock(_titleLabel), findsOneWidget);
      for (final String label in _scheduleLabels) {
        expect(_findFieldBlock(label), findsNothing, reason: '$route $label');
      }
    }
  });

  testWidgets('test_save_for_later_property_stores_a_plain_task_not_a_job', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(56002);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AppRoute route = _randomSavableTaskRoute(random);
      final AppNavigation navigation = await _openForm(
        tester,
        route: route,
        dependencies: dependencies,
        size: _randomSize(random),
      );
      final List<Task> jobsBefore = dependencies.jobRepository.listJobs();
      final String title = 'Saved $i ${random.nextInt(1000)}';

      await _submit(tester, title: title, actionLabel: 'Save for later');

      expect(dependencies.jobRepository.listJobs(), jobsBefore);
      expect(_findTaskTitled(dependencies, title).schedule, isNull);
      expect(navigation.routes, <AppRoute>[SectionRoute(route.section)]);
    }
  });

  testWidgets('test_start_now_property_starts_a_plain_task_not_a_job', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(56003);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AppNavigation navigation = await _openForm(
        tester,
        route: const NewTaskRoute(),
        dependencies: dependencies,
        size: _randomSize(random),
      );
      final List<Task> jobsBefore = dependencies.jobRepository.listJobs();
      final String title = 'Started $i ${random.nextInt(1000)}';

      await _submit(tester, title: title, actionLabel: 'Start now');

      expect(dependencies.jobRepository.listJobs(), jobsBefore);
      expect(_findTaskTitled(dependencies, title).schedule, isNull);
      expect(navigation.currentRoute, isA<TaskRunRoute>());
    }
  });

  testWidgets('test_job_form_screen_property_keeps_the_repeat_field', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(56004);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute route = pickOne(random, <AppRoute>[
        const NewJobRoute(),
        EditJobRoute(pickOne(random, galleryJobs).id),
      ]);

      await _openForm(
        tester,
        route: route,
        dependencies: buildGalleryDependencies(),
        size: _randomSize(random),
      );

      expect(_findFieldBlock('Repeat'), findsOneWidget, reason: '$route');
    }
  });
}
