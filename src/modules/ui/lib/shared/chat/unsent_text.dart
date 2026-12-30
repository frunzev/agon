import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';

String findUnsentText({required String text, required String sentText}) {
  if (text.startsWith(sentText)) {
    return _trimStart(text.substring(sentText.length));
  }

  final bool isSentMessage =
      trimUnicodeWhiteSpace(text) == trimUnicodeWhiteSpace(sentText);
  return isSentMessage ? '' : text;
}

String _trimStart(String text) {
  final String trimmedText = trimUnicodeWhiteSpace(text);
  return trimmedText.isEmpty ? '' : text.substring(text.indexOf(trimmedText));
}
