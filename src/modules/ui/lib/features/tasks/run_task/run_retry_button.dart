import 'dart:async';

import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';

const String retryRunLabel = 'Retry';

Widget? buildRetryButton({
  required BuildContext context,
  required Run run,
  required Task task,
  required TaskRepository taskRepository,
}) {
  if (isRunActive(run) || run.status == RunStatus.done) {
    return null;
  }

  final List<Run> taskRuns = taskRepository.listRuns(task.id);
  final bool isAnotherRunActive = taskRuns.any(isRunActive);
  final bool hasNewerRun = taskRuns.any(
    (Run taskRun) => taskRun.number > run.number,
  );
  return AppButton.primary(
    label: retryRunLabel,
    icon: AppIconKind.retry,
    onPressed: isAnotherRunActive || hasNewerRun
        ? null
        : () => unawaited(
            runShowingRefusal(
              context: context,
              title: task.title,
              actionLabel: retryRunLabel,
              action: () => taskRepository.retryRun(run.id),
            ),
          ),
  );
}
