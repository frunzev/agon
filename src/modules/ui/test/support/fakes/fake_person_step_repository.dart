import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/person_answers.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:flutter/foundation.dart';

import '../rules/person_choice_matching.dart';

const String _openStepKind = 'question';

final class FakePersonStepRepository extends ChangeNotifier
    implements PersonStepRepository {
  FakePersonStepRepository({
    required List<OpenPersonStep> openSteps,
    required TaskRepository taskRepository,
  }) : _openSteps = List<OpenPersonStep>.unmodifiable(openSteps),
       _taskRepository = taskRepository {
    _taskRepository.addListener(notifyListeners);
  }

  final TaskRepository _taskRepository;
  List<OpenPersonStep> _openSteps;

  @override
  List<OpenPersonStep> listOpenPersonSteps() {
    final List<OpenPersonStep> askedSteps = <OpenPersonStep>[];
    for (final OpenPersonStep openStep in _openSteps) {
      if (_isRunStillActive(openStep)) {
        askedSteps.add(openStep);
      }
    }
    return List<OpenPersonStep>.unmodifiable(askedSteps);
  }

  @override
  Future<void> answerPersonStep({
    required RunId runId,
    required String stepName,
    required String answer,
  }) async {
    refuseBlankAnswer(answer);
    final OpenPersonStep openStep = findRecord(
      listOpenPersonSteps(),
      matches: (OpenPersonStep candidate) =>
          candidate.runId == runId && candidate.stepName == stepName,
      kind: _openStepKind,
      identifier: stepName,
    );
    final bool isUnmatched =
        openStep.choices.isNotEmpty &&
        matchChoice(answer, openStep.choices) == null;
    if (isUnmatched) {
      throw PeopleFacingRefusal(describeUnmatchedAnswer(openStep.choices));
    }

    _openSteps = removeRecord(
      _openSteps,
      matches: (OpenPersonStep candidate) => identical(candidate, openStep),
    );
    notifyListeners();
  }

  @override
  void dispose() {
    _taskRepository.removeListener(notifyListeners);
    super.dispose();
  }

  bool _isRunStillActive(OpenPersonStep openStep) {
    return isRunActive(_taskRepository.findRun(openStep.runId));
  }
}
