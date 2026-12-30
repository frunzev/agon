import 'dart:math';

import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const List<String> _otherLabels = <String>['Details', 'Project', 'Runs on'];
const Duration _enoughTime = Duration(minutes: 1);

AgonWork _randomWork(Random random) {
  return AgonWork(
    kind: pickOne(random, AgonItemKind.values),
    heading: 'New task',
    fields: <ItemField>[
      if (random.nextBool())
        ItemField(
          label: pickOne(random, const <String>['Title', 'Name']),
          text: randomText(random),
        ),
      for (final String label in _otherLabels)
        if (random.nextBool())
          ItemField(label: label, text: randomText(random)),
    ],
    steps: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
  );
}

void main() {
  test('test_other_fields_property_all_fields_but_the_name', () {
    final Random random = seededRandom(90601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonWork work = _randomWork(random);
      final int nameCount = work.name == null ? 0 : 1;

      expect(work.otherFields.length + nameCount, work.fields.length);
      expect(work.name, nameCount == 0 ? isNull : work.fields.first.text);
      for (final ItemField field in work.otherFields) {
        expect(_otherLabels, contains(field.label));
      }
    }
  });

  testWidgets('test_play_property_tells_each_field_and_then_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgonWork work = _randomWork(random);
      final AgonStage stage = AgonStage();
      final Set<String?> activities = <String?>{};
      stage.addListener(() => activities.add(stage.activity));

      final Future<void> playing = stage.play(work);
      await tester.pump(_enoughTime);
      for (int step = 0; step < work.fields.length; step += 1) {
        await tester.pump(_enoughTime);
      }
      await playing;

      expect(activities, <String?>{
        for (final ItemField field in work.fields)
          describeFieldWriting(field.label),
        null,
      });
      expect(stage.activity, isNull);
      expect(stage.work!.fields, work.fields);
      stage.dispose();
    }
  });

  testWidgets('test_stop_carrying_out_property_playing_ends_refused', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90604);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonWork work = _randomWork(random);
      final AgonStage stage = AgonStage()..startCarryingOut();
      expect(stage.isCarryingOut, isTrue);

      final Future<void> ending = expectLater(
        stage.play(work),
        work.fields.isEmpty ? completes : throwsA(isA<PeopleFacingRefusal>()),
      );
      stage.stopCarryingOut();
      expect(stage.isCarryingOut, isFalse);
      await tester.pump(_enoughTime);
      await ending;

      stage.finishCarryingOut();
      expect(stage.isStopped, isFalse);
      expect(stage.activity, isNull);
    }
  });
}
