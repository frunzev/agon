import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/random_diagram_layouts.dart';

typedef _BuiltWidget = ({Widget widget, List<Object?> inputs});
typedef _BuildWithKey = _BuiltWidget Function(Random random, Key? key);
typedef _ReadFields = List<Object?> Function(Widget widget);
typedef _IsOwnState = bool Function(Object state);

final class _WidgetCase {
  const _WidgetCase({
    required this.typeName,
    required this.build,
    required this.readFields,
    required this.isOwnState,
  });

  final String typeName;
  final _BuildWithKey build;
  final _ReadFields readFields;
  final _IsOwnState? isOwnState;
}

bool _isReadOnlyDiagramState(Object state) {
  return state is State<ReadOnlyWorkflowDiagram>;
}

_BuiltWidget _buildReadOnlyDiagram(Random random, Key? key) {
  final Workflow workflow = randomDiagramWorkflow(random);
  final List<DiagramEdge> edges = describeSavedEdges(workflow);
  final List<DiagramNode> nodes = <DiagramNode>[];
  return (
    widget: ReadOnlyWorkflowDiagram(key: key, nodes: nodes, edges: edges),
    inputs: <Object?>[nodes, edges],
  );
}

List<Object?> _readReadOnlyDiagram(Widget widget) {
  final ReadOnlyWorkflowDiagram diagram = widget as ReadOnlyWorkflowDiagram;
  return <Object?>[diagram.nodes, diagram.edges];
}

const List<_WidgetCase> _constructorCases = <_WidgetCase>[
  _WidgetCase(
    typeName: 'read_only_workflow_diagram',
    build: _buildReadOnlyDiagram,
    readFields: _readReadOnlyDiagram,
    isOwnState: _isReadOnlyDiagramState,
  ),
];

void _expectSameFields(List<Object?> actual, List<Object?> expected) {
  expect(actual, hasLength(expected.length));
  for (int index = 0; index < expected.length; index += 1) {
    expect(actual[index], same(expected[index]), reason: 'field $index');
  }
}

void _registerConstructorCase(_WidgetCase widgetCase, int seed) {
  final String prefix = 'test_${widgetCase.typeName}_constructor_property';

  test('${prefix}_keeps_every_field', () {
    final Random random = seededRandom(seed);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _BuiltWidget built = widgetCase.build(random, null);
      _expectSameFields(widgetCase.readFields(built.widget), built.inputs);
    }
  });

  test('${prefix}_has_no_key_unless_given', () {
    final Random random = seededRandom(seed + 1);
    for (int i = 0; i < propertyIterations; i += 1) {
      expect(widgetCase.build(random, null).widget.key, isNull);
    }
  });

  test('${prefix}_keeps_the_key', () {
    final Random random = seededRandom(seed + 2);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Key key = ValueKey<String>(randomText(random));
      final _BuiltWidget built = widgetCase.build(random, key);
      expect(built.widget.key, same(key));
      _expectSameFields(widgetCase.readFields(built.widget), built.inputs);
    }
  });
}

State<StatefulWidget> _createState(StatefulWidget widget) {
  final StatefulElement element = widget.createElement();
  return element.state;
}

void _registerCreateStateCase(_WidgetCase widgetCase, int seed) {
  final String prefix = 'test_${widgetCase.typeName}_create_state_property';

  test('${prefix}_each_call_is_a_fresh_state', () {
    final Random random = seededRandom(seed);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Widget widget = widgetCase.build(random, null).widget;
      final StatefulWidget stateful = widget as StatefulWidget;
      expect(_createState(stateful), isNot(same(_createState(stateful))));
    }
  });

  test('${prefix}_state_starts_with_its_widget', () {
    final Random random = seededRandom(seed + 1);
    for (int i = 0; i < propertyIterations; i += 1) {
      final StatefulWidget stateful =
          widgetCase.build(random, null).widget as StatefulWidget;
      expect(_createState(stateful).widget, same(stateful));
    }
  });

  test('${prefix}_state_belongs_to_the_widget_type', () {
    final Random random = seededRandom(seed + 2);
    for (int i = 0; i < propertyIterations; i += 1) {
      final StatefulWidget stateful =
          widgetCase.build(random, null).widget as StatefulWidget;
      expect(widgetCase.isOwnState!(_createState(stateful)), isTrue);
    }
  });
}

void main() {
  int seed = 1192201;
  for (final _WidgetCase widgetCase in _constructorCases) {
    _registerConstructorCase(widgetCase, seed);
    if (widgetCase.typeName != 'panel_heading') {
      _registerCreateStateCase(widgetCase, seed + 5);
    }
    seed += 10;
  }
}
