import 'package:agent_orchestration/features/agents/talk_with_agon/agon_interruption.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_card.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

typedef AgonItemOpening = void Function(AgonItem item);

class AgonNoteView extends StatelessWidget {
  const AgonNoteView({
    required this.note,
    required this.dependencies,
    required this.onItemOpened,
    super.key,
  });

  final AgonNote note;
  final AppDependencies dependencies;
  final AgonItemOpening onItemOpened;

  @override
  Widget build(BuildContext context) {
    return DefaultTextStyle.merge(
      style: context.textStyles.small.copyWith(color: context.colors.inkMuted),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: spaceVertically(switch (note) {
          AgonResultsNote(:final List<AgonResult> results) => <Widget>[
            for (final AgonResult result in results)
              ?_buildResult(context, result),
            for (final String line in describeInterruptions(results))
              Text(line),
          ],
          TaskAnswerNote(:final String taskTitle) => <Widget>[
            Text('The agent of $taskTitle answered.'),
          ],
        }, AppSpacing.space4),
      ),
    );
  }

  Widget? _buildResult(BuildContext context, AgonResult result) {
    final String? problem = result.problem;
    if (problem != null && isInterruption(problem)) {
      return null;
    }
    if (problem != null) {
      return Text(problem, style: TextStyle(color: context.colors.danger));
    }

    final AgonItem? item = result.item;
    if (item == null) {
      return null;
    }
    return Align(
      alignment: Alignment.centerLeft,
      child: AgonItemCard(
        item: item,
        state: describeItemState(item, dependencies),
        onOpened: () => onItemOpened(item),
      ),
    );
  }
}
