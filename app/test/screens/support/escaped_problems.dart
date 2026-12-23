import 'dart:async';

typedef PumpedAction = Future<void> Function();

Future<List<Object>> collectEscapedProblems(PumpedAction action) async {
  final List<Object> escapedProblems = <Object>[];
  await runZonedGuarded<Future<void>>(
    action,
    (Object problem, StackTrace _) => escapedProblems.add(problem),
  );
  return escapedProblems;
}
