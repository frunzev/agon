import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';

typedef FileReading = ({RepositoryFile? file, String? problem});

Future<FileReading> explainFileReading(
  Future<RepositoryFile> fileRequest,
) async {
  try {
    final RepositoryFile file = await fileRequest;
    return (file: file, problem: null);
  } on Object catch (problem) {
    final String? explanation = describeProblemForPeople(problem);
    if (explanation == null) {
      rethrow;
    }
    return (file: null, problem: explanation);
  }
}
