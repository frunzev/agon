import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:flutter/foundation.dart';

const Duration _pauseBeforeAskingAgain = Duration(seconds: 1);
const int _notActiveServerStatus = 421;
const int _firstServerErrorStatus = 500;

Future<Answer?> askUntilServerAnswers<Answer>(
  AsyncValueGetter<Answer> ask, {
  required ValueGetter<bool> isUnwanted,
}) async {
  while (!isUnwanted()) {
    try {
      return await ask();
    } on Object catch (problem) {
      if (!_isPassing(problem)) {
        rethrow;
      }
    }
    await Future<void>.delayed(_pauseBeforeAskingAgain);
  }
  return null;
}

bool _isPassing(Object problem) {
  return switch (problem) {
    AppServerUnreachable() => true,
    AppServerRefusal(:final int status) =>
      status == _notActiveServerStatus || status >= _firstServerErrorStatus,
    _ => false,
  };
}
