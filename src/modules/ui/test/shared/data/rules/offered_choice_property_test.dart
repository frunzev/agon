import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:agent_orchestration/shared/data/rules/known_subscriptions.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../../bridge/support/random_agent_choice_json.dart';

List<AgentSubscription> _listOfStanding(
  AgentStanding standing,
  List<Runner> runners,
) {
  return <AgentSubscription>[
    for (final AgentKind agent in offeredAgents)
      for (final AgentSubscription subscription in listKnownSubscriptions(
        agent,
        runners,
      ))
        if (findAgentStanding(subscription: subscription, runners: runners) ==
            standing)
          subscription,
  ];
}

void main() {
  test('test_fit_choice_to_offer_property_is_offered_and_stays_so', () {
    final Random random = seededRandom(1700201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentOffer offer = pickOne(random, galleryAgentCatalog.offers);
      final Iterable<String> models = offer.models.map(
        (AgentModel model) => model.identifier,
      );
      final AgentChoice wanted = AgentChoice(
        agent: pickOne(random, AgentKind.values),
        subscriptionNumber: randomSubscription(random).number,
        model: random.nextBool()
            ? pickOne(random, models.toList())
            : randomAgentChoice(random).model,
        effort: randomAgentChoice(random).effort,
      );

      final AgentChoice fitted = fitChoiceToOffer(wanted, offer);

      final Iterable<AgentEffort> efforts = offer.efforts.map(
        (EffortLevel level) => level.effort,
      );
      expect(fitted.agent, offer.agent);
      expect(fitted.subscriptionNumber, wanted.subscriptionNumber);
      expect(models, contains(fitted.model));
      expect(
        fitted.effort,
        efforts.contains(wanted.effort) ? wanted.effort : isNull,
      );
      if (models.contains(wanted.model)) {
        expect(fitted.model, wanted.model);
      }
      expect(fitChoiceToOffer(fitted, offer), fitted);
    }
  });

  test(
    'test_find_default_choice_property_never_an_agent_that_is_not_added',
    () {
      final Random random = seededRandom(1700202);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Runner> runners = randomReportingRunners(random);
        final List<AgentSubscription> addedAgents = _listOfStanding(
          AgentStanding.added,
          runners,
        );
        final List<AgentSubscription> usableAgents = addedAgents.isEmpty
            ? _listOfStanding(AgentStanding.unknown, runners)
            : addedAgents;

        final AgentChoice? choice = findDefaultChoice(
          catalog: galleryAgentCatalog,
          runners: runners,
        );

        expect(choice == null, usableAgents.isEmpty);
        if (choice != null) {
          expect(usableAgents, contains(choice.subscription));
          final AgentOffer offer = galleryAgentCatalog.findOffer(
            choice.agent,
          )!;
          expect(choice.model, offer.defaultModel);
        }
      }
    },
  );
}
