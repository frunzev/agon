import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';

const String keptBranchesTitle = 'You denied the push';

List<TextSegment> describeKeptBranch({
  required KeptBranch kept,
  required DeviceNames deviceNames,
}) {
  final String repository = describeRepositoryPath(kept.repositoryAddress);
  final String runnerName = deviceNames.describeDevice(kept.runner);

  return <TextSegment>[
    TextSegment('The commits of $repository stay on '),
    TextSegment.monospace(kept.branch),
    TextSegment(' on $runnerName.'),
  ];
}
