abstract interface class WireNamed {
  String get wireName;
}

Choice decodeWireName<Choice extends WireNamed>(
  List<Choice> choices,
  Object? json,
) {
  if (json is! String) {
    throw FormatException('expected text, found $json');
  }

  for (final Choice choice in choices) {
    if (choice.wireName == json) {
      return choice;
    }
  }
  throw FormatException('unknown value $json');
}
