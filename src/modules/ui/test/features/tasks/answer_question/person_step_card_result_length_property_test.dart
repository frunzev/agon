import 'dart:math';

import 'package:agent_orchestration/features/tasks/answer_question/person_step_card.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/person_step_card_harness.dart';

const double _resultMaximumHeight = 160;

PersonStepCard _buildCardAfterResult(Random random, String result) {
  return PersonStepCard(
    openStep: randomCardQuestion(random),
    incomingResults: <RunStep>[
      RunStep(
        name: 'write',
        agentId: null,
        runner: null,
        status: StepStatus.done,
        startedAt: null,
        finishedAt: null,
        result: result,
        outcome: null,
        loopSource: null,
        earlierRounds: const <EarlierRound>[],
      ),
    ],
    contextLine: null,
    personStepRepository: HeldPersonStepRepository(),
  );
}

void main() {
  testWidgets('test_build_incoming_results_property_any_length_can_be_read', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(111506);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int lineCount = 1 + random.nextInt(40);
      final String lastLine = 'line $lineCount';
      await pumpCard(
        tester,
        width: randomCardWidth(random),
        card: _buildCardAfterResult(
          random,
          <String>[
            for (int line = 1; line <= lineCount; line += 1)
              '- **line $line**',
          ].join('\n'),
        ),
      );

      final Finder result = find.byType(MarkdownView);
      final Finder shownPart = find
          .ancestor(of: result, matching: find.byType(SingleChildScrollView))
          .first;
      expect(
        tester.getSize(shownPart).height,
        lessThanOrEqualTo(_resultMaximumHeight),
      );
      await tester.ensureVisible(find.text(lastLine, findRichText: true));
      await tester.pump();
      expect(
        tester.getRect(find.text(lastLine, findRichText: true)).bottom,
        lessThanOrEqualTo(tester.getRect(shownPart).bottom),
      );
    }
  });
}
