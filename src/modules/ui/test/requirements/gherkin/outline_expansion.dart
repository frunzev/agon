import 'feature_model.dart';
import 'literal_replacement.dart';

const String _rowValueSeparator = ', ';

List<Scenario> expandOutline(
  Scenario outline, {
  required List<String> header,
  required List<List<String>> rows,
}) {
  final List<Scenario> expandedScenarios = <Scenario>[];
  for (final List<String> row in rows) {
    final Map<String, String> placeholderValues = <String, String>{
      for (int column = 0; column < header.length; column += 1)
        '<${header[column]}>': row[column],
    };

    final Scenario expanded = replaceScenarioLiterals(
      outline,
      placeholderValues,
    );
    final String rowValues = row.join(_rowValueSeparator);
    expandedScenarios.add(
      Scenario(
        name: '${outline.name} ($rowValues)',
        tags: expanded.tags,
        steps: expanded.steps,
        line: expanded.line,
      ),
    );
  }
  return expandedScenarios;
}
