import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_reply.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

const String _unreadableBlock = 'the block of commands';
const String _unnotedProblem =
    'This device could not note down that this begins, so it was not done';

typedef AnswerCommands = ({
  List<AgonAction> actions,
  List<AgonResult> problems,
});

typedef AgonCommandWork = Future<AgonResult> Function(AgonAction action);

AnswerCommands readAnswerCommands(List<String> answers) {
  try {
    final List<AgonAction> actions = <AgonAction>[
      for (final String answer in answers) ...readAgonActions(answer),
    ];
    return (actions: actions, problems: const <AgonResult>[]);
  } on FormatException catch (problem) {
    return (
      actions: const <AgonAction>[],
      problems: <AgonResult>[
        AgonResult.withProblem(
          command: _unreadableBlock,
          problem: problem.message,
        ),
      ],
    );
  }
}

Future<List<AgonResult>> carryOutAnswer({
  required AgonExchange exchange,
  required AppDependencies dependencies,
  required AgonCommandWork carryOut,
}) async {
  final AnswerCommands commands = readAnswerCommands(exchange.answers);
  if (commands.actions.isEmpty) {
    return commands.problems;
  }

  final ChatMessage question = exchange.question;
  final AgonStage stage = dependencies.agonStage;
  final List<AgonResult> results = <AgonResult>[];
  stage.startCarryingOut();
  try {
    for (final AgonAction action in commands.actions) {
      if (stage.isStopped) {
        results.add(_refuse(action, stoppedByUserProblem));
        continue;
      }

      final bool isNoted = await dependencies.agonProgressStore.saveProgress(
        _describeProgress(question, results),
      );
      final AgonResult result = isNoted
          ? await carryOut(action)
          : _refuse(action, _unnotedProblem);
      results.add(result);

      final bool isRefused = result.problem != null && !stage.isStopped;
      final AgonChat? openChat = dependencies.agonRepository.chat;
      final bool isLeft = openChat?.findExchange(question) == null;
      if (isRefused || isLeft) {
        break;
      }
    }
  } finally {
    stage.finishCarryingOut();
  }
  return results;
}

List<AgonResult> refuseStoppedAnswer(AgonExchange exchange) {
  final AnswerCommands commands = readAnswerCommands(exchange.answers);
  return <AgonResult>[
    for (final AgonAction action in commands.actions)
      _refuse(action, stoppedByUserProblem),
  ];
}

AgonResult _refuse(AgonAction action, String problem) {
  return AgonResult.withProblem(command: action.name, problem: problem);
}

AgonProgress _describeProgress(ChatMessage question, List<AgonResult> done) {
  return AgonProgress(
    askedAt: question.at,
    doneItemIds: <String?>[
      for (final AgonResult result in done) result.item?.id,
    ],
  );
}
