const String hiddenFolderText = '[a folder on a computer]';
const String _knownFolders =
    'Applications|Library|System|Users|Volumes|etc|home|media|mnt|opt|'
    'private|root|run|srv|tmp|usr|var';
const String _afterOption = r'(?<=(?<![\w-])-[A-Za-z])';
const String _namedFolderStart =
    '(?:(?<!\\w)|$_afterOption)local:\\S'
    '|(?:(?<!\\w)|$_afterOption)file:/'
    '|(?:(?<![\\w~])|$_afterOption)~[\\\\/]'
    '|(?:(?<![A-Za-z0-9])|$_afterOption)[A-Za-z]:[\\\\/](?![\\\\/])'
    '|(?:(?<![\\w\\\\])|$_afterOption)\\\\\\\\[^\\s\\\\]';
const String _notInsidePath =
    r'(?:(?<![\w.~/\\%+@-])|(?<=(?<![\w.~/\\%+@-])@)|'
    '$_afterOption)';
final RegExp _likelyFolderStart = RegExp(
  '$_namedFolderStart|$_notInsidePath/(?:$_knownFolders)/[^\\s/]'
  '|$_notInsidePath(?<!:)//(?:$_knownFolders)/[^\\s/]',
);
final RegExp _anyFolderStart = RegExp(
  '$_namedFolderStart|$_notInsidePath/(?=[^\\s/])'
  '|$_notInsidePath(?<!:)//(?=[^\\s/]+/)',
);
final RegExp _wordEnd = RegExp(r'''[\s"'`<>|]''');
final RegExp _nextWordOfFolder = RegExp(
  r'''[ ][^\s"'`<>|/\\]+[/\\][^\s"'`<>|]*''',
);
final RegExp _messagePartEnd = RegExp(r'''["'`\n\r]|:\s''');
final RegExp _quoteBefore = RegExp(r'''["'`]$''');

enum TextOrigin { machine, person }

String hideFolders(String text, TextOrigin origin) {
  final RegExp folderStart = switch (origin) {
    TextOrigin.machine => _anyFolderStart,
    TextOrigin.person => _likelyFolderStart,
  };
  final StringBuffer shown = StringBuffer();
  int position = 0;
  int start = text.indexOf(folderStart);
  while (start >= 0) {
    shown
      ..write(text.substring(position, start))
      ..write(hiddenFolderText);
    position = _findFolderEnd(text, start, origin);
    start = text.indexOf(folderStart, position);
  }
  return '$shown${text.substring(position)}';
}

int _findFolderEnd(String text, int start, TextOrigin origin) {
  final String? quote = _quoteBefore.stringMatch(text.substring(0, start));
  final int? quoteEnd = quote == null
      ? null
      : _findClosingQuote(text, quote, start);
  return quoteEnd ??
      switch (origin) {
        TextOrigin.machine => _findEnd(text, _messagePartEnd, start),
        TextOrigin.person => _findLastWordEnd(text, start),
      };
}

int? _findClosingQuote(String text, String quote, int start) {
  int end = text.indexOf(quote, start);
  while (end > start && text[end - 1] == r'\') {
    end = text.indexOf(quote, end + 1);
  }
  return end < 0 ? null : end;
}

int _findLastWordEnd(String text, int start) {
  int end = _findEnd(text, _wordEnd, start);
  Match? nextWord = _nextWordOfFolder.matchAsPrefix(text, end);
  while (nextWord != null) {
    end = nextWord.end;
    nextWord = _nextWordOfFolder.matchAsPrefix(text, end);
  }
  return end;
}

int _findEnd(String text, RegExp mark, int start) {
  final int end = text.indexOf(mark, start);
  return end < 0 ? text.length : end;
}
