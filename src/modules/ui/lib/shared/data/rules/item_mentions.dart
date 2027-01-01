import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';

const String mentionStart = '@';
final RegExp _openMention = RegExp(r'(?:^|\s)@(\S*)$');

List<MessageSuggestion> findMentions({
  required String typedText,
  required List<MessageSuggestion> mentionable,
}) {
  final String? typedName = _openMention.firstMatch(typedText)?.group(1);
  if (typedName == null) {
    return const <MessageSuggestion>[];
  }

  final String wanted = typedName.toLowerCase();
  final Map<String, MessageSuggestion> mentions =
      <String, MessageSuggestion>{};
  for (final MessageSuggestion item in mentionable) {
    if (item.label.toLowerCase().contains(wanted)) {
      mentions.putIfAbsent(item.label, () => item);
    }
  }
  return mentions.values.toList();
}

String writeMention({required String typedText, required String name}) {
  final int nameLength =
      _openMention.firstMatch(typedText)?.group(1)?.length ?? 0;
  final String earlierText = typedText.substring(
    0,
    typedText.length - nameLength - mentionStart.length,
  );
  return '$earlierText$mentionStart$name ';
}
