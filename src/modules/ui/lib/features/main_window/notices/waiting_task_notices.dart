part of 'app_notice.dart';

sealed class WaitingTaskNotice extends AppNotice {
  const WaitingTaskNotice({required this.task, required this.run});

  final Task task;
  final Run run;

  @override
  BannerTone get tone => BannerTone.attention;

  @override
  AppIconKind get icon => AppIconKind.person;

  @override
  String get body => task.title;

  @override
  AppRoute get page => TaskRunRoute(run.id);

  @override
  bool isShownOn(AppRoute route) {
    return route == page || _listsWaitingTasks(route);
  }
}

final class QuestionNotice extends WaitingTaskNotice {
  const QuestionNotice({
    required super.task,
    required super.run,
    required this.question,
  });

  final OpenPersonStep question;

  @override
  String get cause => 'question of ${run.id.value} ${question.stepName}';

  @override
  String get announcement => '${task.title} waits for your answer';

  @override
  String get title => '${question.stepName} waits for your answer';

  @override
  String get actionLabel => answerLabel;
}

final class ApprovalNotice extends WaitingTaskNotice {
  const ApprovalNotice({
    required super.task,
    required super.run,
    required this.approval,
  });

  final ApprovalRequest approval;

  @override
  String get cause => 'approval of ${run.id.value} ${approval.id.value}';

  @override
  String get announcement => '${task.title} needs your approval';

  @override
  String get title {
    return '${findCurrentStep(run).name} waits for your approval';
  }

  @override
  String get actionLabel => _openTaskLabel;
}
