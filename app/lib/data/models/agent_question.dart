final class AgentQuestion {
  AgentQuestion({
    required this.text,
    required List<String> choices,
    required this.askedAt,
  }) : choices = List<String>.unmodifiable(choices);

  final String text;
  final List<String> choices;
  final DateTime askedAt;
}
