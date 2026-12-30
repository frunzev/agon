import 'dart:math';

import 'package:agent_orchestration/shared/chat/message_box_room.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/chat/runner_select.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/fakes.dart';
import '../../support/gallery/gallery_agent_catalog.dart';
import '../../support/random_inputs.dart';
import '../../support/random_runner_agents.dart';

SelectField<T> _findSelect<T>(List<Widget> selects) {
  return selects.whereType<SelectField<T>>().single;
}

List<SelectOption<T>> _listOptions<T>(SelectField<T> select) {
  return select.entries.whereType<SelectOption<T>>().toList();
}

void main() {
  test('test_build_agent_select_property_offers_exactly_the_added_ones', () {
    final Random random = seededRandom(1700501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomReportingRunners(random);
      final List<AgentChoice> chosen = <AgentChoice>[];
      final SelectField<AgentSubscription> select = buildAgentSelect(
        choice: AgentChoice(agent: pickOne(random, AgentKind.values)),
        catalog: galleryAgentCatalog,
        runners: runners,
        room: pickOne(random, MessageBoxRoom.values),
        onChosen: chosen.add,
      ) as SelectField<AgentSubscription>;

      final List<SelectOption<AgentSubscription>> options = _listOptions(
        select,
      );
      final Set<AgentSubscription> added = <AgentSubscription>{
        for (final Runner runner in runners)
          for (final RunnerAgent reported in runner.agents)
            if (reported.state == AgentLoginState.loggedIn &&
                offeredAgents.contains(reported.agent))
              reported.subscription,
      };
      expect(
        options.map((SelectOption<AgentSubscription> option) => option.value),
        unorderedEquals(added),
      );
      final Iterable<String> hints = select.entries
          .whereType<SelectGroupHeading<AgentSubscription>>()
          .map(
            (SelectGroupHeading<AgentSubscription> heading) => heading.label,
          );
      expect(hints, <String>[if (added.isEmpty) noAddedAgentText]);

      for (final SelectOption<AgentSubscription> option in options) {
        expect(option.isEnabled, isTrue);

        select.onChanged(option.value);
        final AgentOffer offer = galleryAgentCatalog.findOffer(
          option.value.agent,
        )!;
        expect(chosen.last.subscription, option.value);
        expect(chosen.last.model, offer.defaultModel);
      }
    }
  });

  test('test_build_model_and_effort_selects_property_keep_the_other_part', () {
    final Random random = seededRandom(1700502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentOffer offer = pickOne(random, galleryAgentCatalog.offers);
      final AgentChoice choice = AgentChoice(
        agent: offer.agent,
        model: offer.defaultModel,
        effort: offer.efforts.isEmpty
            ? null
            : pickOne(random, offer.efforts).effort,
      );
      final List<AgentChoice> chosen = <AgentChoice>[];
      final List<Widget> selects = buildModelAndEffortSelects(
        choice: choice,
        offer: offer,
        room: pickOne(random, MessageBoxRoom.values),
        onChosen: chosen.add,
      );

      final AgentModel model = pickOne(random, offer.models);
      _findSelect<String?>(selects).onChanged(model.identifier);
      expect(chosen.last.model, model.identifier);
      expect(chosen.last.effort, choice.effort);

      expect(selects, hasLength(offer.efforts.isEmpty ? 1 : 2));
      if (offer.efforts.isNotEmpty) {
        final EffortLevel level = pickOne(random, offer.efforts);
        _findSelect<AgentEffort?>(selects).onChanged(level.effort);
        expect(chosen.last.effort, level.effort);
        expect(chosen.last.model, choice.model);
      }
    }
  });

  test('test_list_entries_property_only_ready_runners_can_be_chosen', () {
    final Random random = seededRandom(1700503);
    final AppDependencies dependencies = buildGalleryDependencies();
    final List<Runner> runners = dependencies.runnerRepository.listRunners();

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentSubscription subscription = randomSubscription(random);
      final RunnerSwitching switching = pickOne(
        random,
        RunnerSwitching.values,
      );
      final RunnerTarget chosen = pickOne(random, <RunnerTarget>[
        const AnyFreeRunner(),
        for (final Runner runner in runners) SpecificRunner(runner.deviceId),
      ]);
      final Iterable<SelectOption<RunnerTarget>> options = RunnerMenu(
        dependencies: dependencies,
        subscription: subscription,
        switching: switching,
      ).listEntries(chosen).whereType<SelectOption<RunnerTarget>>();

      expect(options, hasLength(runners.length + 1));
      for (final SelectOption<RunnerTarget> option in options) {
        final RunnerTarget target = option.value;
        if (switching == RunnerSwitching.needsNewChat && target != chosen) {
          expect(option.isEnabled, isFalse);
        }
        if (target is SpecificRunner && option.isEnabled) {
          final Runner runner = runners.singleWhere(
            (Runner listed) => listed.deviceId == target.deviceId,
          );
          expect(runner.online && runner.acceptingNewRuns, isTrue);
        }
      }
    }
  });

  test('test_describe_free_slots_property_counts_slots_and_names_labels', () {
    final Random random = seededRandom(1700504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = randomReportingRunner(
        random,
        DeviceId('runner-$i'),
      );

      final String description = describeFreeSlots(runner);

      expect(
        description,
        startsWith('${runner.slotsTotal - runner.slotsBusy} '),
      );
      for (final String label in runner.labels) {
        expect(description, contains(label));
      }
    }
  });
}
