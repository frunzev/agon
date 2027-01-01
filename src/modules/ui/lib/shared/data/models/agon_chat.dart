import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';

enum AgonTurn { working, answered, stopped }

typedef AgonExchange = ({
  ChatMessage question,
  List<String> answers,
  AgonTurn turn,
});

final class AgonChat {
  AgonChat({
    required List<ChatMessage> messages,
    required this.turn,
    this.choice,
    this.runsOn,
    this.problem,
  }) : messages = List<ChatMessage>.unmodifiable(messages);

  final List<ChatMessage> messages;
  final AgonTurn turn;
  final AgentChoice? choice;
  final RunnerTarget? runsOn;
  final String? problem;

  List<String> get answers => _listAnswers(messages);

  List<AgonExchange> get exchanges {
    final List<int> questionPositions = <int>[];
    for (final (int position, ChatMessage message) in messages.indexed) {
      if (message.author == ChatAuthor.you) {
        questionPositions.add(position);
      }
    }

    final List<AgonExchange> foundExchanges = <AgonExchange>[];
    for (final (int number, int position) in questionPositions.indexed) {
      foundExchanges.add(
        _readExchange(
          questionPosition: position,
          nextQuestionPosition: questionPositions.elementAtOrNull(number + 1),
        ),
      );
    }
    return foundExchanges;
  }

  AgonExchange? findExchange(ChatMessage question) {
    final Iterable<AgonExchange> found = exchanges.where(
      (AgonExchange exchange) => _isSame(exchange.question, question),
    );
    return found.lastOrNull;
  }

  ChatMessage? findLaterMessage(String text, {required ChatMessage? after}) {
    final int position = after == null
        ? -1
        : messages.indexWhere(
            (ChatMessage message) => _isSame(message, after),
          );
    final Iterable<ChatMessage> laterMessages = messages.skip(position + 1);
    return laterMessages
        .where((ChatMessage message) => message.text == text)
        .firstOrNull;
  }

  AgonExchange _readExchange({
    required int questionPosition,
    required int? nextQuestionPosition,
  }) {
    final List<ChatMessage> exchanged = messages.sublist(
      questionPosition,
      nextQuestionPosition,
    );
    return (
      question: exchanged.first,
      answers: _listAnswers(exchanged),
      turn: nextQuestionPosition == null ? turn : AgonTurn.answered,
    );
  }

  bool _isSame(ChatMessage message, ChatMessage other) {
    return message.at.isAtSameMomentAs(other.at) && message.text == other.text;
  }

  List<String> _listAnswers(List<ChatMessage> said) {
    return <String>[
      for (final ChatMessage message in said)
        if (message.author == ChatAuthor.agent && !_holdsOnlyFiles(message))
          message.text,
    ];
  }

  bool _holdsOnlyFiles(ChatMessage message) {
    final MessageContent content = readAttachedFiles(message.text);
    return content.text.isEmpty && content.files.isNotEmpty;
  }
}

AgonTurn findAgonTurn({
  required RunStatus status,
  required List<ChatMessage> messages,
}) {
  switch (status) {
    case RunStatus.failed:
    case RunStatus.cancelled:
      return AgonTurn.stopped;
    case RunStatus.queued:
    case RunStatus.running:
    case RunStatus.waitingForApproval:
      return AgonTurn.working;
    case RunStatus.done:
      if (messages.isEmpty) {
        return AgonTurn.stopped;
      }
      final bool isAnswered = messages.last.author != ChatAuthor.you;
      return isAnswered ? AgonTurn.answered : AgonTurn.working;
  }
}

AgonChat readTaskChat(Run run) {
  return AgonChat(
    messages: run.chat,
    turn: findAgonTurn(status: run.status, messages: run.chat),
    problem: run.failure?.reason,
  );
}
