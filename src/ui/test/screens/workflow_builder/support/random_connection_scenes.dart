import 'dart:math';

const String _outcomeLetters = 'abcdefghijklmnopqrstuvwxyz0123456789-';

String randomOutcomeOfLength(Random random, int length) {
  final StringBuffer outcome = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    outcome.write(_outcomeLetters[random.nextInt(_outcomeLetters.length)]);
  }
  return outcome.toString();
}
