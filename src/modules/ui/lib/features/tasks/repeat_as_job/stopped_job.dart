import 'dart:async';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

const String continueJobLabel = 'Let it run again';

String describeStoppedJob(Device revokedSaver) {
  return 'Stopped, because ${revokedSaver.name} was revoked';
}

class StoppedJobBanner extends StatelessWidget {
  const StoppedJobBanner({
    required this.job,
    required this.revokedSaver,
    required this.jobRepository,
    super.key,
  });

  final Task job;
  final Device revokedSaver;
  final JobRepository jobRepository;

  @override
  Widget build(BuildContext context) {
    return NoticeBanner(
      tone: BannerTone.attention,
      icon: AppIconKind.alert,
      title: describeStoppedJob(revokedSaver),
      body: const <Widget>[
        Text('Check what it does before you let it run again.'),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: continueJobLabel,
          onPressed: () => unawaited(_continueJob(context)),
        ),
      ],
    );
  }

  Future<void> _continueJob(BuildContext context) async {
    final JobDraft draft = JobDraft(
      task: job.toDraft(),
      schedule: job.schedule!,
    );
    await runShowingRefusal(
      context: context,
      title: job.title,
      actionLabel: continueJobLabel,
      action: () => jobRepository.updateJob(job.id, draft),
    );
  }
}
