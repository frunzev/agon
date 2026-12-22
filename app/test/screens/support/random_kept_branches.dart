import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';

const int _mostKeptBranches = 2;
const int _branchNumberSpan = 1000;

List<KeptBranch> randomKeptBranches(Random random) {
  final int count = random.nextInt(_mostKeptBranches + 1);
  return <KeptBranch>[
    for (int index = 0; index < count; index += 1)
      KeptBranch(
        repositoryAddress: 'github.com/acme/repo-$index',
        branch: 'task/kept-${random.nextInt(_branchNumberSpan)}',
        runner: DeviceId('runner-$index'),
      ),
  ];
}
