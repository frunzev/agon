import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_status_label.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/record_changes.dart';
import '../../../support/sample_runners.dart';

const String _summarySeparator = ' · ';

StatusLabel _buildLabelWithServer(Runner runner) {
  return buildRunnerStatusLabel(
    runner: runner,
    reach: findRunnerReach(runner: runner, server: galleryAppServerStatus),
  );
}

void main() {
  test('test_build_runner_status_label_property_agrees_with_the_summary', () {
    final Random random = seededRandom(108102);

    for (final Runner runner in generateRunners(random)) {
      final String summary = describeRunnerSummary(
        runner: runner,
        lastSeen: randomText(random),
      );
      final String summaryState = summary.split(_summarySeparator).first;

      final StatusLabel label = _buildLabelWithServer(runner);

      expect(label.text, summaryState, reason: summary);
    }
  });

  test('test_build_runner_status_label_property_pausing_shows_only_if_up', () {
    final Random random = seededRandom(108103);

    for (final Runner runner in generateRunners(random)) {
      final StatusLabel accepting = _buildLabelWithServer(
        runner.asAcceptingNewRuns(),
      );
      final StatusLabel paused = _buildLabelWithServer(runner.asPaused());

      expect(accepting.text == paused.text, !runner.online);
      expect(accepting.tone == StatusTone.normal, runner.online);
      expect(accepting.icon == AppIconKind.online, runner.online);
      expect(paused.tone, StatusTone.muted);
      expect(paused.icon, isNot(AppIconKind.online));
    }
  });
}
