import 'package:agent_orchestration/shared/data/models/repository_files.dart';

const String requirementsFolder = 'requirements';
const String requirementMetadataPath =
    '$requirementsFolder/$_metadataFileName';
const String _metadataFileName = 'metadata.json';
const String _rootFolder = '';
const String _sourceFolder = 'src';
const String _modulesFolder = '$_sourceFolder/modules';
const String _featuresFolderName = 'features';
const String _featureSuffix = '.feature';

typedef ListFolder = Future<List<RepositoryEntry>> Function(String folder);

typedef RequirementFiles = ({List<String> featurePaths, bool hasMetadata});

String readLastPart(String path) => path.split('/').last;

String nameFeature(String path, {required bool sharesFileName}) {
  return sharesFileName ? path : readLastPart(path);
}

Set<String> findSharedFileNames(List<String> featurePaths) {
  final Set<String> seen = <String>{};
  return <String>{
    for (final String path in featurePaths)
      if (!seen.add(readLastPart(path))) readLastPart(path),
  };
}

Future<RequirementFiles> findRequirementFiles({
  required ListFolder listFolder,
}) async {
  Future<List<RepositoryEntry>> openFolder(
    List<RepositoryEntry> siblings,
    String path,
  ) async {
    final bool isThere = _holds(
      siblings,
      readLastPart(path),
      RepositoryEntryKind.folder,
    );
    return isThere ? await listFolder(path) : const <RepositoryEntry>[];
  }

  final List<RepositoryEntry> root = await listFolder(_rootFolder);
  final List<RepositoryEntry> requirements = await openFolder(
    root,
    requirementsFolder,
  );
  final List<RepositoryEntry> modules = await openFolder(
    await openFolder(root, _sourceFolder),
    _modulesFolder,
  );

  final List<String> featurePaths = <String>[
    for (final RepositoryEntry entry in requirements)
      if (entry.kind == RepositoryEntryKind.file &&
          entry.name.endsWith(_featureSuffix))
        '$requirementsFolder/${entry.name}',
  ];
  for (final RepositoryEntry module in modules) {
    final String modulePath = '$_modulesFolder/${module.name}';
    final String featuresPath = '$modulePath/$_featuresFolderName';
    final List<RepositoryEntry> features = await openFolder(
      await openFolder(modules, modulePath),
      featuresPath,
    );
    for (final RepositoryEntry feature in features) {
      final String featurePath = '$featuresPath/${feature.name}';
      final String fileName = '${feature.name}$_featureSuffix';
      final List<RepositoryEntry> parts = await openFolder(
        features,
        featurePath,
      );
      if (_holds(parts, fileName, RepositoryEntryKind.file)) {
        featurePaths.add('$featurePath/$fileName');
      }
    }
  }
  featurePaths.sort(
    (String one, String other) =>
        readLastPart(one).compareTo(readLastPart(other)),
  );

  return (
    featurePaths: List<String>.unmodifiable(featurePaths),
    hasMetadata: _holds(
      requirements,
      _metadataFileName,
      RepositoryEntryKind.file,
    ),
  );
}

bool _holds(
  List<RepositoryEntry> entries,
  String name,
  RepositoryEntryKind kind,
) {
  return entries.any(
    (RepositoryEntry entry) => entry.name == name && entry.kind == kind,
  );
}
