const Duration _perCharacter = Duration(milliseconds: 18);
const Duration _shortestTyping = Duration(milliseconds: 250);
const Duration _longestTyping = Duration(milliseconds: 2500);

Duration measureTyping(String text) {
  final Duration typing = _perCharacter * text.length;
  if (typing < _shortestTyping) {
    return _shortestTyping;
  }
  if (typing > _longestTyping) {
    return _longestTyping;
  }
  return typing;
}
