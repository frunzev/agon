import 'feature_model.dart';

const String _scenarioName = 'S';
const String _serverTag = '@server';
const int _scenarioLine = 9;

Scenario buildOneStepScenario(String text, String cell) {
  return Scenario(
    name: _scenarioName,
    tags: const <String>[_serverTag],
    steps: <Step>[
      Step(
        kind: StepKind.when,
        text: text,
        table: <List<String>>[
          <String>[cell],
        ],
      ),
    ],
    line: _scenarioLine,
  );
}
