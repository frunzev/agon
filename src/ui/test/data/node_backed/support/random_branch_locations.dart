import 'dart:math';

import 'package:agent_orchestration/data/models/repository_files.dart';

import '../../../bridge/support/random_typed_values.dart';
import '../../../support/random_inputs.dart';

RepositoryBranchLocation randomBranchLocation(Random random) {
  return RepositoryBranchLocation(
    projectId: randomProjectId(random),
    repositoryAddress: randomText(random),
    runnerId: randomDeviceId(random),
    branch: randomText(random),
  );
}
