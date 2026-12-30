import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_settings.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/random_agent_choice_json.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../../../support/runner_memberships.dart';

AgentChoice _randomAddedChoice(Random random) {
  return randomChoiceOf(random, pickOne(random, offeredAgents));
}

void main() {
  test('test_pick_choice_property_the_next_start_shows_it_again', () async {
    final Random random = seededRandom(90701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgentCatalog catalog = dependencies.agentCatalogRepository.catalog;
      final AgentChoice picked = randomAgentChoice(random);
      final AgonMessageSettings settings = AgonMessageSettings(
        dependencies: dependencies,
      );

      await settings.pickChoice(picked);
      final AgonMessageSettings reopened = AgonMessageSettings(
        dependencies: dependencies,
      );
      await reopened.restoreChoice();

      final List<Runner> runners = dependencies.runnerRepository.listRunners();
      final AgentOffer? offer = catalog.findOffer(picked.agent);
      final AgentStanding standing = findAgentStanding(
        subscription: picked.subscription,
        runners: runners,
      );
      expect(
        settings.choice,
        offer == null || standing == AgentStanding.notAdded
            ? findDefaultChoice(catalog: catalog, runners: runners)
            : fitChoiceToOffer(picked, offer),
      );
      expect(reopened.choice, settings.choice);
      settings.dispose();
      reopened.dispose();
    }
  });

  test(
    'test_pick_choice_property_a_runner_without_the_agent_is_left',
    () async {
      final Random random = seededRandom(90705);

      for (int i = 0; i < propertyIterations; i += 1) {
        final Runner runner = randomReportingRunner(
          random,
          const DeviceId('picked-runner'),
        );
        final AgonMessageSettings settings = AgonMessageSettings(
          dependencies: replaceRepositories(
            buildGalleryDependencies(),
            runnerRepository: buildMemberRunnerRepository(
              runners: <Runner>[runner],
              offers: null,
              problem: null,
            ),
          ),
        );
        final RunnerTarget pickedRunner = SpecificRunner(runner.deviceId);
        final AgentChoice picked = randomAgentChoice(random);

        settings.pickRunner(pickedRunner);
        await settings.pickChoice(picked);

        final AgentStanding standing = findAgentStanding(
          subscription: picked.subscription,
          runners: <Runner>[runner],
        );
        final bool lacksAgent = standing == AgentStanding.notAdded;
        expect(
          settings.runsOn,
          lacksAgent ? const AnyFreeRunner() : pickedRunner,
        );
        settings.dispose();
      }
    },
  );

  test('test_restore_choice_property_never_replaces_a_newer_pick', () async {
    final Random random = seededRandom(90702);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      await dependencies.agentChoiceStore.saveChoice(
        randomAgentChoice(random),
      );
      final AgonMessageSettings settings = AgonMessageSettings(
        dependencies: dependencies,
      );

      final Future<void> restoring = settings.restoreChoice();
      final Future<void> picking = settings.pickChoice(
        randomAgentChoice(random),
      );
      final AgentChoice? pickedChoice = settings.choice;
      await restoring;
      await picking;

      expect(settings.choice, pickedChoice);
      settings.dispose();
    }
  });

  test('test_runs_on_property_an_open_chat_keeps_its_runner', () async {
    final Random random = seededRandom(90703);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonMessageSettings settings = AgonMessageSettings(
        dependencies: dependencies,
      );
      final AgentChoice first = _randomAddedChoice(random);
      const RunnerTarget chatRunner = AnyFreeRunner();
      final RunnerTarget picked = SpecificRunner(DeviceId('runner-$i'));
      await dependencies.agonRepository.sendMessage(
        'first',
        choice: first,
        runnerOfNewChat: chatRunner,
      );

      final AgentChoice next = _randomAddedChoice(random);
      await settings.pickChoice(next);
      settings.pickRunner(picked);

      final bool goesOn = next.agent == first.agent;
      expect(settings.continuedChat == null, !goesOn);
      expect(settings.runsOn, goesOn ? chatRunner : picked);
      settings.dispose();
    }
  });
}
