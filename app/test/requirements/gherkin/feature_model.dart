typedef DataTable = List<List<String>>;

enum StepKind { given, when, then }

final class Step {
  const Step({required this.kind, required this.text, required this.table});

  final StepKind kind;
  final String text;
  final DataTable table;
}

final class Scenario {
  const Scenario({
    required this.name,
    required this.tags,
    required this.steps,
    required this.line,
  });

  final String name;
  final List<String> tags;
  final List<Step> steps;
  final int line;
}

final class Rule {
  const Rule({required this.name, required this.scenarios});

  final String name;
  final List<Scenario> scenarios;
}

final class Feature {
  const Feature({required this.name, required this.rules});

  final String name;
  final List<Rule> rules;
}
