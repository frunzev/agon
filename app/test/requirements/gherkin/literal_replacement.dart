import 'feature_model.dart';

Scenario replaceScenarioLiterals(
  Scenario scenario,
  Map<String, String> replacements,
) {
  final List<Step> steps = <Step>[];
  for (final Step step in scenario.steps) {
    final DataTable table = <List<String>>[];
    for (final List<String> row in step.table) {
      table.add(<String>[
        for (final String cell in row) _replaceLiterals(cell, replacements),
      ]);
    }

    steps.add(
      Step(
        kind: step.kind,
        text: _replaceLiterals(step.text, replacements),
        table: table,
      ),
    );
  }

  return Scenario(
    name: scenario.name,
    tags: scenario.tags,
    steps: steps,
    line: scenario.line,
  );
}

String _replaceLiterals(String text, Map<String, String> replacements) {
  final StringBuffer replacedText = StringBuffer();
  int position = 0;

  while (position < text.length) {
    final MapEntry<String, String>? literalAtStart = _longestLiteralAtStart(
      text,
      position,
      replacements,
    );
    if (literalAtStart == null) {
      replacedText.write(text[position]);
      position += 1;
    } else {
      replacedText.write(literalAtStart.value);
      position += literalAtStart.key.length;
    }
  }

  return replacedText.toString();
}

MapEntry<String, String>? _longestLiteralAtStart(
  String text,
  int position,
  Map<String, String> replacements,
) {
  MapEntry<String, String>? longest;
  for (final MapEntry<String, String> replacement in replacements.entries) {
    final bool isAtPosition = text.startsWith(replacement.key, position);
    final bool isLonger =
        longest == null || replacement.key.length > longest.key.length;
    if (isAtPosition && isLonger) {
      longest = replacement;
    }
  }
  return longest;
}
