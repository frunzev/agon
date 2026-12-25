const String _commandStart = '/';
final RegExp _whiteSpace = RegExp(r'\s');

List<String> findSlashCommands({
  required String typedText,
  required List<String> commands,
}) {
  final bool isTypingCommand =
      typedText.startsWith(_commandStart) && !typedText.contains(_whiteSpace);
  if (!isTypingCommand) {
    return const <String>[];
  }
  final Set<String> matchingCommands = <String>{
    for (final String command in commands)
      if ('$_commandStart$command'.startsWith(typedText))
        '$_commandStart$command',
  };
  return matchingCommands.toList();
}
