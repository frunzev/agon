import 'package:agent_orchestration/features/agents/talk_with_agon/agon_answer_work.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_interruption.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_device.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';

const String _lostReply = 'Done before the app was closed, its reply is lost';

List<ChatMessage> listCutOffQuestions({
  required AgonChat chat,
  required AgonProgress? progress,
  required DeviceId writtenOn,
}) {
  final List<ChatMessage> cutOffQuestions = <ChatMessage>[];
  for (final AgonExchange exchange in chat.exchanges) {
    final ChatMessage question = exchange.question;
    final bool isLatestBegun = progress?.isAbout(question) ?? false;
    if (isLatestBegun) {
      cutOffQuestions.clear();
    }

    final AgonNote? note = readAgonNote(question.text);
    if (note case AgonResultsNote(:final DateTime askedAt)) {
      cutOffQuestions.removeWhere(
        (ChatMessage asked) => asked.at.isAtSameMomentAs(askedAt),
      );
    }

    final bool isOwn = isWrittenOn(writtenOn, question.text);
    if (isOwn && _awaitsResults(exchange)) {
      cutOffQuestions.add(question);
    }
  }
  return cutOffQuestions;
}

bool _awaitsResults(AgonExchange exchange) {
  final AnswerCommands commands = readAnswerCommands(exchange.answers);
  return switch (exchange.turn) {
    AgonTurn.working => true,
    AgonTurn.stopped => false,
    AgonTurn.answered =>
      commands.actions.isNotEmpty || commands.problems.isNotEmpty,
  };
}

List<AgonResult> reportCutOffAnswer({
  required AgonExchange exchange,
  required AgonProgress? progress,
  required AppDependencies dependencies,
}) {
  final AnswerCommands commands = readAnswerCommands(exchange.answers);
  final bool hasBegun =
      progress != null && progress.isAbout(exchange.question);
  final List<String?> doneItemIds = hasBegun
      ? progress.doneItemIds
      : const <String?>[];

  final List<AgonResult> results = <AgonResult>[...commands.problems];
  for (final (int position, AgonAction action) in commands.actions.indexed) {
    if (position < doneItemIds.length) {
      results.add(
        AgonResult(
          command: action.name,
          item: _findDoneItem(action, doneItemIds[position], dependencies),
          reply: _lostReply,
          problem: null,
        ),
      );
    } else {
      final bool wasBegun = hasBegun && position == doneItemIds.length;
      final AgonInterruption interruption = wasBegun
          ? AgonInterruption.closedDuring
          : AgonInterruption.closedBefore;
      results.add(
        AgonResult.withProblem(
          command: action.name,
          problem: interruption.problem,
        ),
      );
    }
  }
  return results;
}

AgonItem? _findDoneItem(
  AgonAction action,
  String? itemId,
  AppDependencies dependencies,
) {
  final AgonCommand? command = agonCommands[action.name];
  if (itemId == null || command is! WriteItemCommand) {
    return null;
  }

  try {
    return findAgonItem(
      kind: command.kind,
      id: itemId,
      dependencies: dependencies,
    );
  } on RecordNotFound {
    return null;
  }
}
