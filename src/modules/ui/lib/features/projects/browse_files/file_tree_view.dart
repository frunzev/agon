import 'package:agent_orchestration/features/projects/browse_files/empty_folder_note.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_sizes.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/features/projects/browse_files/repository_file_paths.dart';
import 'package:agent_orchestration/features/projects/browse_files/tree_indent.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:flutter/material.dart';

const String _rootFolder = '';
const double _expandedTurns = 0.25;
const double _collapsedTurns = 0;
const BorderRadius _rowCorners = BorderRadius.all(
  Radius.circular(AppRadii.control),
);

sealed class _TreeLine {
  const _TreeLine({required this.depth});

  final int depth;
}

final class _EntryLine extends _TreeLine {
  const _EntryLine({
    required this.entry,
    required this.path,
    required super.depth,
  });

  final RepositoryEntry entry;
  final String path;
}

final class _EmptyFolderLine extends _TreeLine {
  const _EmptyFolderLine({required this.folder, required super.depth});

  final String folder;
}

class FileTreeView extends StatelessWidget {
  const FileTreeView({
    required this.controller,
    required this.currentPath,
    required this.onOpenFile,
    super.key,
  });

  final FileTreeController controller;
  final String? currentPath;
  final ValueChanged<String> onOpenFile;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: controller, builder: _buildTree);
  }

  Widget _buildTree(BuildContext context, Widget? _) {
    final List<_TreeLine> lines = <_TreeLine>[];
    _collectLines(_rootFolder, 0, lines);
    final String? problem = controller.problem;

    return ListPanel(
      child: Padding(
        padding: const EdgeInsets.all(AppSpacing.space1),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            if (problem != null) FilesProblem(text: problem),
            for (final _TreeLine line in lines) _buildLine(line),
          ],
        ),
      ),
    );
  }

  void _collectLines(String folder, int depth, List<_TreeLine> lines) {
    final List<RepositoryEntry>? entries = controller.entriesOf(folder);
    if (entries == null) {
      return;
    }
    if (entries.isEmpty) {
      lines.add(_EmptyFolderLine(folder: folder, depth: depth));
      return;
    }

    for (final RepositoryEntry entry in entries) {
      final String path = joinRepositoryPath(folder, entry.name);
      lines.add(_EntryLine(entry: entry, path: path, depth: depth));
      final bool isOpenFolder =
          entry.kind == RepositoryEntryKind.folder &&
          controller.isExpanded(path);
      if (isOpenFolder) {
        _collectLines(path, depth + 1, lines);
      }
    }
  }

  Widget _buildLine(_TreeLine line) {
    return switch (line) {
      _EntryLine() => _buildRow(line),
      _EmptyFolderLine() => _buildEmptyNote(line),
    };
  }

  Widget _buildEmptyNote(_EmptyFolderLine line) {
    final bool isBranchRoot = line.folder == _rootFolder;

    return EmptyFolderNote(
      key: ValueKey<String>('${line.folder}$emptyFolderNoteKeySuffix'),
      depth: line.depth,
      message: isBranchRoot ? emptyBranchText : emptyFolderText,
    );
  }

  Widget _buildRow(_EntryLine line) {
    final bool isFolder = line.entry.kind == RepositoryEntryKind.folder;
    final bool isCurrent = line.path == currentPath;

    return FileTreeRow(
      key: ValueKey<String>(line.path),
      name: line.entry.name,
      size: line.entry.size,
      depth: line.depth,
      folderState: isFolder
          ? _describeFolderState(line.path)
          : FolderState.notAFolder,
      emphasis: isCurrent ? RowEmphasis.current : RowEmphasis.normal,
      onTap: isFolder
          ? () => controller.toggleFolder(line.path)
          : () => onOpenFile(line.path),
    );
  }

  FolderState _describeFolderState(String path) {
    if (controller.isExpanded(path)) {
      return FolderState.expanded;
    }
    return FolderState.collapsed;
  }
}

enum FolderState { notAFolder, collapsed, expanded }

class FileTreeRow extends StatelessWidget {
  const FileTreeRow({
    required this.name,
    required this.size,
    required this.depth,
    required this.folderState,
    required this.emphasis,
    required this.onTap,
    super.key,
  });

  final String name;
  final int? size;
  final int depth;
  final FolderState folderState;
  final RowEmphasis emphasis;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildFittedRow);
  }

  Widget _buildFittedRow(BuildContext context, BoxConstraints limits) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double controlHeight = AppSizes.controlHeightFor(layoutDensity);

    final int? fileSize = size;
    final double indent = describeTreeIndent(
      depth: depth,
      rowWidth: limits.maxWidth,
    );

    return Semantics(
      button: true,
      expanded: _describeExpandedState(),
      child: InkWell(
        onTap: onTap,
        mouseCursor: WidgetStateMouseCursor.clickable,
        borderRadius: _rowCorners,
        child: Container(
          constraints: BoxConstraints(minHeight: controlHeight),
          decoration: BoxDecoration(
            color: emphasis == RowEmphasis.current
                ? context.colors.actionTint
                : null,
            borderRadius: _rowCorners,
          ),
          padding: EdgeInsets.fromLTRB(
            indent,
            AppSpacing.space1,
            AppSpacing.space2,
            AppSpacing.space1,
          ),
          child: Row(
            children: <Widget>[
              _buildMarker(context),
              const SizedBox(width: AppSpacing.space2),
              AppIcon(
                folderState == FolderState.notAFolder
                    ? AppIconKind.file
                    : AppIconKind.project,
                size: AppIconSize.small,
                color: context.colors.inkMuted,
              ),
              const SizedBox(width: AppSpacing.space2),
              Expanded(child: Text(name, style: context.textStyles.body)),
              if (fileSize != null) const SizedBox(width: AppSpacing.space2),
              if (fileSize != null)
                Text(
                  describeFileSize(fileSize),
                  style: context.textStyles.smallMuted.copyWith(
                    fontFeatures: const <FontFeature>[
                      FontFeature.tabularFigures(),
                    ],
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  bool? _describeExpandedState() {
    return switch (folderState) {
      FolderState.notAFolder => null,
      FolderState.collapsed => false,
      FolderState.expanded => true,
    };
  }

  Widget _buildMarker(BuildContext context) {
    if (folderState == FolderState.notAFolder) {
      return const SizedBox(width: AppSizes.iconSmall);
    }

    return AnimatedRotation(
      turns: folderState == FolderState.expanded
          ? _expandedTurns
          : _collapsedTurns,
      duration: AppDurations.micro,
      child: AppIcon(
        AppIconKind.chevronRight,
        size: AppIconSize.small,
        color: context.colors.inkMuted,
      ),
    );
  }
}
