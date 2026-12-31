import 'dart:async';

import 'package:agent_orchestration/features/tasks/confirm_work/api.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

const String continueJobLabel = 'Let it run again';

String describeStoppedJob(Device revokedSaver) {
  return 'Stopped, because ${revokedSaver.name} was revoked';
}

class StoppedJobBanner extends StatelessWidget {
  const StoppedJobBanner({
    required this.jobId,
    required this.revokedSaver,
    required this.unconfirmedWorkRepository,
    super.key,
  });

  final TaskId jobId;
  final Device revokedSaver;
  final UnconfirmedWorkRepository unconfirmedWorkRepository;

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
        for (final UnconfirmedItem item
            in unconfirmedWorkRepository.listUnconfirmed())
          if (item.kind == UnconfirmedKind.task && item.itemId == jobId.value)
            AppButton.secondary(
              label: continueJobLabel,
              onPressed: () => unawaited(
                reviewUnconfirmedItem(
                  context: context,
                  item: item,
                  repository: unconfirmedWorkRepository,
                ),
              ),
            ),
      ],
    );
  }
}
