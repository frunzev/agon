import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/count_text.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/tasks/task_row_builder.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';

const String _openTaskLabel = 'Open task';
const String _openRunnerLabel = 'Open runner';
const Set<AppSection> _sectionsListingWaitingTasks = <AppSection>{
  AppSection.tasks,
  AppSection.approvals,
};

@immutable
sealed class AppNotice {
  const AppNotice();

  Object get cause;

  BannerTone get tone;

  AppIconKind get icon;

  String get title;

  String get body;

  String get actionLabel;

  AppRoute get page;

  bool isShownOn(AppRoute route);
}

final class WaitingTaskNotice extends AppNotice {
  const WaitingTaskNotice({required this.listed, required this.run});

  final ListedTask listed;
  final Run run;

  @override
  Object get cause {
    return listed.approval?.id ?? (run.id, listed.question?.stepName);
  }

  @override
  BannerTone get tone => BannerTone.attention;

  @override
  AppIconKind get icon => AppIconKind.person;

  @override
  String get title {
    final OpenPersonStep? question = listed.question;
    if (question != null) {
      return '${question.stepName} waits for your answer';
    }
    return '${findCurrentStep(run).name} waits for your approval';
  }

  @override
  String get body => listed.task.title;

  @override
  String get actionLabel {
    return listed.question == null ? _openTaskLabel : answerLabel;
  }

  @override
  AppRoute get page => TaskRunRoute(run.id);

  @override
  bool isShownOn(AppRoute route) {
    final bool isListed =
        route is SectionRoute &&
        _sectionsListingWaitingTasks.contains(route.section);
    return isListed || route == page;
  }
}

final class RunnerOutNotice extends AppNotice {
  const RunnerOutNotice({
    required this.runnerId,
    required this.runnerName,
    required this.waitingTaskCount,
  });

  final DeviceId runnerId;
  final String runnerName;
  final int waitingTaskCount;

  @override
  Object get cause => runnerId;

  @override
  BannerTone get tone => BannerTone.danger;

  @override
  AppIconKind get icon => AppIconKind.offline;

  @override
  String get title => '$runnerName is out';

  @override
  String get body {
    if (waitingTaskCount == 0) {
      return 'It takes no tasks until it is back.';
    }
    return describeCount(
      waitingTaskCount,
      singular: 'task waits until it is back.',
      plural: 'tasks wait until it is back.',
    );
  }

  @override
  String get actionLabel => _openRunnerLabel;

  @override
  AppRoute get page => RunnerDetailRoute(runnerId);

  @override
  bool isShownOn(AppRoute route) => route == page;
}
