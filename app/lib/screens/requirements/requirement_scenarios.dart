import 'dart:convert';

final RegExp _scenarioLine = RegExp(
  r'^\s*(Scenario|Scenario Outline|Example|Scenario Template):',
);
final RegExp _ruleLine = RegExp(r'^\s*Rule:');
final RegExp _tagLine = RegExp(r'^\s*@');
final RegExp _whitespace = RegExp(r'\s+');
const String _ruleKeyword = 'Rule:';
const String _checksField = 'checks';
const String _testsField = 'tests';

final class RequirementScenario {
  const RequirementScenario({
    required this.feature,
    required this.name,
    required this.rule,
    required this.tags,
    required this.steps,
  });

  final String feature;
  final String name;
  final String rule;
  final List<String> tags;
  final String steps;

  String get keyword => name.substring(0, name.indexOf(':') + 1);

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
  required String feature,
  required String text,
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
        feature: feature,
        name: lines[line].trim(),
        rule: _findRule(lines, tagStart),
        tags: _readTags(lines.sublist(tagStart, line)),
        steps: _dedent(lines.sublist(line + 1, end)),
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

List<String> _readTags(List<String> tagLines) {
  final List<String> tags = <String>[];
  for (final String tagLine in tagLines) {
    for (final String tag in tagLine.trim().split(_whitespace)) {
      if (tag.isNotEmpty) {
        tags.add(tag);
      }
    }
  }
  return List<String>.unmodifiable(tags);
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
  final Object? decoded = jsonDecode(metadataText);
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
