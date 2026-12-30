import 'package:flutter/widgets.dart';

const int longestTypingPart = 8;
final RegExp focusMovingCharacter = RegExp(
  r'[\n\r\t\p{Zl}\p{Zp}]',
  unicode: true,
);

List<String> splitIntoTypingParts(String text) {
  final List<String> parts = <String>[];
  List<String> partCharacters = <String>[];
  for (final String character in text.characters) {
    partCharacters.add(character);
    final bool isFull = partCharacters.length == longestTypingPart;
    if (isFull || focusMovingCharacter.hasMatch(character)) {
      parts.add(partCharacters.join());
      partCharacters = <String>[];
    }
  }
  if (partCharacters.isNotEmpty) {
    parts.add(partCharacters.join());
  }
  return parts;
}
