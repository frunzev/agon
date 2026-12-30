import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';

import 'random_inputs.dart';

typedef RunnableOffer = ({
  AgentOffer offer,
  SpecificRunner target,
  String targetLabel,
});

RunnableOffer randomRunnableOffer(
  Random random,
  AppDependencies dependencies,
) {
  final Runner runner = pickOne(random, <Runner>[
    for (final Runner listed in dependencies.runnerRepository.listRunners())
      if (listed.online) listed,
  ]);
  final AgentOffer offer = pickOne(random, <AgentOffer>[
    for (final AgentOffer listed
        in dependencies.agentCatalogRepository.catalog.offers)
      if (runner.canRun(AgentSubscription(listed.agent))) listed,
  ]);
  final SpecificRunner target = SpecificRunner(runner.deviceId);
  final DeviceNames deviceNames = DeviceNames(
    dependencies.deviceRepository.listDevices(),
  );
  return (
    offer: offer,
    target: target,
    targetLabel: describeRunnerTargetText(target, deviceNames),
  );
}
