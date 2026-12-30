import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter/foundation.dart';

final class ChangeProgress {
  const ChangeProgress.refused(String this.problem) : isChanging = false;

  const ChangeProgress._({required this.isChanging, required this.problem});

  static const ChangeProgress idle = ChangeProgress._(
    isChanging: false,
    problem: null,
  );
  static const ChangeProgress changing = ChangeProgress._(
    isChanging: true,
    problem: null,
  );

  final bool isChanging;
  final String? problem;
}

Future<bool> trackChangeProgress({
  required PersonAction change,
  required ValueSetter<ChangeProgress> showProgress,
}) async {
  showProgress(ChangeProgress.changing);

  ChangeProgress outcome = ChangeProgress.idle;
  try {
    await change();
  } on Object catch (problem) {
    final String? explanation = describeProblemForPeople(problem);
    if (explanation == null) {
      rethrow;
    }
    outcome = ChangeProgress.refused(explanation);
  } finally {
    showProgress(outcome);
  }

  return outcome.problem == null;
}
