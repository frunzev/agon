import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import '../support/app_harness.dart';
import '../support/fakes/fake_runner_repository.dart';
import '../support/gallery/gallery_agent_catalog.dart';

const int _mostSubscriptions = 9;

AgentOffer findOfferNamed(String agentName) {
  return galleryAgentCatalog.offers.singleWhere(
    (AgentOffer offer) => offer.name == agentName,
  );
}

AgentSubscription findSubscriptionNamed(String name) {
  for (final AgentKind agent in AgentKind.values) {
    for (int number = 1; number <= _mostSubscriptions; number += 1) {
      final AgentSubscription subscription = AgentSubscription(agent, number);
      if (subscription.label == name) {
        return subscription;
      }
    }
  }
  throw ArgumentError('no agent is called $name');
}

Runner _reportAgents(Runner runner, List<RunnerAgent> agents) {
  return Runner(
    deviceId: runner.deviceId,
    labels: runner.labels,
    slotsTotal: runner.slotsTotal,
    slotsBusy: runner.slotsBusy,
    link: runner.link,
    online: runner.online,
    acceptingNewRuns: runner.acceptingNewRuns,
    offers: runner.offers,
    allowedHosts: runner.allowedHosts,
    agents: agents,
  );
}

AppDependencies reportLoginState({
  required AppDependencies dependencies,
  required AgentSubscription subscription,
  required AgentLoginState state,
}) {
  return replaceRepositories(
    dependencies,
    runnerRepository: FakeRunnerRepository(
      runners: <Runner>[
        for (final Runner runner
            in dependencies.runnerRepository.listRunners())
          _reportAgents(runner, <RunnerAgent>[
            for (final RunnerAgent reported in runner.agents)
              if (reported.subscription != subscription) reported,
            RunnerAgent(
              agent: subscription.agent,
              subscriptionNumber: subscription.number,
              place: AgentPlace.container,
              state: state,
            ),
          ]),
      ],
      deviceRepository: dependencies.deviceRepository,
      workspaceRepository: dependencies.workspaceRepository,
      thisDeviceOffers: null,
      thisRunnerProblem: null,
    ),
  );
}
