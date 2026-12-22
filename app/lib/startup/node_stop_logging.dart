import 'dart:developer' as developer;

const String _logName = 'node_stop';

void logNodeStopProblem(Object problem, StackTrace stackTrace) {
  developer.log(
    'Could not stop the node before the app exits: $problem',
    name: _logName,
    error: problem,
    stackTrace: stackTrace,
  );
}
