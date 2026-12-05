import 'feature_model.dart';
import 'gherkin_lines.dart';
import 'located_problem.dart';
import 'outline_expansion.dart';
import 'parse_problem.dart';

enum ScenarioForm { plain, outline, outlineWithExamples }

final class OpenScenario {
  OpenScenario({
    required this.name,
    required this.tags,
    required this.line,
    required ScenarioForm form,
  }) : _form = form;

  final String name;
  final List<String> tags;
  final int line;
  final List<Step> _steps = <Step>[];
  final DataTable _examples = <List<String>>[];
  ScenarioForm _form;

  void startExamples(SourceLine sourceLine) {
    if (_form != ScenarioForm.outline) {
      throw unexpectedLine(sourceLine);
    }
    _form = ScenarioForm.outlineWithExamples;
  }

  void addStep(StepWord word, String text, SourceLine sourceLine) {
    if (_form == ScenarioForm.outlineWithExamples) {
      throw unexpectedLine(sourceLine);
    }

    final StepKind kind = switch (word) {
      StartingWord(:final StepKind kind) => kind,
      ContinuingWord() when _steps.isNotEmpty => _steps.last.kind,
      ContinuingWord() => throw LocatedProblem(
        line: sourceLine.number,
        problem: const ContinuationWithoutStep(),
      ),
    };

    _steps.add(Step(kind: kind, text: text, table: <List<String>>[]));
  }

  void addTableRow(List<String> cells, SourceLine sourceLine) {
    final DataTable table;
    if (_form == ScenarioForm.outlineWithExamples) {
      table = _examples;
    } else if (_steps.isNotEmpty) {
      table = _steps.last.table;
    } else {
      throw unexpectedLine(sourceLine);
    }

    final int expected = table.isEmpty ? cells.length : table.first.length;
    if (cells.length != expected) {
      throw LocatedProblem(
        line: sourceLine.number,
        problem: UnevenTableRow(expected: expected, found: cells.length),
      );
    }
    table.add(cells);
  }

  List<Scenario> close() {
    if (_steps.isEmpty) {
      throw LocatedProblem(line: line, problem: const ScenarioWithoutSteps());
    }

    final Scenario scenario = Scenario(
      name: name,
      tags: tags,
      steps: _steps,
      line: line,
    );
    final bool hasExampleRows = _examples.length > 1;
    return switch (_form) {
      ScenarioForm.plain => <Scenario>[scenario],
      ScenarioForm.outlineWithExamples when hasExampleRows => expandOutline(
        scenario,
        header: _examples.first,
        rows: _examples.sublist(1),
      ),
      ScenarioForm.outline ||
      ScenarioForm.outlineWithExamples => throw LocatedProblem(
        line: line,
        problem: const OutlineWithoutExamples(),
      ),
    };
  }
}
