import 'dart:math';

import 'package:agent_orchestration/shared/data/models/repository_files.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/random_typed_values.dart';

RepositoryBranchLocation randomBranchLocation(Random random) {
  return RepositoryBranchLocation(
    projectId: randomProjectId(random),
    repositoryAddress: randomText(random),
    runnerId: randomDeviceId(random),
    branch: randomText(random),
  );
}
