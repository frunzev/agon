sealed class ParseProblem {
  const ParseProblem();
}

final class MissingFeature extends ParseProblem {
  const MissingFeature();

  @override
  String toString() => 'the text has no Feature: line';
}

final class UnexpectedLine extends ParseProblem {
  const UnexpectedLine({required this.text});

  final String text;

  @override
  String toString() => 'unexpected line: $text';
}

final class ContinuationWithoutStep extends ParseProblem {
  const ContinuationWithoutStep();

  @override
  String toString() => 'an And or But step needs a step before it';
}

final class UnevenTableRow extends ParseProblem {
  const UnevenTableRow({required this.expected, required this.found});

  final int expected;
  final int found;

  @override
  String toString() =>
      'a table row has $found cells, the first row has $expected';
}

final class OutlineWithoutExamples extends ParseProblem {
  const OutlineWithoutExamples();

  @override
  String toString() => 'the scenario outline has no examples';
}

final class ScenarioWithoutSteps extends ParseProblem {
  const ScenarioWithoutSteps();

  @override
  String toString() => 'the scenario has no steps';
}

final class TagsWithoutScenario extends ParseProblem {
  const TagsWithoutScenario();

  @override
  String toString() => 'the tags are not followed by a scenario';
}

final class FeatureParseError implements Exception {
  const FeatureParseError({
    required this.file,
    required this.line,
    required this.problem,
  });

  final String file;
  final int line;
  final ParseProblem problem;

  @override
  String toString() => '$file:$line: $problem';
}
