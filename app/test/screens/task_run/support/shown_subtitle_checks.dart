import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'run_steps_section_scenes.dart';

Future<List<String>> pumpAndReadSubtitles(
  WidgetTester tester,
  Random random,
  SectionInputs inputs,
) async {
  await pumpSection(
    tester,
    random: random,
    section: buildSection(inputs, key: UniqueKey()),
  );
  return readShownSubtitles(tester);
}

typedef SubtitlesCheck = void Function(
  SectionInputs inputs,
  List<String> subtitles,
);

Future<void> checkEachShownSubtitles(
  WidgetTester tester, {
  required int seed,
  required SubtitlesCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final SectionInputs inputs = randomSectionInputs(random);
    final List<String> subtitles = await pumpAndReadSubtitles(
      tester,
      random,
      inputs,
    );

    check(inputs, subtitles);
  }
}
