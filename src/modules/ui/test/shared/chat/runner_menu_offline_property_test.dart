import 'dart:math';

import 'package:agent_orchestration/shared/chat/runner_select.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/fakes/gallery_dependencies.dart';
import '../../support/random_inputs.dart';

void main() {
  test('test_list_entries_property_offline_runners_say_when_last_seen', () {
    final Random random = seededRandom(270331);
    final AppDependencies dependencies = buildGalleryDependencies();
    final List<Runner> runners = dependencies.runnerRepository.listRunners();

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunnerMenu menu = RunnerMenu(
        dependencies: dependencies,
        subscription: AgentSubscription(pickOne(random, AgentKind.values)),
        switching: pickOne(random, RunnerSwitching.values),
      );
      final Map<RunnerTarget, String?> details = <RunnerTarget, String?>{
        for (final SelectOption<RunnerTarget> option
            in menu
                .listEntries(const AnyFreeRunner())
                .whereType<SelectOption<RunnerTarget>>())
          option.value: option.detail,
      };

      for (final Runner runner in runners) {
        if (runner.online) {
          continue;
        }
        final String timeSinceSeen = describeTimeSince(
          dependencies.deviceRepository.findDevice(runner.deviceId).lastSeen,
          dependencies.clock.now(),
        );
        expect(
          details[SpecificRunner(runner.deviceId)],
          'Last seen ${timeSinceSeen.toLowerCase()}',
        );
      }
    }
  });
}
