import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';

MessageSuggestion? findSelectedSuggestion({
  required List<MessageSuggestion> suggestions,
  required MessageSuggestion? pointed,
  required String typedText,
}) {
  if (suggestions.contains(pointed)) {
    return pointed;
  }
  for (final MessageSuggestion suggestion in suggestions) {
    if (suggestion.label == typedText) {
      return suggestion;
    }
  }
  return suggestions.firstOrNull;
}
