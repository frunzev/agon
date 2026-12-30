import 'dart:typed_data';

import 'package:agent_orchestration/features/projects/api.dart';
import 'package:agent_orchestration/features/tasks/run_task/no_place_state.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_activity.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/asked_commands.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:flutter/widgets.dart';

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
