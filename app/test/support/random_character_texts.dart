import 'dart:math';

String randomTextOfCharacters(
  Random random, {
  required String characters,
  required int longest,
}) {
  final int length = 1 + random.nextInt(longest);
  final StringBuffer text = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    text.write(characters[random.nextInt(characters.length)]);
  }
  return text.toString();
}
