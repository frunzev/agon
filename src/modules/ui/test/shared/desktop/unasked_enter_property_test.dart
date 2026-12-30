import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/step_judging.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/random_desktop_steps.dart';

const List<String> _titleParts = <String>[
  'search',
  'Search',
  'search.py',
  'research',
  'Google Search',
  'python',
  '80×24',
  '~',
];
const List<String> _terminals = <String>[
  'Terminal',
  'iTerm2',
  'Console',
  'zsh',
  '-bash',
  'fish',
  'PowerShell',
  'Python Shell',
];
const List<String> _wordsWithSearchInside = <String>[
  'search.py',
  'research',
  'searches',
  'my_search',
  'google-search',
  'src/search',
  'searchable',
];

String _buildTitle(Random random) {
  final int partCount = 1 + random.nextInt(4);
  return <String>[
    for (int i = 0; i < partCount; i += 1) pickOne(random, _titleParts),
  ].join(random.nextBool() ? ' ' : ' — ');
}

ScreenElement _buildTerminal(Random random) {
  final String title = _buildTitle(random);
  final String terminal = pickOne(random, _terminals);
  return switch (random.nextInt(3)) {
    0 => buildElement(application: terminal, label: title),
    1 => buildElement(application: 'Code', label: '$title\n$terminal'),
    _ => buildElement(application: 'Code', label: '$title $terminal\nTab'),
  };
}

DesktopStep _buildEnter(Random random) {
  if (random.nextBool()) {
    return PressKeys(
      keys: const <String>['enter'],
      purpose: StepPurpose.ordinary,
    );
  }
  return TypeText(
    text: '${randomTypedText(random)}\n',
    purpose: StepPurpose.ordinary,
  );
}

void main() {
  test('test_judge_step_property_enter_in_a_terminal_always_asks', () {
    final Random random = seededRandom(7214);
    for (int i = 0; i < propertyIterations * 4; i += 1) {
      final ScreenElement terminal = _buildTerminal(random);

      expect(
        judgeStep(_buildEnter(random), terminal),
        isNot(StepPurpose.ordinary),
        reason: '${terminal.application}: ${terminal.label}',
      );
    }
  });

  test('test_judge_step_property_search_counts_only_as_a_whole_word', () {
    final Random random = seededRandom(7215);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String word = pickOne(random, _wordsWithSearchInside);

      expect(
        judgeStep(
          _buildEnter(random),
          buildElement(application: 'Chrome', label: '$word\nPage'),
        ),
        isNot(StepPurpose.ordinary),
        reason: word,
      );
      expect(
        judgeStep(
          _buildEnter(random),
          buildElement(
            application: 'Chrome',
            label: pickOne(random, searchLabels),
          ),
        ),
        StepPurpose.ordinary,
      );
    }
  });
}
