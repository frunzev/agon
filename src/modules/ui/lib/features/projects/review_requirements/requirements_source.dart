import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/features/projects/browse_files/api.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_files.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';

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
  final RequirementFiles files = await findRequirementFiles(
    listFolder: (String folder) =>
        fileRepository.listFolder(location: location, folder: folder),
  );
  Future<String> readText(String path) => _readText(
    fileRepository: fileRepository,
    location: location,
    path: path,
  );

  final Set<String> features = <String>{};
  final List<RequirementScenario> scenarios = <RequirementScenario>[];
  final Set<String> sharedFileNames = findSharedFileNames(files.featurePaths);
  for (final String path in files.featurePaths) {
    final bool sharesFileName = sharedFileNames.contains(readLastPart(path));
    features.add(nameFeature(path, sharesFileName: sharesFileName));
    scenarios.addAll(
      parseRequirementScenarios(
        path: path,
        text: await readText(path),
        sharesFileName: sharesFileName,
      ),
    );
  }
  final AgentFindingsByScenario findings = files.hasMetadata
      ? parseAgentFindings(await readText(requirementMetadataPath))
      : <String, Map<String, AgentFindings>>{};

  return LoadedRequirements(
    repositoryAddress: repository.address,
    features: features.toList(),
    scenarios: scenarios,
    findings: findings,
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
