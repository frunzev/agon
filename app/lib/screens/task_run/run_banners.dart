import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/runner_repository.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/shared/agent_login_pointer.dart';
import 'package:agent_orchestration/screens/task_run/no_place_banner.dart';
import 'package:agent_orchestration/screens/task_run/not_pushed_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_failure_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_page_header.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

final class RunBanners {
  const RunBanners({
    required this.approvalRepository,
    required this.runnerRepository,
    required this.deviceRepository,
    required this.navigation,
  });

  final ApprovalRepository approvalRepository;
  final RunnerRepository runnerRepository;
  final DeviceRepository deviceRepository;
  final AppNavigation navigation;

  List<Widget> buildBanners({
    required Run run,
    required Task task,
    required DeviceNames deviceNames,
  }) {
    final RunFailure? failure = run.failure;
    final List<KeptBranch> keptBranches = findKeptBranches(
      run: run,
      approvals: approvalRepository.listApprovals(),
    );

    return <Widget>[
      if (isWaitingForPlace(
        run: run,
        place: task.agentPlace,
        runners: runnerRepository.listRunners(),
      ))
        NoPlaceBanner(place: task.agentPlace),
      if (failure != null)
        RunFailureBanner(
          failure: failure,
          deviceNames: deviceNames,
          loginPointer: pointToAgentLogin(
            reason: failure.reason,
            runner: failure.runner,
            deviceRepository: deviceRepository,
            navigation: navigation,
          ),
        ),
      if (keptBranches.isNotEmpty)
        NotPushedBanner(
          keptBranches: keptBranches,
          deviceNames: deviceNames,
          onBrowse: _offerBranchBrowsing(task),
        ),
    ];
  }

  ValueChanged<KeptBranch>? _offerBranchBrowsing(Task task) {
    if (!canLeaveRun(navigation)) {
      return null;
    }
    return (KeptBranch kept) => _browseKeptBranch(task, kept);
  }

  void _browseKeptBranch(Task task, KeptBranch kept) {
    navigation.openRoute(
      ProjectFilesRoute(
        projectId: task.projectId,
        repositoryAddress: kept.repositoryAddress,
        branch: kept.branch,
        preferredRunnerId: kept.runner,
      ),
    );
  }
}
