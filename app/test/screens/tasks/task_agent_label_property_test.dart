import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/screens/tasks/task_agent.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_agent_choice_json.dart';
import '../../support/fresh_app_pumps.dart';
import '../../support/random_inputs.dart';

typedef _LabelCase = ({
  AgentChoice choice,
  AgentCatalog catalog,
  String shownName,
});

_LabelCase _chooseOfferedModel(Random random) {
  final AgentOffer offer = pickOne(random, galleryAgentCatalog.offers);
  final AgentModel model = pickOne(random, offer.models);
  return (
    choice: AgentChoice(agent: offer.agent, model: model.identifier),
    catalog: galleryAgentCatalog,
    shownName: model.name,
  );
}

_LabelCase _chooseUnofferedAgent(Random random) {
  final AgentChoice choice = randomAgentChoice(random);
  return (
    choice: choice,
    catalog: AgentCatalog(offers: const <AgentOffer>[]),
    shownName: choice.agent.label,
  );
}

_LabelCase _chooseUnnamedModel(Random random) {
  final AgentChoice choice = randomAgentChoice(random);
  final String offerName = 'Agent ${random.nextInt(100)}';
  return (
    choice: choice,
    catalog: AgentCatalog(
      offers: <AgentOffer>[
        AgentOffer(
          agent: choice.agent,
          name: offerName,
          models: const <AgentModel>[],
          defaultModel: 'model-without-a-name',
          efforts: const <EffortLevel>[],
        ),
      ],
    ),
    shownName: offerName,
  );
}

void main() {
  testWidgets('test_task_agent_label_property_shows_the_closest_known_name', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142065);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      for (final _LabelCase labelCase in <_LabelCase>[
        _chooseOfferedModel(random),
        _chooseUnofferedAgent(random),
        _chooseUnnamedModel(random),
      ]) {
        await pumpInFreshAppAtRandomWidth(
          tester,
          random: random,
          child: TaskAgentLabel(
            choice: labelCase.choice,
            catalog: labelCase.catalog,
          ),
        );

        expect(find.text(labelCase.shownName), findsOneWidget);
        expect(tester.takeException(), isNull);
      }
    }
  });
}
