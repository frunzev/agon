import 'dart:math';

import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../requirements/gherkin/random_features.dart';
import '../../support/random_inputs.dart';

const Duration _enoughTime = Duration(minutes: 1);

void main() {
  test('test_found_tasks_matches_property_finds_words_in_any_order', () {
    final Random random = seededRandom(210021);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> words = <String>[
        for (int index = 0; index < 3; index += 1) randomWord(random),
      ];
      final List<String> shuffled = List<String>.of(words)..shuffle(random);

      final FoundTasks view = FoundTasks(shuffled.join(' ').toUpperCase());

      expect(view.activity, endsWith(' for “${view.words}”'));
      expect(view.matches('Before ${words.join(' and ')} after'), isTrue);
      expect(view.matches(''), isFalse);
    }
  });

  test('test_read_found_tasks_property_refuses_blank_words', () {
    final Random random = seededRandom(210022);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String blank = ' ' * random.nextInt(5);

      expect(
        () => readFoundTasks(<String, Object?>{'text': blank}),
        throwsFormatException,
      );
    }
  });

  test('test_read_tasks_by_project_property_ignores_other_fields', () {
    final Random random = seededRandom(210023);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonTaskView view = readTasksByProject(<String, Object?>{
        randomWord(random): randomText(random),
      });

      expect(view, isA<TasksByProject>());
    }
  });

  testWidgets('test_show_tasks_property_stays_until_the_user_ends_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210024);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgonStage stage = AgonStage();
      final AgonTaskView view = random.nextBool()
          ? const TasksByProject()
          : FoundTasks(randomWord(random));

      final Future<void> showing = stage.showTasks(view);
      expect(stage.activity, view.activity);
      await tester.pump(_enoughTime);
      await showing;

      expect(stage.taskView, view);
      expect(stage.activity, isNull);
      stage.showAllTasks();
      expect(stage.taskView, isNull);
      stage.dispose();
    }
  });
}
