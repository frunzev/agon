import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';
import 'package:agent_orchestration/screens/runners/running_steps.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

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
