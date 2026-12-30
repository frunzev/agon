import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart';

import '../../support/random_file_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> repositoryFileConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'repository_branches_view',
    buildJson: randomRepositoryBranchesJson,
    decode: RepositoryBranchesView.fromJson,
  ),
  EncodableRow(
    typeName: 'available_repository_branches',
    buildJson: randomAvailableRepositoryBranchesJson,
    decode: RepositoryBranchesView.fromJson,
  ),
  EncodableRow(
    typeName: 'unavailable_repository_branches',
    buildJson: randomUnavailableRepositoryBranchesJson,
    decode: RepositoryBranchesView.fromJson,
  ),
  EncodableRow(
    typeName: 'file_runner',
    buildJson: randomFileRunnerJson,
    decode: FileRunner.fromJson,
  ),
  EncodableRow(
    typeName: 'repository_holder',
    buildJson: randomRepositoryHolderJson,
    decode: RepositoryHolder.fromJson,
  ),
  EncodableRow(
    typeName: 'repository_entry',
    buildJson: randomRepositoryEntryJson,
    decode: RepositoryEntry.fromJson,
  ),
  EncodableRow(
    typeName: 'repository_folder_view',
    buildJson: randomRepositoryFolderJson,
    decode: RepositoryFolderView.fromJson,
  ),
  EncodableRow(
    typeName: 'repository_file_view',
    buildJson: randomRepositoryFileJson,
    decode: RepositoryFileView.fromJson,
  ),
];

Object? randomAvailableRepositoryBranchesJson(Random random) {
  return randomJsonOfKind<AvailableRepositoryBranches>(
    random: random,
    buildJson: randomRepositoryBranchesJson,
    decode: RepositoryBranchesView.fromJson,
  );
}

Object? randomUnavailableRepositoryBranchesJson(Random random) {
  return randomJsonOfKind<UnavailableRepositoryBranches>(
    random: random,
    buildJson: randomRepositoryBranchesJson,
    decode: RepositoryBranchesView.fromJson,
  );
}
