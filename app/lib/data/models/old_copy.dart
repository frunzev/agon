final class OldCopy {
  const OldCopy({required this.savedAt, required this.seenAt});

  final DateTime savedAt;
  final DateTime seenAt;
}

final class OldCopyFinding {
  const OldCopyFinding({required this.isServerBack, required this.oldCopy});

  final bool isServerBack;
  final OldCopy? oldCopy;
}
