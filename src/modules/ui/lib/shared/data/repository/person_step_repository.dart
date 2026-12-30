import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:flutter/foundation.dart';

abstract interface class PersonStepRepository implements Listenable {
  List<OpenPersonStep> listOpenPersonSteps();

  Future<void> answerPersonStep({
    required RunId runId,
    required String stepName,
    required String answer,
  });
}
