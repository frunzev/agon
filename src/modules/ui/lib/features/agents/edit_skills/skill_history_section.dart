import 'dart:async';

import 'package:agent_orchestration/features/agents/edit_skills/skill_history_text.dart';
import 'package:agent_orchestration/features/agents/edit_skills/skill_undo.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/skill_change.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/parts/muted_note.dart';
import 'package:agent_orchestration/shared/parts/run_label_lookup.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

const String undoAgentChangeLabel = 'Undo';

class SkillHistorySection extends StatefulWidget {
  const SkillHistorySection({
    required this.history,
    required this.taskRepository,
    required this.workflows,
    required this.now,
    required this.onUndo,
    super.key,
  });

  final List<SkillChange> history;
  final TaskRepository taskRepository;
  final List<Workflow> workflows;
  final DateTime now;
  final AsyncCallback onUndo;

  @override
  State<SkillHistorySection> createState() => _SkillHistorySectionState();
}

class _SkillHistorySectionState extends State<SkillHistorySection> {
  bool _isUndoing = false;

  @override
  Widget build(BuildContext context) {
    final List<SkillChange> recentChanges = listRecentSkillChanges(
      widget.history,
    );
    final SkillChange? undoableChange = findUndoableAgentChange(
      widget.history,
    );

    return PageSection(
      title: 'History',
      children: <Widget>[
        if (recentChanges.isEmpty)
          const MutedNote('No changes yet.')
        else
          ResponsiveList.plain(
            rows: <ListRowData>[
              for (final SkillChange change in recentChanges)
                _buildRow(
                  change: change,
                  end: identical(change, undoableChange)
                      ? AppButton.quiet(
                          label: undoAgentChangeLabel,
                          onPressed: _isUndoing
                              ? null
                              : () => unawaited(_undoLatestChange()),
                        )
                      : null,
                ),
            ],
          ),
      ],
    );
  }

  Future<void> _undoLatestChange() async {
    if (_isUndoing) {
      return;
    }

    setState(() => _isUndoing = true);
    try {
      await widget.onUndo();
    } finally {
      if (mounted) {
        setState(() => _isUndoing = false);
      }
    }
  }

  ListRowData _buildRow({required SkillChange change, required Widget? end}) {
    final String moment = describeSkillChangeMoment(
      runLabel: _findChangeRunLabel(change.origin),
      savedAt: change.savedAt,
      now: widget.now,
    );

    return ListRowData(
      key: ObjectKey(change),
      main: ListRowMain(
        title: describeSkillChangeTitle(change.origin),
        subtitle: <TextSegment>[TextSegment(moment)],
      ),
      end: end,
    );
  }

  String? _findChangeRunLabel(SkillChangeOrigin origin) {
    return switch (origin) {
      PersonEdit() => null,
      AgentRunOrigin(:final RunId runId) => findRunLabel(
        runId: runId,
        taskRepository: widget.taskRepository,
        workflows: widget.workflows,
      ),
    };
  }
}
