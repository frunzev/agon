import 'package:agent_orchestration/features/agents/run_agent/running_steps.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

class RunningStepsList extends StatelessWidget {
  const RunningStepsList({
    required this.runningSteps,
    required this.workflows,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final List<RunningStep> runningSteps;
  final List<Workflow> workflows;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    if (runningSteps.isEmpty) {
      return Text(
        'No tasks are running here.',
        style: context.textStyles.bodyMuted,
      );
    }

    return ResponsiveList.plain(
      rows: <ListRowData>[
        for (final RunningStep running in runningSteps)
          _buildRunningRow(running),
      ],
    );
  }

  ListRowData _buildRunningRow(RunningStep running) {
    final String doer = describeDoer(running.task.doer, workflows);
    final DateTime startedAt = running.step.startedAt ?? running.run.startedAt;
    final String duration = describeWholeMinutes(
      clock.now().difference(startedAt),
    );

    return ListRowData(
      key: ValueKey<String>('${running.run.id}-${running.step.name}'),
      main: ListRowMain(
        title: running.task.title,
        subtitle: <TextSegment>[
          TextSegment('$doer · ${running.step.name} · $duration'),
        ],
      ),
      end: const StatusLabel(
        text: 'Running',
        tone: StatusTone.normal,
        icon: AppIconKind.spinner,
      ),
      onTap: () => navigation.openRoute(TaskRunRoute(running.run.id)),
    );
  }
}
