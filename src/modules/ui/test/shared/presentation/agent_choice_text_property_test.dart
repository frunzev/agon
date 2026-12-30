import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/presentation/agent_choice_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/gallery/gallery_agent_catalog.dart';
import '../../support/random_inputs.dart';

void main() {
  test('test_describe_agent_choice_property_names_the_offered_parts', () {
    final Random random = seededRandom(1230101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentOffer offer = pickOne(random, galleryAgentCatalog.offers);
      final AgentModel model = pickOne(random, offer.models);
      final EffortLevel? level = offer.efforts.isEmpty
          ? null
          : pickOne(random, offer.efforts);

      final String text = describeAgentChoice(
        choice: AgentChoice(
          agent: offer.agent,
          model: model.identifier,
          effort: level?.effort,
        ),
        catalog: galleryAgentCatalog,
      );

      expect(text.split(' · '), <String>[
        offer.name,
        model.name,
        ?level?.name,
      ]);
    }
  });

  test('test_describe_agent_choice_property_unknown_models_read_as_the_'
      'default', () {
    final Random random = seededRandom(1230102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentKind agent = pickOne(random, AgentKind.values);
      final AgentChoice unknown = AgentChoice(
        agent: agent,
        model: 'unknown-${randomText(random)}',
      );

      expect(
        describeAgentChoice(choice: unknown, catalog: galleryAgentCatalog),
        describeAgentChoice(
          choice: AgentChoice(agent: agent),
          catalog: galleryAgentCatalog,
        ),
      );
    }
  });

  test('test_describe_agent_choice_property_always_says_something', () {
    final AgentCatalog emptyCatalog = AgentCatalog(
      offers: const <AgentOffer>[],
    );

    expect(
      describeAgentChoice(choice: null, catalog: galleryAgentCatalog),
      notSetUpText,
    );
    for (final AgentKind agent in AgentKind.values) {
      expect(
        describeAgentChoice(
          choice: AgentChoice(agent: agent),
          catalog: emptyCatalog,
        ),
        agent.label,
      );
    }
  });
}
