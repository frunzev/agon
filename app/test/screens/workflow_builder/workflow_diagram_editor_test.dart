import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_edits.dart';

import '../../support/random_inputs.dart';
import 'workflow_diagram_editor_bench.dart';

const double _largestCanvasOffset = 2000;

CanvasPosition _randomPosition(Random random) {
  return CanvasPosition(
    horizontal: random.nextDouble() * _largestCanvasOffset,
    vertical: random.nextDouble() * _largestCanvasOffset,
  );
}

typedef _PickedStep = ({
  EditorBench bench,
  Workflow before,
  WorkflowAgent agent,
});

_PickedStep _openBenchWithPickedStep(Random random) {
  final EditorBench bench = openEditorBench();
  final Workflow before = bench.read();
  final WorkflowAgent agent = pickOne(random, before.agents);
  return (bench: bench, before: before, agent: agent);
}

Future<_PickedStep> _removeRandomStep(Random random) async {
  final _PickedStep picked = _openBenchWithPickedStep(random);
  await picked.bench.editor.removeAgent(picked.agent.id);
  return picked;
}

List<WorkflowAgent> _othersThan(Workflow workflow, WorkflowAgentId agentId) {
  final List<WorkflowAgent> others = <WorkflowAgent>[];
  for (final WorkflowAgent agent in workflow.agents) {
    if (agent.id != agentId) {
      others.add(agent);
    }
  }
  return others;
}

void main() {
  test('test_add_step_property_the_blank_step_joins_once', () async {
    final Random random = seededRandom(7501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = openEditorBench();
      final Workflow before = bench.read();
      final WorkflowAgent blank = random.nextBool()
          ? buildBlankAgent(before)
          : buildBlankPersonStep(before);

      await bench.editor.addStep(blank);

      final Workflow after = bench.read();
      expect(after.agents.length, before.agents.length + 1);
      expect(after.findAgent(blank.id), blank);
    }
  });

  test('test_add_step_property_leaves_the_other_steps_alone', () async {
    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = openEditorBench();
      final Workflow before = bench.read();
      final WorkflowAgent blank = buildBlankAgent(before);

      await bench.editor.addStep(blank);

      final Workflow after = bench.read();
      expect(_othersThan(after, blank.id), before.agents);
      expect(after.connections, before.connections);
    }
  });

  test('test_add_step_property_repeated_steps_all_stay', () async {
    final Random random = seededRandom(7503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = openEditorBench();
      final int countBefore = bench.read().agents.length;
      final int stepCount = 1 + random.nextInt(4);

      for (int j = 0; j < stepCount; j += 1) {
        await bench.editor.addStep(buildBlankAgent(bench.read()));
      }

      final Set<WorkflowAgentId> ids = <WorkflowAgentId>{
        for (final WorkflowAgent agent in bench.read().agents) agent.id,
      };
      expect(ids, hasLength(countBefore + stepCount));
    }
  });

  test('test_change_agent_property_the_new_settings_are_kept', () async {
    final Random random = seededRandom(7504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = _openBenchWithPickedStep(random);
      final WorkflowAgent changed = picked.agent.copyWith(
        task: 'task ${randomWordPhrase(random)}',
        kind: pickOne(random, AgentKind.values),
      );

      await picked.bench.editor.changeAgent(changed);

      expect(picked.bench.read().findAgent(picked.agent.id), changed);
    }
  });

  test('test_change_agent_property_other_steps_stay', () async {
    final Random random = seededRandom(7505);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = _openBenchWithPickedStep(random);

      await picked.bench.editor.changeAgent(
        picked.agent.copyWith(task: 'other'),
      );

      final Workflow after = picked.bench.read();
      expect(
        _othersThan(after, picked.agent.id),
        _othersThan(picked.before, picked.agent.id),
      );
      expect(after.agents.length, picked.before.agents.length);
    }
  });

  test('test_change_agent_property_keeps_every_connection', () async {
    final Random random = seededRandom(7506);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = _openBenchWithPickedStep(random);

      await picked.bench.editor.changeAgent(
        picked.agent.copyWith(name: 'renamed-$i'),
      );

      expect(picked.bench.read().connections, picked.before.connections);
    }
  });

  test('test_move_agent_property_lands_where_dropped', () async {
    final Random random = seededRandom(7507);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = _openBenchWithPickedStep(random);
      final CanvasPosition position = _randomPosition(random);

      await picked.bench.editor.moveAgent(picked.agent.id, position);

      expect(
        picked.bench.read().findAgent(picked.agent.id).position,
        position,
      );
    }
  });

  test('test_move_agent_property_other_steps_do_not_move', () async {
    final Random random = seededRandom(7508);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = _openBenchWithPickedStep(random);

      await picked.bench.editor.moveAgent(
        picked.agent.id,
        _randomPosition(random),
      );

      expect(
        _othersThan(picked.bench.read(), picked.agent.id),
        _othersThan(picked.before, picked.agent.id),
      );
    }
  });

  test('test_move_agent_property_moving_back_restores_the_design', () async {
    final Random random = seededRandom(7509);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = _openBenchWithPickedStep(random);
      final CanvasPosition start = picked.agent.position;

      await picked.bench.editor.moveAgent(
        picked.agent.id,
        _randomPosition(random),
      );
      await picked.bench.editor.moveAgent(picked.agent.id, start);

      expect(hasSameDesign(picked.bench.read(), picked.before), isTrue);
    }
  });

  test('test_remove_agent_property_the_step_is_gone', () async {
    final Random random = seededRandom(7519);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = await _removeRandomStep(random);

      expect(picked.bench.read().findAgentIfPresent(picked.agent.id), isNull);
    }
  });

  test('test_remove_agent_property_no_connection_touches_it', () async {
    final Random random = seededRandom(7520);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = await _removeRandomStep(random);

      for (final AgentConnection connection
          in picked.bench.read().connections) {
        expect(connection.from, isNot(picked.agent.id));
        expect(connection.to, isNot(picked.agent.id));
      }
    }
  });

  test('test_remove_agent_property_keeps_the_other_steps', () async {
    final Random random = seededRandom(7521);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PickedStep picked = await _removeRandomStep(random);

      expect(
        picked.bench.read().agents,
        _othersThan(picked.before, picked.agent.id),
      );
    }
  });

  test('test_workflow_diagram_editor_property_edits_one_workflow', () async {
    final Random random = seededRandom(7522);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = EditorBench();
      final Workflow untouched = bench.read();
      final WorkflowAgent agent = pickOne(random, untouched.agents);

      await bench.editor.moveAgent(agent.id, _randomPosition(random));

      expect(bench.read(), same(untouched));
    }
  });
}
