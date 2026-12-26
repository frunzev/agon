List<T> prependRecord<T>(List<T> records, T record) {
  return List<T>.unmodifiable(<T>[record, ...records]);
}

List<T> appendRecord<T>(List<T> records, T record) {
  return List<T>.unmodifiable(<T>[...records, record]);
}

void refuseDuplicateIdentifiers<T>(
  Iterable<T> records, {
  required String Function(T record) identify,
  required String kind,
}) {
  final Set<String> seenIdentifiers = <String>{};

  for (final T record in records) {
    final String identifier = identify(record);
    final bool isFirstSighting = seenIdentifiers.add(identifier);
    if (!isFirstSighting) {
      throw ArgumentError.value(
        identifier,
        'records',
        'More than one $kind has this id',
      );
    }
  }
}
