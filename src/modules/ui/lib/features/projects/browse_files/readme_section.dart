import 'package:agent_orchestration/features/projects/browse_files/file_content_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_sizes.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

const String _readmeName = 'readme.md';

RepositoryEntry? findReadmeEntry(List<RepositoryEntry> rootEntries) {
  for (final RepositoryEntry entry in rootEntries) {
    final bool isReadme =
        entry.kind == RepositoryEntryKind.file &&
        entry.name.toLowerCase() == _readmeName;
    if (isReadme) {
      return entry;
    }
  }
  return null;
}

class ReadmeSection extends StatelessWidget {
  const ReadmeSection({
    required this.readme,
    required this.repositoryPath,
    super.key,
  });

  final RepositoryFile readme;
  final String repositoryPath;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(<Widget>[
        Wrap(
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          spacing: AppSpacing.space4,
          runSpacing: AppSpacing.space2,
          children: <Widget>[
            Semantics(
              header: true,
              child: Text(
                readme.path,
                style: context.textStyles.bodyBold.merge(
                  AppTextStyles.monospace,
                ),
              ),
            ),
            Text(
              describeFileSize(readme.size),
              style: context.textStyles.bodyMuted,
            ),
          ],
        ),
        FileContentView(file: readme, repositoryPath: repositoryPath),
      ], AppSpacing.space3),
    );
  }
}
