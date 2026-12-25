import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/screens/chat/agent_field_selects.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_agent_choice_json.dart';
import '../../support/random_inputs.dart';

void main() {
  test('test_build_agent_fields_property_only_offered_agents_have_fields', () {
    final Random random = seededRandom(1700801);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentCatalog catalog = AgentCatalog(
        offers: <AgentOffer>[
          for (final AgentOffer offer in galleryAgentCatalog.offers)
            if (random.nextBool()) offer,
        ],
      );
      final AgentChoice choice = randomAgentChoice(random);

      final List<Widget> fields = buildAgentFields(
        choice: choice,
        catalog: catalog,
        runners: galleryRunners,
        onChosen: (AgentChoice _) {},
      );

      final AgentOffer? offer = catalog.findOffer(choice.agent);
      expect(
        <String>[
          for (final FormFieldBlock field
              in fields.whereType<FormFieldBlock>())
            field.label,
        ],
        <String>[
          if (offer != null) ...<String>[agentMenuLabel, modelMenuLabel],
          if (offer != null && offer.efforts.isNotEmpty) effortMenuLabel,
        ],
      );
    }
  });
}
