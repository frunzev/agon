import 'feature_model.dart';

const String _featureKeyword = 'Feature:';
const String _ruleKeyword = 'Rule:';
const String _scenarioKeyword = 'Scenario:';
const String _outlineKeyword = 'Scenario Outline:';
const String _examplesKeyword = 'Examples:';
const String _tagMark = '@';
const String _tableEdge = '|';
final RegExp _whitespace = RegExp(r'\s+');

sealed class StepWord {
  const StepWord();
}

final class StartingWord extends StepWord {
  const StartingWord(this.kind);

  final StepKind kind;
}

final class ContinuingWord extends StepWord {
  const ContinuingWord();
}

const Map<String, StepWord> _stepWords = <String, StepWord>{
  'Given ': StartingWord(StepKind.given),
  'When ': StartingWord(StepKind.when),
  'Then ': StartingWord(StepKind.then),
  'And ': ContinuingWord(),
  'But ': ContinuingWord(),
};

sealed class GherkinLine {
  const GherkinLine();
}

final class BlankLine extends GherkinLine {
  const BlankLine();
}

final class TagsLine extends GherkinLine {
  const TagsLine(this.tags);

  final List<String> tags;
}

final class FeatureLine extends GherkinLine {
  const FeatureLine(this.name);

  final String name;
}

final class RuleLine extends GherkinLine {
  const RuleLine(this.name);

  final String name;
}

final class ScenarioLine extends GherkinLine {
  const ScenarioLine(this.name);

  final String name;
}

final class OutlineLine extends GherkinLine {
  const OutlineLine(this.name);

  final String name;
}

final class ExamplesLine extends GherkinLine {
  const ExamplesLine();
}

final class StepLine extends GherkinLine {
  const StepLine({required this.word, required this.text});

  final StepWord word;
  final String text;
}

final class TableRowLine extends GherkinLine {
  const TableRowLine(this.cells);

  final List<String> cells;
}

final class DescriptionLine extends GherkinLine {
  const DescriptionLine();
}

String? _textAfter(String trimmedLine, String keyword) {
  if (!trimmedLine.startsWith(keyword)) {
    return null;
  }
  return trimmedLine.substring(keyword.length).trim();
}

GherkinLine classifyLine(String line) {
  final String trimmed = line.trim();
  if (trimmed.isEmpty) {
    return const BlankLine();
  }

  final String? featureName = _textAfter(trimmed, _featureKeyword);
  if (featureName != null) {
    return FeatureLine(featureName);
  }
  final String? ruleName = _textAfter(trimmed, _ruleKeyword);
  if (ruleName != null) {
    return RuleLine(ruleName);
  }
  final String? scenarioName = _textAfter(trimmed, _scenarioKeyword);
  if (scenarioName != null) {
    return ScenarioLine(scenarioName);
  }
  final String? outlineName = _textAfter(trimmed, _outlineKeyword);
  if (outlineName != null) {
    return OutlineLine(outlineName);
  }
  if (trimmed.startsWith(_examplesKeyword)) {
    return const ExamplesLine();
  }

  for (final MapEntry<String, StepWord> stepWord in _stepWords.entries) {
    final String? stepText = _textAfter(trimmed, stepWord.key);
    if (stepText != null) {
      return StepLine(word: stepWord.value, text: stepText);
    }
  }

  final List<String>? cells = _splitTableRow(trimmed);
  if (cells != null) {
    return TableRowLine(cells);
  }
  final List<String>? tags = _splitTags(trimmed);
  if (tags != null) {
    return TagsLine(tags);
  }
  return const DescriptionLine();
}

List<String>? _splitTableRow(String trimmedLine) {
  final bool isTableRow =
      trimmedLine.length > 1 &&
      trimmedLine.startsWith(_tableEdge) &&
      trimmedLine.endsWith(_tableEdge);
  if (!isTableRow) {
    return null;
  }

  final String inner = trimmedLine.substring(1, trimmedLine.length - 1);
  final List<String> cells = <String>[];
  for (final String cell in inner.split(_tableEdge)) {
    cells.add(cell.trim());
  }
  return cells;
}

List<String>? _splitTags(String trimmedLine) {
  final List<String> tags = <String>[];
  for (final String word in trimmedLine.split(_whitespace)) {
    if (!word.startsWith(_tagMark)) {
      return null;
    }
    tags.add(word);
  }
  return tags;
}
