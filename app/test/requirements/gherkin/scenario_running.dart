import 'feature_model.dart';
import 'step_pattern.dart';
import 'tag_selection.dart';

typedef StepHandler<World> = Future<void> Function(
  World world,
  StepCaptures captures,
  DataTable table,
);

final class StepDefinition<World> {
  const StepDefinition({required this.pattern, required this.handler});

  final String pattern;
  final StepHandler<World> handler;
}

sealed class StepFailure implements Exception {
  const StepFailure({required this.text});

  final String text;
}

final class UnboundStep extends StepFailure {
  const UnboundStep({required super.text});

  @override
  String toString() => 'unbound step: $text';
}

final class AmbiguousStep extends StepFailure {
  const AmbiguousStep({required super.text});

  @override
  String toString() => 'ambiguous step: $text';
}

final class FailedStep extends StepFailure {
  const FailedStep({required super.text, required this.message});

  final String message;

  @override
  String toString() => 'failed step: $text: $message';
}

final class FailedScenario {
  const FailedScenario({required this.name, required this.failure});

  final String name;
  final StepFailure failure;

  @override
  String toString() => '$name: $failure';
}

sealed class TaggedRunFailure implements Exception {
  const TaggedRunFailure();
}

final class NoTaggedScenario extends TaggedRunFailure {
  const NoTaggedScenario({required this.feature, required this.tag});

  final String feature;
  final String tag;

  @override
  String toString() => 'no scenario of $feature carries the tag $tag';
}

final class FailingScenarios extends TaggedRunFailure {
  const FailingScenarios({required this.failedScenarios});

  final List<FailedScenario> failedScenarios;

  @override
  String toString() => 'failing scenarios:\n${failedScenarios.join('\n')}';
}

Future<void> runScenario<World>({
  required Scenario scenario,
  required List<StepDefinition<World>> steps,
  required World world,
}) async {
  for (final Step step in scenario.steps) {
    final (StepDefinition<World>, StepCaptures) found = _findStepDefinition(
      step.text,
      steps,
    );
    final (StepDefinition<World> definition, StepCaptures captures) = found;
    try {
      await definition.handler(world, captures, step.table);
    } on Exception catch (exception) {
      throw FailedStep(text: step.text, message: '$exception');
    }
  }
}

Future<void> runTaggedScenarios<World>({
  required Feature feature,
  required String tag,
  required List<StepDefinition<World>> steps,
  required World Function() createWorld,
}) async {
  final List<Scenario> taggedScenarios = selectTaggedScenarios(feature, tag);
  if (taggedScenarios.isEmpty) {
    throw NoTaggedScenario(feature: feature.name, tag: tag);
  }

  final List<FailedScenario> failedScenarios = <FailedScenario>[];
  for (final Scenario scenario in taggedScenarios) {
    try {
      await runScenario<World>(
        scenario: scenario,
        steps: steps,
        world: createWorld(),
      );
    } on StepFailure catch (failure) {
      failedScenarios.add(
        FailedScenario(name: scenario.name, failure: failure),
      );
    }
  }

  if (failedScenarios.isNotEmpty) {
    throw FailingScenarios(failedScenarios: failedScenarios);
  }
}

(StepDefinition<World>, StepCaptures) _findStepDefinition<World>(
  String stepText,
  List<StepDefinition<World>> steps,
) {
  final List<(StepDefinition<World>, StepCaptures)> matchingDefinitions =
      <(StepDefinition<World>, StepCaptures)>[];
  for (final StepDefinition<World> definition in steps) {
    final StepCaptures? captures = matchStepPattern(
      definition.pattern,
      stepText,
    );
    if (captures != null) {
      matchingDefinitions.add((definition, captures));
    }
  }

  if (matchingDefinitions.isEmpty) {
    throw UnboundStep(text: stepText);
  }
  if (matchingDefinitions.length > 1) {
    throw AmbiguousStep(text: stepText);
  }
  return matchingDefinitions.single;
}
