import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/kept_branch_text.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';

class NotPushedBanner extends StatelessWidget {
  const NotPushedBanner({
    required this.keptBranches,
    required this.deviceNames,
    super.key,
  });

  final List<KeptBranch> keptBranches;
  final DeviceNames deviceNames;

  @override
  Widget build(BuildContext context) {
    return NoticeBanner(
      tone: BannerTone.neutral,
      icon: AppIconKind.offline,
      title: keptBranchesTitle,
      body: <Widget>[
        for (final KeptBranch kept in keptBranches)
          MixedText(describeKeptBranch(kept: kept, deviceNames: deviceNames)),
      ],
    );
  }
}
