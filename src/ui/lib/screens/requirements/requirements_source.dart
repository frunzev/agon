import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/files/branch_choice.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';

const String requirementsFolder = 'requirements';
const String _rootFolder = '';
const String _featureSuffix = '.feature';
const String _metadataFileName = 'metadata.json';
const String _noBranchText = 'This repo has no branches yet.';

sealed class RequirementsLoad {
  const RequirementsLoad();
}

final class RequirementsWithoutRunner extends RequirementsLoad {
  const RequirementsWithoutRunner();
}

final class LoadedRequirements extends RequirementsLoad {
  LoadedRequirements({
    required this.repositoryAddress,
    required List<String> features,
    required List<RequirementScenario> scenarios,
    required this.findings,
  }) : features = List<String>.unmodifiable(features),
       scenarios = List<RequirementScenario>.unmodifiable(scenarios);

  final String repositoryAddress;
  final List<String> features;
  final List<RequirementScenario> scenarios;
  final AgentFindingsByScenario findings;
}

Future<RequirementsLoad> loadRequirements({
  required FileRepository fileRepository,
  required ProjectId projectId,
  required Repository repository,
}) async {
  final RepositoryFileSource source = await fileRepository.openRepository(
    projectId: projectId,
    repositoryAddress: repository.address,
    preferredRunnerId: null,
  );
  if (source is! FilesFromRunner) {
    return const RequirementsWithoutRunner();
  }

  final String? branch = chooseInitialBranch(
    source: source,
    requestedBranch: null,
    defaultBranch: repository.defaultBranch,
  );
  if (branch == null) {
    throw PeopleFacingRefusal(_noBranchText);
  }
  final RepositoryBranchLocation location = RepositoryBranchLocation(
    projectId: projectId,
    repositoryAddress: repository.address,
    runnerId: source.runnerId,
    branch: branch,
  );
  final List<RepositoryEntry> entries = await _listRequirementFiles(
    fileRepository: fileRepository,
    location: location,
  );

  final List<String> features = <String>[];
  final List<RequirementScenario> scenarios = <RequirementScenario>[];
  AgentFindingsByScenario findings = <String, Map<String, AgentFindings>>{};
  for (final RepositoryEntry entry in entries) {
    if (entry.kind != RepositoryEntryKind.file) {
      continue;
    }
    final bool isFeature = entry.name.endsWith(_featureSuffix);
    final bool isMetadata = entry.name == _metadataFileName;
    if (!isFeature && !isMetadata) {
      continue;
    }
    final String text = await _readText(
      fileRepository: fileRepository,
      location: location,
      path: '$requirementsFolder/${entry.name}',
    );
    if (isMetadata) {
      findings = parseAgentFindings(text);
      continue;
    }
    features.add(entry.name);
    scenarios.addAll(
      parseRequirementScenarios(feature: entry.name, text: text),
    );
  }
  features.sort();

  return LoadedRequirements(
    repositoryAddress: repository.address,
    features: features,
    scenarios: scenarios,
    findings: findings,
  );
}

Future<List<RepositoryEntry>> _listRequirementFiles({
  required FileRepository fileRepository,
  required RepositoryBranchLocation location,
}) async {
  final List<RepositoryEntry> rootEntries = await fileRepository.listFolder(
    location: location,
    folder: _rootFolder,
  );
  final bool hasFolder = rootEntries.any(
    (RepositoryEntry entry) =>
        entry.name == requirementsFolder &&
        entry.kind == RepositoryEntryKind.folder,
  );
  if (!hasFolder) {
    return const <RepositoryEntry>[];
  }
  return await fileRepository.listFolder(
    location: location,
    folder: requirementsFolder,
  );
}

Future<String> _readText({
  required FileRepository fileRepository,
  required RepositoryBranchLocation location,
  required String path,
}) async {
  final RepositoryFile file = await fileRepository.readFile(
    location: location,
    path: path,
  );
  final FilePreview preview = file.preview;
  if (preview is TextFilePreview) {
    return preview.text;
  }
  throw PeopleFacingRefusal('$path cannot be read as text');
}
