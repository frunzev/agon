import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';

import 'app_harness.dart';
import 'runner_memberships.dart';

AppDependencies turnSandboxOffIn(AppDependencies base) {
  return replaceRepositories(
    base,
    runnerRepository: buildMemberRunnerRepository(
      runners: base.runnerRepository.listRunners(),
      offers: <PlaceOffer>[
        for (final AgentPlace place in everyPlace)
          PlaceOffer(place: place, problem: null),
      ],
      problem: null,
    ),
  );
}
