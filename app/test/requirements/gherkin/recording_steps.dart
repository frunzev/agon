import 'package:flutter_test/flutter_test.dart';

import 'feature_model.dart';
import 'scenario_running.dart';
import 'step_pattern.dart';

final class RecordingWorld {
  final List<String> records = <String>[];
  final List<DataTable> tables = <DataTable>[];
}

final class RefusedStep implements Exception {
  const RefusedStep(this.number);

  final int number;

  @override
  String toString() => 'refused $number';
}

Future<void> _recordNumber(
  RecordingWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.records.add('${captures.numbers.single}');
}

Future<void> _recordText(
  RecordingWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.records.add(captures.texts.single);
}

Future<void> _recordTable(
  RecordingWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(table, isNotEmpty);
  world.tables.add(table);
}

Future<void> _refuseNumber(
  RecordingWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  throw RefusedStep(captures.numbers.single);
}

Future<void> _requireFreshWorld(
  RecordingWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.records, isEmpty, reason: 'the world was used before');
  world.records.add('used');
}

const List<StepDefinition<RecordingWorld>> recordingSteps =
    <StepDefinition<RecordingWorld>>[
      StepDefinition<RecordingWorld>(
        pattern: 'step {int} records',
        handler: _recordNumber,
      ),
      StepDefinition<RecordingWorld>(
        pattern: 'the text {string} is recorded',
        handler: _recordText,
      ),
      StepDefinition<RecordingWorld>(
        pattern: 'the table is recorded',
        handler: _recordTable,
      ),
      StepDefinition<RecordingWorld>(
        pattern: 'step {int} fails',
        handler: _refuseNumber,
      ),
      StepDefinition<RecordingWorld>(
        pattern: 'the world is fresh',
        handler: _requireFreshWorld,
      ),
      StepDefinition<RecordingWorld>(
        pattern: 'value {int} is ambiguous',
        handler: _recordNumber,
      ),
      StepDefinition<RecordingWorld>(
        pattern: 'value {int} is ambiguous',
        handler: _recordNumber,
      ),
    ];

Scenario scenarioOf(String name, List<String> tags, List<String> texts) {
  return Scenario(
    name: name,
    tags: tags,
    steps: <Step>[
      for (final String text in texts)
        Step(kind: StepKind.given, text: text, table: const <List<String>>[]),
    ],
    line: 1,
  );
}

List<String> recordingTexts(List<int> numbers) {
  return <String>[for (final int number in numbers) 'step $number records'];
}

Feature featureOf(List<Scenario> scenarios) {
  return Feature(
    name: 'F',
    rules: <Rule>[Rule(name: 'R', scenarios: scenarios)],
  );
}
