import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/gaps.dart';
import 'package:agent_orchestration/widgets/inline_link.dart';

typedef AgonItemOpening = void Function(AgonItem item);

class AgonNoteView extends StatelessWidget {
  const AgonNoteView({
    required this.note,
    required this.onItemOpened,
    super.key,
  });

  final AgonNote note;
  final AgonItemOpening onItemOpened;

  @override
  Widget build(BuildContext context) {
    return DefaultTextStyle.merge(
      style: AppTextStyles.small.copyWith(color: AppColors.inkMuted),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: spaceVertically(switch (note) {
          AgonResultsNote(:final List<AgonResult> results) => <Widget>[
            for (final AgonResult result in results) ?_buildResult(result),
          ],
          TaskAnswerNote(:final String taskTitle) => <Widget>[
            Text('The agent of $taskTitle answered.'),
          ],
        }, AppSpacing.space1),
      ),
    );
  }

  Widget? _buildResult(AgonResult result) {
    final String? problem = result.problem;
    if (problem != null) {
      return Text(problem, style: const TextStyle(color: AppColors.danger));
    }

    final AgonItem? item = result.item;
    if (item == null) {
      return null;
    }
    return InlineLink(label: item.title, onPressed: () => onItemOpened(item));
  }
}
