import 'dart:convert';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_files.dart';

final RegExp _scenarioLine = RegExp(
  r'^\s*(Scenario|Scenario Outline|Example|Scenario Template):',
);
final RegExp _ruleLine = RegExp(r'^\s*Rule:');
final RegExp _tagLine = RegExp(r'^\s*@');
const String _ruleKeyword = 'Rule:';
const String _checksField = 'checks';
const String _testsField = 'tests';
const String _unreadableFindingsText =
    'The requirements metadata.json is not valid JSON.';

final class RequirementScenario {
  const RequirementScenario({
    required this.path,
    required this.name,
    required this.rule,
    required this.steps,
    this.sharesFileName = false,
  });

  final String path;
  final String name;
  final String rule;
  final String steps;
  final bool sharesFileName;

  String get feature => nameFeature(path, sharesFileName: sharesFileName);

  String get title => name.substring(name.indexOf(':') + 1).trim();
}

final class AgentFindings {
  const AgentFindings({required this.checks, required this.tests});

  static const AgentFindings none = AgentFindings(checks: 0, tests: 0);

  final int checks;
  final int tests;
}

typedef AgentFindingsByScenario = Map<String, Map<String, AgentFindings>>;

List<RequirementScenario> parseRequirementScenarios({
  required String path,
  required String text,
  bool sharesFileName = false,
}) {
  final List<String> lines = const LineSplitter().convert(text);
  final List<int> scenarioLines = <int>[];
  for (int i = 0; i < lines.length; i++) {
    if (_scenarioLine.hasMatch(lines[i])) {
      scenarioLines.add(i);
    }
  }

  final List<RequirementScenario> scenarios = <RequirementScenario>[];
  for (int k = 0; k < scenarioLines.length; k++) {
    final int line = scenarioLines[k];
    final int tagStart = _findTagStart(lines, line);
    final int limit = k + 1 < scenarioLines.length
        ? _findTagStart(lines, scenarioLines[k + 1])
        : lines.length;
    int end = line + 1;
    while (end < limit && !_ruleLine.hasMatch(lines[end])) {
      end++;
    }
    scenarios.add(
      RequirementScenario(
        path: path,
        name: lines[line].trim(),
        rule: _findRule(lines, tagStart),
        steps: _dedent(lines.sublist(line + 1, _findTagStart(lines, end))),
        sharesFileName: sharesFileName,
      ),
    );
  }
  return List<RequirementScenario>.unmodifiable(scenarios);
}

int _findTagStart(List<String> lines, int scenarioLine) {
  int tagStart = scenarioLine;
  while (tagStart > 0 && _tagLine.hasMatch(lines[tagStart - 1])) {
    tagStart--;
  }
  return tagStart;
}

String _findRule(List<String> lines, int before) {
  for (int j = before - 1; j >= 0; j--) {
    if (_ruleLine.hasMatch(lines[j])) {
      return lines[j].trim().substring(_ruleKeyword.length).trim();
    }
  }
  return '';
}

String _dedent(List<String> stepLines) {
  final List<String> filledLines = <String>[];
  for (final String stepLine in stepLines) {
    if (stepLine.trim().isNotEmpty) {
      filledLines.add(stepLine);
    }
  }
  if (filledLines.isEmpty) {
    return '';
  }
  int commonIndent = filledLines.first.length;
  for (final String filledLine in filledLines) {
    final int indent = filledLine.length - filledLine.trimLeft().length;
    if (indent < commonIndent) {
      commonIndent = indent;
    }
  }
  final List<String> dedented = <String>[];
  for (final String stepLine in stepLines) {
    final bool isBlank = stepLine.trim().isEmpty;
    dedented.add(isBlank ? '' : stepLine.substring(commonIndent));
  }
  return dedented.join('\n').trimRight();
}

AgentFindingsByScenario parseAgentFindings(String metadataText) {
  final Object? decoded = _decodeMetadata(metadataText);
  final AgentFindingsByScenario findings =
      <String, Map<String, AgentFindings>>{};
  if (decoded is! Map<String, Object?>) {
    return findings;
  }
  for (final MapEntry<String, Object?> featureEntry in decoded.entries) {
    final Object? scenarios = featureEntry.value;
    if (scenarios is! Map<String, Object?>) {
      continue;
    }
    final Map<String, AgentFindings> featureFindings =
        <String, AgentFindings>{};
    for (final MapEntry<String, Object?> scenarioEntry in scenarios.entries) {
      final Object? fields = scenarioEntry.value;
      if (fields is! Map<String, Object?>) {
        continue;
      }
      featureFindings[scenarioEntry.key] = AgentFindings(
        checks: _readCount(fields[_checksField]),
        tests: _readCount(fields[_testsField]),
      );
    }
    findings[featureEntry.key] = featureFindings;
  }
  return findings;
}

Object? _decodeMetadata(String metadataText) {
  try {
    return jsonDecode(metadataText);
  } on FormatException {
    throw PeopleFacingRefusal(_unreadableFindingsText);
  }
}

int _readCount(Object? value) {
  if (value is int && value > 0) {
    return value;
  }
  return 0;
}

AgentFindings findAgentFindings(
  AgentFindingsByScenario findings,
  RequirementScenario scenario,
) {
  return findings[scenario.feature]?[scenario.name] ?? AgentFindings.none;
}
