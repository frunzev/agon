import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_link_watch.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/escaped_problems.dart';

Widget _showNothing(BuildContext _, RunnerLink? _) => const SizedBox.shrink();

void main() {
  testWidgets(
    'test_runner_link_watch_property_a_late_answer_starts_no_new_check',
    (WidgetTester tester) async {
      final Random random = seededRandom(1810601);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Completer<RunnerLink?>> checks = <Completer<RunnerLink?>>[];
        await tester.pumpWidget(
          RunnerLinkWatch(
            checkLink: () {
              checks.add(Completer<RunnerLink?>());
              return checks.last.future;
            },
            builder: _showNothing,
          ),
        );
        await tester.pumpWidget(const SizedBox.shrink());

        checks.single.complete(pickOne(random, RunnerLink.values));
        await tester.pump(runnerLinkCheckInterval);

        expect(checks, hasLength(1));
      }
    },
  );

  testWidgets(
    'test_runner_link_watch_property_an_unexplained_problem_is_reported',
    (WidgetTester tester) async {
      final Random random = seededRandom(1810602);

      for (int i = 0; i < propertyIterations; i += 1) {
        final StateError problem = StateError(randomText(random));
        final List<Object> escapedProblems = await collectEscapedProblems(
          () => tester.pumpWidget(
            RunnerLinkWatch(
              key: ValueKey<int>(i),
              checkLink: () async => throw problem,
              builder: _showNothing,
            ),
          ),
        );

        expect(escapedProblems, <Object>[problem]);
      }
    },
  );
}
