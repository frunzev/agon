const String _separator = ', ';
const String _lastSeparator = ' and ';

String joinNames(List<String> names) {
  if (names.length < 2) {
    return names.join();
  }

  final String leadingNames = names
      .sublist(0, names.length - 1)
      .join(_separator);
  return '$leadingNames$_lastSeparator${names.last}';
}
