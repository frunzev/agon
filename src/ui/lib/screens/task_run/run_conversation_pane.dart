import 'dart:typed_data';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/attached_file.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/asked_commands.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/task_run/no_place_state.dart';
import 'package:agent_orchestration/screens/task_run/not_pushed_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/step_activity.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

const SectionRoute _devicesRoute = SectionRoute(AppSection.devices);

class RunConversationPane extends StatelessWidget {
  const RunConversationPane({
    required this.run,
    required this.listed,
    required this.shownStep,
    required this.dependencies,
    required this.navigation,
    required this.onFileOpened,
    super.key,
  });

  final Run run;
  final ListedTask listed;
  final RunStep shownStep;
  final AppDependencies dependencies;
  final AppNavigation navigation;
  final ValueChanged<String> onFileOpened;

  @override
  Widget build(BuildContext context) {
    final DeviceNames deviceNames = DeviceNames(
      dependencies.deviceRepository.listDevices(),
    );
    final Task task = listed.task;
    final bool isMissingPlace = isWaitingForPlace(
      run: run,
      place: task.agentPlace,
      runners: dependencies.runnerRepository.listRunners(),
    );
    return RunConversationView(
      run: correctCommandLines(
        run: run,
        approvals: dependencies.approvalRepository.listApprovals(),
      ),
      step: shownStep,
      conversation: hideNotesOfLog(
        run: run,
        conversation: dependencies.chatRepository.findConversation(run.id),
      ),
      runnerName: describeStepRunnerName(
        step: shownStep,
        deviceNames: deviceNames,
      ),
      onFileOpened: onFileOpened,
      readPicture: _readPicture,
      closing: <Widget>[
        if (isMissingPlace)
          NoPlaceState(
            place: task.agentPlace,
            onOpenDevices: navigation.canOpen(_devicesRoute)
                ? _openDevices
                : null,
          ),
        if (listed.keptBranches.isNotEmpty)
          NotPushedBanner(
            keptBranches: listed.keptBranches,
            deviceNames: deviceNames,
          ),
      ],
    );
  }

  Future<Uint8List> _readPicture(AttachedFile file) {
    return dependencies.chatRepository.readPicture(run.id, file);
  }

  void _openDevices() {
    navigation.openRoute(_devicesRoute);
  }
}
