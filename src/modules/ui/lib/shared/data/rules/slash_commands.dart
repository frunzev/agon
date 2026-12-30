import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';

const String _commandStart = '/';
final RegExp _whiteSpace = RegExp(r'\s');

const Map<String, String> knownCommandDetails = <String, String>{
  'clear': 'Start with an empty conversation',
  'compact': 'Shorten the conversation',
  'context': 'Show what fills the conversation',
  'cost': 'Show what the conversation cost',
  'diff': 'Show the current changes',
  'help': 'List the commands',
  'init': "Write the project's instructions file",
  'model': 'Switch the model',
  'review': 'Review the current changes',
  'security-review': 'Look for security problems in the changes',
  'stats': 'Show the use of this conversation',
  'status': 'Show the model and the settings',
};

List<MessageSuggestion> findSlashCommands({
  required String typedText,
  required List<String> commands,
}) {
  final bool isTypingCommand =
      typedText.startsWith(_commandStart) && !typedText.contains(_whiteSpace);
  if (!isTypingCommand) {
    return const <MessageSuggestion>[];
  }
  return <MessageSuggestion>[
    for (final String command in commands.toSet())
      if ('$_commandStart$command'.startsWith(typedText))
        MessageSuggestion(
          label: '$_commandStart$command',
          detail: knownCommandDetails[command],
        ),
  ];
}
