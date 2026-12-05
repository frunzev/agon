const String _quotedTextPlaceholder = '{string}';
const String _wholeNumberPlaceholder = '{int}';
const String _quote = '"';
const String _digits = '0123456789';
const int _notFound = -1;

final class StepCaptures {
  const StepCaptures({required this.texts, required this.numbers});

  final List<String> texts;
  final List<int> numbers;
}

StepCaptures? matchStepPattern(String pattern, String stepText) {
  final List<String> texts = <String>[];
  final List<int> numbers = <int>[];
  int patternPosition = 0;
  int textPosition = 0;

  while (patternPosition < pattern.length) {
    if (pattern.startsWith(_quotedTextPlaceholder, patternPosition)) {
      final ({String quotedText, int end})? quoted = _takeQuotedText(
        stepText,
        textPosition,
      );
      if (quoted == null) {
        return null;
      }
      texts.add(quoted.quotedText);
      textPosition = quoted.end;
      patternPosition += _quotedTextPlaceholder.length;
      continue;
    }

    if (pattern.startsWith(_wholeNumberPlaceholder, patternPosition)) {
      final ({int number, int end})? whole = _takeWholeNumber(
        stepText,
        textPosition,
      );
      if (whole == null) {
        return null;
      }
      numbers.add(whole.number);
      textPosition = whole.end;
      patternPosition += _wholeNumberPlaceholder.length;
      continue;
    }

    final bool isSameCharacter =
        textPosition < stepText.length &&
        stepText[textPosition] == pattern[patternPosition];
    if (!isSameCharacter) {
      return null;
    }
    patternPosition += 1;
    textPosition += 1;
  }

  if (textPosition != stepText.length) {
    return null;
  }
  return StepCaptures(texts: texts, numbers: numbers);
}

({String quotedText, int end})? _takeQuotedText(String text, int start) {
  if (!text.startsWith(_quote, start)) {
    return null;
  }

  final int closing = text.indexOf(_quote, start + 1);
  if (closing == _notFound) {
    return null;
  }
  return (quotedText: text.substring(start + 1, closing), end: closing + 1);
}

({int number, int end})? _takeWholeNumber(String text, int start) {
  int end = start;
  while (end < text.length && _digits.contains(text[end])) {
    end += 1;
  }
  if (end == start) {
    return null;
  }

  final int? number = int.tryParse(text.substring(start, end));
  if (number == null) {
    return null;
  }
  return (number: number, end: end);
}
