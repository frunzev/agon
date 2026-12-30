import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';

const String _addressSeparator = '/';
const String _gitSuffix = '.git';

typedef RepositoryFilePlace = ({String repositoryAddress, String path});

RepositoryFilePlace? locateTaskFile({
  required String taskPath,
  required List<Repository> repositories,
}) {
  final String folder = readRepositoryFolder(taskPath);
  for (final Repository repository in repositories) {
    if (_nameRepositoryFolder(repository.address) == folder) {
      return (
        repositoryAddress: repository.address,
        path: readPathInRepository(taskPath),
      );
    }
  }
  return null;
}

String _nameRepositoryFolder(String address) {
  final LocalFolderAddress? folder = parseLocalFolderAddress(address);
  final String name = folder == null
      ? address.split(_addressSeparator).last
      : describeFolderName(folder.path);
  if (name.endsWith(_gitSuffix)) {
    return name.substring(0, name.length - _gitSuffix.length);
  }
  return name;
}
