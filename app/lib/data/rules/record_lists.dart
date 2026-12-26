List<T> replaceRecord<T>(
  List<T> records, {
  required bool Function(T record) matches,
  required T replacement,
}) {
  final List<T> replaced = <T>[];

  for (final T record in records) {
    if (matches(record)) {
      replaced.add(replacement);
    } else {
      replaced.add(record);
    }
  }

  return List<T>.unmodifiable(replaced);
}

List<T> removeRecord<T>(
  List<T> records, {
  required bool Function(T record) matches,
}) {
  final List<T> remaining = <T>[];

  for (final T record in records) {
    if (!matches(record)) {
      remaining.add(record);
    }
  }

  return List<T>.unmodifiable(remaining);
}
