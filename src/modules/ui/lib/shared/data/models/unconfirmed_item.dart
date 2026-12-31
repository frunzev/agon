enum UnconfirmedKind {
  workspaceApprovals,
  workspaceProtection,
  project,
  rule,
  skill,
  task,
}

final class UnconfirmedFact {
  const UnconfirmedFact({required this.label, required this.text});

  final String label;
  final String text;
}

final class UnconfirmedItem {
  UnconfirmedItem({
    required this.kind,
    required this.itemId,
    required this.name,
    required this.isFinished,
    required List<UnconfirmedFact> facts,
    required this.fingerprint,
  }) : facts = List<UnconfirmedFact>.unmodifiable(facts);

  final UnconfirmedKind kind;
  final String itemId;
  final String name;
  final bool isFinished;
  final List<UnconfirmedFact> facts;
  final String fingerprint;
}
