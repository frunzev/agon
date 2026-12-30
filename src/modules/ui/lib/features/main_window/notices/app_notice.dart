import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/foundation.dart';

part 'machine_notices.dart';

const String _openTaskLabel = 'Open task';
const Set<AppSection> _sectionsListingWaitingTasks = <AppSection>{
  AppSection.tasks,
  AppSection.approvals,
};

bool _listsWaitingTasks(AppRoute route) {
  return route is SectionRoute &&
      _sectionsListingWaitingTasks.contains(route.section);
}

@immutable
sealed class AppNotice {
  const AppNotice();

  String get cause;

  BannerTone get tone;

  AppIconKind get icon;

  String get announcement;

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
  String get cause {
    final OpenPersonStep? question = listed.question;
    if (question != null) {
      return 'question of ${run.id.value} ${question.stepName}';
    }
    return 'approval of ${run.id.value} ${listed.approval?.id.value}';
  }

  @override
  String get announcement {
    final String title = listed.task.title;
    if (listed.question != null) {
      return '$title waits for your answer';
    }
    return '$title needs your approval';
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
    return route == page || _listsWaitingTasks(route);
  }
}

final class TaskWithoutRunnerNotice extends AppNotice {
  const TaskWithoutRunnerNotice({required this.task, required this.run});

  final Task task;
  final Run run;

  @override
  String get cause => 'runner for ${run.id.value}';

  @override
  BannerTone get tone => BannerTone.attention;

  @override
  AppIconKind get icon => AppIconKind.clock;

  @override
  String get announcement => '${task.title} waits for a runner';

  @override
  String get title => announcement;

  @override
  String get body => 'It starts when a runner is online.';

  @override
  String get actionLabel => _openTaskLabel;

  @override
  AppRoute get page => TaskRunRoute(run.id);

  @override
  bool isShownOn(AppRoute route) {
    return route == page || _listsWaitingTasks(route);
  }
}
