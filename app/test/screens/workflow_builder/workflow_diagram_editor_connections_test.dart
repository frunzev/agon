import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_edits.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import 'workflow_diagram_editor_bench.dart';

AgentConnection _connectionInto(WorkflowAgent from, WorkflowAgent to) {
  return AgentConnection(
    from: from.id,
    to: to.id,
    condition: null,
    roundLimit: null,
  );
}

Future<AgentConnection> _connectNewStep(
  Random random,
  EditorBench bench,
) async {
  final WorkflowAgent source = pickOne(random, bench.read().agents);
  final WorkflowAgent blank = buildBlankAgent(bench.read());
  await bench.editor.addStep(blank);
  final AgentConnection connection = _connectionInto(source, blank);
  await bench.editor.connect(connection);
  return connection;
}

typedef _NewConnection = ({
  EditorBench bench,
  AgentConnection added,
  int connectionCountBefore,
  List<WorkflowAgent> agentsBefore,
});

Future<_NewConnection> _openBenchWithNewConnection(Random random) async {
  final EditorBench bench = openEditorBench();
  final AgentConnection added = await _connectNewStep(random, bench);
  return (
    bench: bench,
    added: added,
    connectionCountBefore: bench.read().connections.length,
    agentsBefore: bench.read().agents,
  );
}

Future<_NewConnection> _changeNewConnectionToItself(Random random) async {
  final _NewConnection opened = await _openBenchWithNewConnection(random);
  await opened.bench.editor.changeConnection(opened.added);
  return opened;
}

Future<_NewConnection> _removeNewConnection(Random random) async {
  final _NewConnection opened = await _openBenchWithNewConnection(random);
  await opened.bench.editor.removeConnection(opened.added);
  return opened;
}

void main() {
  test('test_connect_property_the_connection_is_added', () async {
    final Random random = seededRandom(7510);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = openEditorBench();

      final AgentConnection connection = await _connectNewStep(random, bench);

      expect(bench.read().connections, contains(connection));
    }
  });

  test('test_connect_property_adds_exactly_one_connection', () async {
    final Random random = seededRandom(7511);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = openEditorBench();
      final int countBefore = bench.read().connections.length;

      await _connectNewStep(random, bench);

      expect(bench.read().connections.length, countBefore + 1);
    }
  });

  test('test_connect_property_refuses_a_step_joined_to_itself', () async {
    final Random random = seededRandom(7512);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EditorBench bench = openEditorBench();
      final Workflow before = bench.read();
      final WorkflowAgent agent = pickOne(random, before.agents);

      expect(
        () => bench.editor.connect(_connectionInto(agent, agent)),
        throwsPeopleFacingRefusal,
      );
      expect(bench.read().connections, before.connections);
    }
  });

  test('test_change_connection_property_the_new_rule_is_kept', () async {
    final Random random = seededRandom(7513);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _NewConnection opened = await _openBenchWithNewConnection(random);
      final AgentConnection changed = AgentConnection(
        from: opened.added.from,
        to: opened.added.to,
        condition: 'passed',
        roundLimit: null,
      );

      await opened.bench.editor.changeConnection(changed);

      expect(findConnection(opened.bench.read(), changed), changed);
    }
  });

  test('test_change_connection_property_keeps_the_count', () async {
    final Random random = seededRandom(7514);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _NewConnection edited = await _changeNewConnectionToItself(random);

      expect(
        edited.bench.read().connections.length,
        edited.connectionCountBefore,
      );
    }
  });

  test('test_change_connection_property_keeps_every_step', () async {
    final Random random = seededRandom(7515);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _NewConnection edited = await _changeNewConnectionToItself(random);

      expect(edited.bench.read().agents, edited.agentsBefore);
    }
  });

  test('test_remove_connection_property_the_connection_is_gone', () async {
    final Random random = seededRandom(7516);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _NewConnection edited = await _removeNewConnection(random);

      expect(edited.bench.read().connections, isNot(contains(edited.added)));
    }
  });

  test('test_remove_connection_property_drops_exactly_one', () async {
    final Random random = seededRandom(7517);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _NewConnection edited = await _removeNewConnection(random);

      expect(
        edited.bench.read().connections.length,
        edited.connectionCountBefore - 1,
      );
    }
  });

  test('test_remove_connection_property_keeps_every_step', () async {
    final Random random = seededRandom(7518);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _NewConnection edited = await _removeNewConnection(random);

      expect(edited.bench.read().agents, edited.agentsBefore);
    }
  });
}
