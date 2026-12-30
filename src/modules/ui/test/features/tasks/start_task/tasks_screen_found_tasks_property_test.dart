import 'dart:math';

import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/agon/agon_typing.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'opened_random_tasks_pages.dart';
import 'tasks_screen_scene.dart';

const String _nothingFoundText = 'No task has these words in its title.';

Future<void> _searchTasks(
  WidgetTester tester,
  AgonStage stage,
  String words,
) async {
  final Future<void> showing = stage.showTasks(FoundTasks(words));
  await tester.pump(measureTyping(words));
  await showing;
  await tester.pump();
}

void main() {
  testWidgets('test_tasks_screen_found_tasks_property_says_when_none_match', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116209);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedTasksPage opened = await openRandomTasksPage(tester, random);
      final AgonStage stage = opened.scene.dependencies.agonStage;
      final List<Task> listed = opened.scene.tasks.listTasks();
      if (listed.isEmpty) {
        continue;
      }
      final String title = pickOne(random, listed).title;

      await _searchTasks(tester, stage, title);
      expect(readTaskRowTitles(tester), contains(title));
      expect(find.text(_nothingFoundText), findsNothing);

      await _searchTasks(tester, stage, '$title missing-$i');
      expect(readTaskRowTitles(tester), isEmpty);
      expect(find.text(_nothingFoundText), findsOneWidget);

      stage.showAllTasks();
      await tester.pump();
      expect(readTaskRowTitles(tester), hasLength(listed.length));
    }
  });
}
