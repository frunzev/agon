import 'package:agent_orchestration/features/projects/browse_files/file_frames.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_text.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/empty_state_frame.dart';
import 'package:flutter/widgets.dart';

const String unavailablePreviewTitle = "Can't preview this file";

class UnavailablePreview extends StatelessWidget {
  const UnavailablePreview({
    required this.fileName,
    required this.reason,
    required this.repositoryPath,
    super.key,
  });

  final String fileName;
  final PreviewUnavailableReason reason;
  final String repositoryPath;

  @override
  Widget build(BuildContext context) {
    return FileFrame(
      child: EmptyStateFrame(
        title: unavailablePreviewTitle,
        children: <Widget>[
          Text(describeUnavailablePreview(fileName: fileName, reason: reason)),
          Text(
            describeOwnCloneHint(repositoryPath),
            style: context.textStyles.body.copyWith(
              color: context.colors.inkMuted,
            ),
          ),
        ],
      ),
    );
  }
}
