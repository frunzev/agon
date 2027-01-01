import 'dart:math';

const int _mostParserSteps = 10000000;
const int _deepestNesting = 60;
const int _indentOfOneLevel = 2;
final RegExp _betweenWords = RegExp('[^-_.+A-Za-z0-9]+');
final RegExp _betweenParagraphs = RegExp(r'\n[ \t]*\n');
final RegExp _backticks = RegExp('`+');
final RegExp _openingMarkers = RegExp(
  r'^(?:[ \t]*(?:>|(?:[-+*]|[0-9]{1,9}[.)])(?=[ \t]|$)))+',
);
final RegExp _oneMarker = RegExp('>|[-+*]|[0-9]+[.)]');
final RegExp _indent = RegExp('^[ \t]*');
final RegExp _listEntry = RegExp(
  r'^[ \t]*(?:>|[-+*][ \t]|[0-9]{1,9}[.)][ \t])',
);

bool isTooMuchMarkdown(String text) {
  return _countWordSteps(text) + _countBacktickSteps(text) >
          _mostParserSteps ||
      _measureNesting(text) > _deepestNesting;
}

int _countWordSteps(String text) {
  int steps = 0;
  for (final String word in text.split(_betweenWords)) {
    steps += word.length * word.length;
  }
  return steps;
}

int _countBacktickSteps(String text) {
  int steps = 0;
  for (final String paragraph in text.split(_betweenParagraphs)) {
    steps += _backticks.allMatches(paragraph).length * paragraph.length;
  }
  return steps;
}

int _measureNesting(String text) {
  int deepest = 0;
  for (final String line in text.split('\n')) {
    final String markers = _openingMarkers.stringMatch(line) ?? '';
    final int indent = _listEntry.hasMatch(line)
        ? (_indent.stringMatch(line) ?? '').length
        : 0;
    final int depth =
        _oneMarker.allMatches(markers).length + indent ~/ _indentOfOneLevel;
    deepest = max(deepest, depth);
  }
  return deepest;
}
