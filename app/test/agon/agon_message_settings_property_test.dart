import 'dart:math';

import 'package:agent_orchestration/agon/agon_message_settings.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/offered_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../bridge/support/random_agent_choice_json.dart';
import '../support/random_inputs.dart';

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

      final AgentOffer offer = catalog.findOffer(picked.agent)!;
      expect(settings.choice, fitChoiceToOffer(picked, offer));
      expect(reopened.choice, settings.choice);
      settings.dispose();
      reopened.dispose();
    }
  });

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
      final AgentChoice first = randomAgentChoice(random);
      const RunnerTarget chatRunner = AnyFreeRunner();
      final RunnerTarget picked = SpecificRunner(DeviceId('runner-$i'));
      await dependencies.agonRepository.sendMessage(
        'first',
        choice: first,
        runnerOfNewChat: chatRunner,
      );

      final AgentChoice next = randomAgentChoice(random);
      await settings.pickChoice(next);
      settings.pickRunner(picked);

      final bool goesOn = next.agent == first.agent;
      expect(settings.continuedChat == null, !goesOn);
      expect(settings.runsOn, goesOn ? chatRunner : picked);
      settings.dispose();
    }
  });
}
