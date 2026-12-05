import 'feature_model.dart';
import 'gherkin_lines.dart';
import 'located_problem.dart';
import 'open_scenario.dart';
import 'parse_problem.dart';

const int _firstLine = 1;

typedef _PendingTags = ({int line, List<String> tags});

final class FeatureParser {
  String? _featureName;
  final List<Rule> _rules = <Rule>[];
  _PendingTags? _pendingTags;
  OpenScenario? _openScenario;

  void readLine(SourceLine sourceLine) {
    final GherkinLine line = classifyLine(sourceLine.text);
    _refuseDanglingTags(line);

    switch (line) {
      case BlankLine():
        return;
      case TagsLine(:final List<String> tags):
        _collectTags(tags, sourceLine.number);
      case FeatureLine(:final String name):
        _startFeature(name, sourceLine);
      case RuleLine(:final String name):
        _startRule(name, sourceLine);
      case ScenarioLine(:final String name):
        _startScenario(name, ScenarioForm.plain, sourceLine);
      case OutlineLine(:final String name):
        _startScenario(name, ScenarioForm.outline, sourceLine);
      case ExamplesLine():
        _openScenarioAt(sourceLine).startExamples(sourceLine);
      case StepLine(:final StepWord word, :final String text):
        _openScenarioAt(sourceLine).addStep(word, text, sourceLine);
      case TableRowLine(:final List<String> cells):
        _openScenarioAt(sourceLine).addTableRow(cells, sourceLine);
      case DescriptionLine():
        _acceptDescription(sourceLine);
    }
  }

  Feature finish() {
    final _PendingTags? pendingTags = _pendingTags;
    if (pendingTags != null) {
      throw LocatedProblem(
        line: pendingTags.line,
        problem: const TagsWithoutScenario(),
      );
    }

    _closeScenario();
    final String? featureName = _featureName;
    if (featureName == null) {
      throw const LocatedProblem(line: _firstLine, problem: MissingFeature());
    }
    return Feature(name: featureName, rules: _rules);
  }

  void _refuseDanglingTags(GherkinLine line) {
    final _PendingTags? pendingTags = _pendingTags;
    if (pendingTags == null) {
      return;
    }

    final bool isTagTarget = switch (line) {
      BlankLine() || TagsLine() || ScenarioLine() || OutlineLine() => true,
      _ => false,
    };
    if (!isTagTarget) {
      throw LocatedProblem(
        line: pendingTags.line,
        problem: const TagsWithoutScenario(),
      );
    }
  }

  void _collectTags(List<String> tags, int lineNumber) {
    final _PendingTags? pendingTags = _pendingTags;
    _pendingTags = pendingTags == null
        ? (line: lineNumber, tags: tags)
        : (
            line: pendingTags.line,
            tags: <String>[...pendingTags.tags, ...tags],
          );
  }

  void _startFeature(String name, SourceLine sourceLine) {
    if (_featureName != null) {
      throw unexpectedLine(sourceLine);
    }
    _featureName = name;
  }

  void _startRule(String name, SourceLine sourceLine) {
    if (_featureName == null) {
      throw unexpectedLine(sourceLine);
    }

    _closeScenario();
    _rules.add(Rule(name: name, scenarios: <Scenario>[]));
  }

  void _startScenario(String name, ScenarioForm form, SourceLine sourceLine) {
    if (_rules.isEmpty) {
      throw unexpectedLine(sourceLine);
    }

    _closeScenario();
    final List<String> tags = _pendingTags?.tags ?? <String>[];
    _pendingTags = null;
    _openScenario = OpenScenario(
      name: name,
      tags: tags,
      line: sourceLine.number,
      form: form,
    );
  }

  OpenScenario _openScenarioAt(SourceLine sourceLine) {
    final OpenScenario? openScenario = _openScenario;
    if (openScenario == null) {
      throw unexpectedLine(sourceLine);
    }
    return openScenario;
  }

  void _acceptDescription(SourceLine sourceLine) {
    final bool isFeatureDescription = _featureName != null && _rules.isEmpty;
    if (!isFeatureDescription) {
      throw unexpectedLine(sourceLine);
    }
  }

  void _closeScenario() {
    final OpenScenario? openScenario = _openScenario;
    if (openScenario == null) {
      return;
    }

    _openScenario = null;
    _rules.last.scenarios.addAll(openScenario.close());
  }
}
