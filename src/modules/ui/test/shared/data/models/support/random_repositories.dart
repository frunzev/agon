import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/hostile_texts.dart';

const int _repositoryCountSpan = 5;

Repository randomRepository(Random random) {
  return Repository(
    address: randomHostileText(random),
    defaultBranch: randomHostileText(random),
    agentAccess: pickOne(random, AgentAccess.values),
  );
}

List<Repository> randomRepositories(Random random) {
  final List<Repository> repositories = <Repository>[];
  final int count = random.nextInt(_repositoryCountSpan);
  for (int i = 0; i < count; i += 1) {
    repositories.add(randomRepository(random));
  }
  return repositories;
}
