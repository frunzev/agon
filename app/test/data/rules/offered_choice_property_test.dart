import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';
import 'package:agent_orchestration/data/rules/offered_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_agent_choice_json.dart';
import '../../support/random_inputs.dart';
import '../../support/random_runner_agents.dart';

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
        final Iterable<AgentKind> usableAgents = AgentKind.values.where(
          (AgentKind agent) =>
              findAgentStanding(agent: agent, runners: runners) !=
              AgentStanding.notAdded,
        );

        final AgentChoice? choice = findDefaultChoice(
          catalog: galleryAgentCatalog,
          runners: runners,
        );

        expect(choice == null, usableAgents.isEmpty);
        if (choice != null) {
          expect(usableAgents, contains(choice.agent));
          final AgentOffer offer = galleryAgentCatalog.findOffer(
            choice.agent,
          )!;
          expect(choice.model, offer.defaultModel);
        }
      }
    },
  );
}
