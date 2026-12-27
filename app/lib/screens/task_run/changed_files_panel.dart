import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/run_files.dart';
import 'package:agent_orchestration/data/rules/shown_file_change.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/count_text.dart';
import 'package:agent_orchestration/screens/chat/file_change_view.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';
import 'package:agent_orchestration/widgets/change_counts.dart';
import 'package:agent_orchestration/widgets/clickable.dart';
import 'package:agent_orchestration/widgets/headed_panel.dart';

const String closeChangesLabel = 'Close changes';

class ChangedFilesPanel extends StatefulWidget {
  const ChangedFilesPanel({
    required this.run,
    required this.onFileOpened,
    required this.onClosed,
    super.key,
  });

  final Run run;
  final ValueChanged<String> onFileOpened;
  final VoidCallback onClosed;

  @override
  State<ChangedFilesPanel> createState() => _ChangedFilesPanelState();
}

class _ChangedFilesPanelState extends State<ChangedFilesPanel> {
  final Set<String> _unfoldedPaths = <String>{};

  @override
  Widget build(BuildContext context) {
    final List<ChangedFile> files = listChangedFiles(widget.run);
    final String title = describeCount(
      files.length,
      singular: 'changed file',
      plural: 'changed files',
    );
    return HeadedPanel(
      icon: AppIconKind.edit,
      title: Text(
        title,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: context.textStyles.small.copyWith(
          fontWeight: AppFontWeights.bold,
        ),
      ),
      actions: <Widget>[
        AppIconButton.panelHead(
          label: closeChangesLabel,
          icon: AppIconKind.close,
          onPressed: widget.onClosed,
        ),
      ],
      body: Expanded(
        child: SingleChildScrollView(
          primary: false,
          padding: const EdgeInsets.all(AppSpacing.space3),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: AppSpacing.space2,
            children: <Widget>[
              for (final ChangedFile file in files)
                ..._buildFile(context, file),
            ],
          ),
        ),
      ),
    );
  }

  List<Widget> _buildFile(BuildContext context, ChangedFile file) {
    final String shownPath = shortenTaskPath(run: widget.run, path: file.path);
    final bool isUnfolded = _unfoldedPaths.contains(file.path);
    return <Widget>[
      Semantics(
        button: true,
        expanded: isUnfolded,
        child: Clickable(
          onTap: () => _toggle(file.path),
          child: _buildRow(context, file, shownPath),
        ),
      ),
      if (isUnfolded)
        for (final ShownFileChange change in file.changes)
          FileChangeView(
            change: change,
            shownPath: shownPath,
            onFileOpened: change.kind == FileDiffKind.deleted
                ? null
                : () => widget.onFileOpened(file.path),
          ),
    ];
  }

  Widget _buildRow(BuildContext context, ChangedFile file, String shownPath) {
    final bool isUnfolded = _unfoldedPaths.contains(file.path);
    return ConstrainedBox(
      constraints: const BoxConstraints(minHeight: AppSpacing.space6),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(
            isUnfolded ? AppIconKind.chevronDown : AppIconKind.chevronRight,
            size: AppIconSize.chevron,
            color: context.colors.inkMuted,
          ),
          Expanded(
            child: Text(
              shownPath,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.textStyles.small.merge(AppTextStyles.monospace),
            ),
          ),
          ChangeCounts(
            addedCount: file.addedCount,
            removedCount: file.removedCount,
          ),
        ],
      ),
    );
  }

  void _toggle(String path) {
    setState(() {
      if (!_unfoldedPaths.remove(path)) {
        _unfoldedPaths.add(path);
      }
    });
  }
}
