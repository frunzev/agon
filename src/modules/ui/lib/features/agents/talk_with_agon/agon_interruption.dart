import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';

const String _closedAppCause = 'The app was closed.';

enum AgonInterruption {
  stoppedByUser(
    problem: stoppedByUserProblem,
    cause: 'You stopped Agon.',
    outcome: 'not done',
  ),
  closedDuring(
    problem:
        'The app was closed during this. Look whether it was done, and ask '
        'the user before you change anything',
    cause: _closedAppCause,
    outcome: 'perhaps not done',
  ),
  closedBefore(
    problem:
        'The app was closed before this, so it was not done. Ask the user '
        'before you change anything',
    cause: _closedAppCause,
    outcome: 'not done',
  );

  AgonInterruption({
    required this.problem,
    required this.cause,
    required this.outcome,
  });

  final String problem;
  final String cause;
  final String outcome;
}

List<String> describeInterruptions(List<AgonResult> results) {
  final List<String> lines = <String>[];
  for (final AgonInterruption interruption in AgonInterruption.values) {
    final int commandCount = results
        .where((AgonResult result) => result.problem == interruption.problem)
        .length;
    if (commandCount > 0) {
      final String commands = describeCount(
        commandCount,
        singular: 'thing was',
        plural: 'things were',
      );
      lines.add('${interruption.cause} $commands ${interruption.outcome}.');
    }
  }
  return lines;
}

bool isInterruption(String problem) {
  return AgonInterruption.values.any(
    (AgonInterruption interruption) => interruption.problem == problem,
  );
}
