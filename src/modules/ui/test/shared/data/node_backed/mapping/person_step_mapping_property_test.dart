import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/person_step_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_branching_json.dart';
import '../../../bridge/support/random_moments.dart';
import '../../../bridge/support/random_typed_values.dart';

node.OpenPersonStep _rebuildNodeStep(
  OpenPersonStep openStep, {
  required WorkspaceId workspaceId,
  required TaskId taskId,
}) {
  return node.OpenPersonStep(
    runId: openStep.runId,
    taskId: taskId,
    workspaceId: workspaceId,
    stepName: openStep.stepName,
    question: openStep.question,
    choices: openStep.choices,
    askedAt: openStep.askedAt,
  );
}

node.OpenPersonStep _randomHostileNodeStep(Random random) {
  return node.OpenPersonStep(
    runId: randomRunId(random),
    taskId: randomTaskId(random),
    workspaceId: randomWorkspaceId(random),
    stepName: randomHostileText(random),
    question: randomHostileText(random),
    choices: randomHostileTexts(random),
    askedAt: random.nextBool() ? null : randomPreciseMoment(random),
  );
}

void main() {
  test('test_map_open_person_step_from_node_property_keeps_every_field', () {
    final Random random = seededRandom(72301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.OpenPersonStep wireStep = _randomHostileNodeStep(random);

      final OpenPersonStep openStep = mapOpenPersonStepFromNode(wireStep);

      expect(openStep.runId, wireStep.runId);
      expect(openStep.stepName, wireStep.stepName);
      expect(openStep.question, wireStep.question);
      expect(openStep.choices, orderedEquals(wireStep.choices));
      expect(openStep.askedAt, wireStep.askedAt);
    }
  });

  test('test_map_open_person_step_from_node_property_round_trips_json', () {
    final Random random = seededRandom(72302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomOpenPersonStepJson(random);
      final node.OpenPersonStep wireStep = node.OpenPersonStep.fromJson(json);

      final OpenPersonStep openStep = mapOpenPersonStepFromNode(wireStep);
      final node.OpenPersonStep rebuilt = _rebuildNodeStep(
        openStep,
        workspaceId: wireStep.workspaceId,
        taskId: wireStep.taskId,
      );

      expect(rebuilt.toJson(), equals(wireStep.toJson()));
    }
  });

  test('test_map_open_person_step_from_node_property_choices_are_frozen', () {
    final Random random = seededRandom(72303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.OpenPersonStep wireStep = _randomHostileNodeStep(random);
      final List<String> choicesBefore = List<String>.of(wireStep.choices);

      final OpenPersonStep openStep = mapOpenPersonStepFromNode(wireStep);

      expect(
        () => openStep.choices.add(randomText(random)),
        throwsUnsupportedError,
      );
      expect(wireStep.choices, orderedEquals(choicesBefore));
      expect(openStep.choices.length, choicesBefore.length);
    }
  });
}
