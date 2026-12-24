import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/screens/settings/change_progress.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/page_section.dart';

const String _sectionTitle = 'Protected files';
const String _sectionNote =
    "Agents can't open, edit or search these files. Claude Code refuses "
    'them; in Docker they are hidden; Codex and Gemini CLI run only in '
    'Docker while this list has patterns.';
const String _patternHint = '~/.config/secrets or *.pem';
const String _addLabel = 'Add pattern';
const String _removeLabel = 'Remove';
const String _resetLabel = 'Reset to defaults';
const String _patternFieldLabel = 'File pattern';

class ProtectedFilesSection extends StatefulWidget {
  const ProtectedFilesSection({required this.workspaceRepository, super.key});

  final WorkspaceRepository workspaceRepository;

  @override
  State<ProtectedFilesSection> createState() => _ProtectedFilesSectionState();
}

class _ProtectedFilesSectionState extends State<ProtectedFilesSection> {
  final TextEditingController _patternController = TextEditingController();
  ChangeProgress _progress = ChangeProgress.idle;

  @override
  void dispose() {
    _patternController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final List<String> patterns = _readPatterns();

    return PageSection(
      title: _sectionTitle,
      actions: <Widget>[
        AppButton.secondary(
          label: _resetLabel,
          onPressed: _whenIdle(_resetPatterns),
        ),
      ],
      children: <Widget>[
        Text(_sectionNote, style: context.textStyles.bodyMuted),
        _buildEntryRow(context),
        if (patterns.isNotEmpty)
          ResponsiveList.plain(
            rows: <ListRowData>[
              for (final String pattern in patterns) _buildPatternRow(pattern),
            ],
          ),
      ],
    );
  }

  ListRowData _buildPatternRow(String pattern) {
    return ListRowData(
      key: ValueKey<String>(pattern),
      main: ListRowMain.monospace(title: pattern),
      end: AppButton.secondary(
        label: _removeLabel,
        onPressed: _whenIdle(() => _removePattern(pattern)),
      ),
    );
  }

  Widget _buildEntryRow(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double controlHeight = AppSizes.controlHeightFor(layoutDensity);
    final String? problem = _progress.problem;

    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Expanded(
          child: Semantics(
            label: _patternFieldLabel,
            child: TextField(
              controller: _patternController,
              autocorrect: false,
              enableSuggestions: false,
              style: context.textStyles.body.merge(AppTextStyles.monospace),
              onChanged: _clearProblem,
              onSubmitted: _progress.isChanging ? null : _submitTypedPattern,
              decoration: InputDecoration(
                hintText: _patternHint,
                error: problem == null ? null : Text(problem),
              ),
            ),
          ),
        ),
        const SizedBox(width: AppSpacing.space2),
        SizedBox(
          height: controlHeight,
          child: AppButton.secondary(
            label: _addLabel,
            onPressed: _whenIdle(_addTypedPattern),
          ),
        ),
      ],
    );
  }

  List<String> _readPatterns() {
    return widget.workspaceRepository.currentWorkspace().protectedFiles;
  }

  VoidCallback? _whenIdle(VoidCallback action) {
    if (_progress.isChanging) {
      return null;
    }
    return action;
  }

  void _clearProblem(String _) {
    if (_progress.problem != null) {
      setState(() => _progress = ChangeProgress.idle);
    }
  }

  void _submitTypedPattern(String _) => _addTypedPattern();

  void _addTypedPattern() {
    final String pattern = _patternController.text.trim();
    if (pattern.isEmpty) {
      return;
    }

    final List<String> patterns = _readPatterns();
    unawaited(_savePatternsThenClearEntry(<String>[...patterns, pattern]));
  }

  void _removePattern(String removedPattern) {
    final List<String> remainingPatterns = <String>[
      for (final String pattern in _readPatterns())
        if (pattern != removedPattern) pattern,
    ];

    unawaited(
      trackChangeProgress(
        change: () => _savePatterns(remainingPatterns),
        showProgress: _showProgress,
      ),
    );
  }

  void _resetPatterns() {
    final Workspace workspace = widget.workspaceRepository.currentWorkspace();

    unawaited(
      trackChangeProgress(
        change: () =>
            widget.workspaceRepository.resetProtectedFiles(workspace.id),
        showProgress: _showProgress,
      ),
    );
  }

  Future<Workspace> _savePatterns(List<String> patterns) {
    final Workspace workspace = widget.workspaceRepository.currentWorkspace();

    return widget.workspaceRepository.saveProtectedFiles(
      workspaceId: workspace.id,
      patterns: patterns,
    );
  }

  Future<void> _savePatternsThenClearEntry(List<String> patterns) async {
    final bool isApplied = await trackChangeProgress(
      change: () => _savePatterns(patterns),
      showProgress: _showProgress,
    );

    if (isApplied && mounted) {
      _patternController.clear();
    }
  }

  void _showProgress(ChangeProgress progress) {
    if (mounted) {
      setState(() => _progress = progress);
    }
  }
}
