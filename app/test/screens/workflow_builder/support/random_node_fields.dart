import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../../bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';

typedef RandomNodeFields = ({
  String kindText,
  String name,
  String? targetText,
  StepKind stepKind,
  NodeLook look,
});

RandomNodeFields randomNodeFields(Random random) {
  final String kindText = randomHostileText(random);
  final String name = randomHostileText(random);
  final String? targetText = randomOptionalHostileText(random);
  final StepKind stepKind = pickOne(random, StepKind.values);
  final NodeLook look = pickOne(random, NodeLook.values);
  return (
    kindText: kindText,
    name: name,
    targetText: targetText,
    stepKind: stepKind,
    look: look,
  );
}
