import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';

import '../../../support/random_inputs.dart';
import 'run_steps_section_scenes.dart';

typedef SectionWithChosenRoundsStep = ({SectionInputs inputs, RunStep step});

Future<void> pumpFreshSection(
  WidgetTester tester, {
  required Random random,
  required SectionInputs inputs,
}) async {
  await pumpSection(
    tester,
    random: random,
    section: buildSection(inputs, key: UniqueKey()),
  );
}

Future<SectionInputs> pumpRandomSection(
  WidgetTester tester,
  Random random,
) async {
  final SectionInputs inputs = randomSectionInputs(random);
  await pumpFreshSection(tester, random: random, inputs: inputs);
  return inputs;
}

Future<SectionInputs> pumpRandomSectionWithRounds(
  WidgetTester tester,
  Random random,
) async {
  final SectionInputs inputs = randomSectionInputsWithRounds(random);
  await pumpFreshSection(tester, random: random, inputs: inputs);
  return inputs;
}

Future<SectionWithChosenRoundsStep> pumpSectionWithChosenRoundsStep(
  WidgetTester tester,
  Random random,
) async {
  final SectionInputs inputs = randomSectionInputsWithRounds(random);
  final RunStep step = pickOne(random, listStepsWithRounds(inputs.run));
  await pumpFreshSection(tester, random: random, inputs: inputs);
  return (inputs: inputs, step: step);
}
