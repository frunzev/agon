import 'dart:convert';

import 'feature_model.dart';
import 'feature_parsing.dart';
import 'parse_problem.dart';
import 'step_pattern.dart';

const String generatedFileLabel = 'requirements/generated.feature';
const String scenarioIndent = '    ';
const String stepIndent = '      ';
const String tableIndent = '        ';

String stepKeyword(StepKind kind) {
  return switch (kind) {
    StepKind.given => 'Given',
    StepKind.when => 'When',
    StepKind.then => 'Then',
  };
}

List<String> renderTable(DataTable table) {
  final List<String> lines = <String>[];
  for (final List<String> row in table) {
    lines.add('$tableIndent| ${row.join(' | ')} |');
  }
  return lines;
}

List<String> renderSteps(List<Step> steps) {
  final List<String> lines = <String>[];
  StepKind? previousKind;
  for (final Step step in steps) {
    final String keyword = previousKind == step.kind
        ? 'And'
        : stepKeyword(step.kind);
    lines
      ..add('$stepIndent$keyword ${step.text}')
      ..addAll(renderTable(step.table));
    previousKind = step.kind;
  }
  return lines;
}

List<String> renderScenarioLines(Scenario scenario) {
  final List<String> lines = <String>[''];
  if (scenario.tags.isNotEmpty) {
    lines.add('$scenarioIndent${scenario.tags.join(' ')}');
  }
  lines
    ..add('${scenarioIndent}Scenario: ${scenario.name}')
    ..addAll(renderSteps(scenario.steps));
  return lines;
}

String renderScenario(Scenario scenario) {
  return joinLines(renderScenarioLines(scenario));
}

String renderFeature(Feature feature) {
  final List<String> lines = <String>['Feature: ${feature.name}'];
  for (final Rule rule in feature.rules) {
    lines.addAll(<String>['', '  Rule: ${rule.name}']);
    for (final Scenario scenario in rule.scenarios) {
      lines.addAll(renderScenarioLines(scenario));
    }
  }
  return joinLines(lines);
}

String joinLines(List<String> lines) {
  final List<String> terminatedLines = <String>[
    for (final String line in lines) '$line\n',
  ];
  return terminatedLines.join();
}

List<String> textLines(String text) => const LineSplitter().convert(text);

List<Scenario> everyScenario(Feature feature) {
  final List<Scenario> scenarios = <Scenario>[];
  for (final Rule rule in feature.rules) {
    scenarios.addAll(rule.scenarios);
  }
  return scenarios;
}

List<Object> describeSteps(List<Step> steps) {
  final List<Object> described = <Object>[];
  for (final Step step in steps) {
    described.add(<Object>[step.kind.name, step.text, step.table]);
  }
  return described;
}

List<Object> describeScenario(Scenario scenario) {
  return <Object>[
    scenario.name,
    scenario.tags,
    scenario.line,
    describeSteps(scenario.steps),
  ];
}

List<Object> describeWithoutLines(Feature feature) {
  final List<Object> rules = <Object>[];
  for (final Rule rule in feature.rules) {
    final List<Object> scenarios = <Object>[];
    for (final Scenario scenario in rule.scenarios) {
      scenarios.add(<Object>[
        scenario.name,
        scenario.tags,
        describeSteps(scenario.steps),
      ]);
    }
    rules.add(<Object>[rule.name, scenarios]);
  }
  return <Object>[feature.name, rules];
}

Feature parsed(String text) {
  return parseFeature(text, fileLabel: generatedFileLabel);
}

(int, String)? problemOf(String text) {
  try {
    parseFeature(text, fileLabel: generatedFileLabel);
  } on FeatureParseError catch (error) {
    return (error.line, '${error.problem}');
  }
  return null;
}

String unexpected(String lineText) {
  return '${UnexpectedLine(text: lineText)}';
}

List<int> positionsStartingWith(List<String> lines, String prefix) {
  final List<int> positions = <int>[];
  for (int index = 0; index < lines.length; index += 1) {
    if (lines[index].trim().startsWith(prefix)) {
      positions.add(index);
    }
  }
  return positions;
}

List<int> insertionPointsAfterTheFeatureLine(List<String> lines) {
  final List<int> points = <int>[];
  for (int index = 1; index <= lines.length; index += 1) {
    if (!lines[index - 1].trim().startsWith('@')) {
      points.add(index);
    }
  }
  return points;
}

List<Object>? describeCaptures(StepCaptures? captures) {
  if (captures == null) {
    return null;
  }
  return <Object>[captures.texts, captures.numbers];
}
