import 'package:agent_orchestration/features/projects/browse_files/tree_indent.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const String emptyBranchText = 'No files on this branch yet.';
const String emptyFolderText = 'Empty folder';
const String emptyFolderNoteKeySuffix = '/(empty)';
const double _markerAndGapWidth = (AppSizes.iconSmall + AppSpacing.space2) * 2;

class EmptyFolderNote extends StatelessWidget {
  const EmptyFolderNote({
    required this.depth,
    required this.message,
    super.key,
  });

  final int depth;
  final String message;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildIndentedNote);
  }

  Widget _buildIndentedNote(BuildContext context, BoxConstraints limits) {
    final double indent = describeTreeIndent(
      depth: depth,
      rowWidth: limits.maxWidth,
    );

    return Padding(
      padding: EdgeInsets.fromLTRB(
        indent + _markerAndGapWidth,
        AppSpacing.space2,
        AppSpacing.space3,
        AppSpacing.space2,
      ),
      child: Text(message, style: context.textStyles.bodyMuted),
    );
  }
}
