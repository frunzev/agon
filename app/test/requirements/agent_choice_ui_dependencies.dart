import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes/fake_runner_repository.dart';
import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../support/app_harness.dart';

AgentOffer findOfferNamed(String agentName) {
  return galleryAgentCatalog.offers.singleWhere(
    (AgentOffer offer) => offer.name == agentName,
  );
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
  required AgentKind agent,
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
              if (reported.agent != agent) reported,
            RunnerAgent(
              agent: agent,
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
