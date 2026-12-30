import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_agent.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/random_agent_choice_json.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/random_inputs.dart';

const int _leastExtraNumber = 2;
const int _extraNumberSpan = 20;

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

_LabelCase _chooseExtraSubscription(Random random) {
  final _LabelCase first = _chooseOfferedModel(random);
  final AgentSubscription extra = AgentSubscription(
    first.choice.agent,
    _leastExtraNumber + random.nextInt(_extraNumberSpan),
  );
  return (
    choice: AgentChoice(
      agent: extra.agent,
      subscriptionNumber: extra.number,
      model: first.choice.model,
    ),
    catalog: first.catalog,
    shownName: '${extra.label} · ${first.shownName}',
  );
}

_LabelCase _chooseUnofferedAgent(Random random) {
  final AgentChoice choice = randomAgentChoice(random);
  return (
    choice: choice,
    catalog: AgentCatalog(offers: const <AgentOffer>[]),
    shownName: choice.subscription.label,
  );
}

_LabelCase _chooseUnnamedModel(Random random) {
  final AgentChoice choice = randomAgentChoice(random);
  return (
    choice: choice,
    catalog: AgentCatalog(
      offers: <AgentOffer>[
        AgentOffer(
          agent: choice.agent,
          name: 'Agent ${random.nextInt(100)}',
          models: const <AgentModel>[],
          defaultModel: 'model-without-a-name',
          efforts: const <EffortLevel>[],
        ),
      ],
    ),
    shownName: choice.subscription.label,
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
        _chooseExtraSubscription(random),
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
