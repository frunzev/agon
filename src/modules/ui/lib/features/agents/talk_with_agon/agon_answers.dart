import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

final RegExp answersBlock = RegExp(
  r'```answers[ \t]*\n(.*?)\n?```',
  dotAll: true,
);

List<String> readOfferedAnswers(String reply) {
  final List<String> answers = <String>[];
  for (final RegExpMatch block in answersBlock.allMatches(reply)) {
    for (final String line in block.group(1)!.split('\n')) {
      final String answer = line.trim();
      if (answer.isNotEmpty) {
        answers.add(answer);
      }
    }
  }
  return answers;
}

List<String> listOpenAnswers(AgonChat? chat) {
  final bool isAnswered = chat?.turn == AgonTurn.answered;
  if (chat == null || !isAnswered || chat.messages.isEmpty) {
    return const <String>[];
  }

  final ChatMessage lastMessage = chat.messages.last;
  if (lastMessage.author != ChatAuthor.agent) {
    return const <String>[];
  }
  return readOfferedAnswers(lastMessage.text);
}
