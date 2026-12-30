import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';

final class AgentLoginPointer {
  const AgentLoginPointer({required this.hint, required this.onConnect});

  final String hint;
  final VoidCallback? onConnect;
}

AgentLoginPointer? pointToAgentLogin({
  required String? reason,
  required DeviceId? runner,
  required DeviceRepository deviceRepository,
  required AppNavigation navigation,
}) {
  if (reason == null || runner == null || !isAgentLoginProblem(reason)) {
    return null;
  }

  final DeviceId thisDevice = deviceRepository.currentDevice().id;
  if (runner == thisDevice) {
    return AgentLoginPointer(
      hint: thisComputerLoginHint,
      onConnect: _offerRunnerPage(navigation, RunnerDetailRoute(thisDevice)),
    );
  }
  final DeviceNames deviceNames = DeviceNames(deviceRepository.listDevices());
  return AgentLoginPointer(
    hint: describeOtherRunnerLoginHint(deviceNames.describeDevice(runner)),
    onConnect: null,
  );
}

VoidCallback? _offerRunnerPage(
  AppNavigation navigation,
  RunnerDetailRoute runnerPage,
) {
  if (!navigation.canOpen(runnerPage)) {
    return null;
  }
  return () => navigation.openRoute(runnerPage);
}

List<Widget> offerAgentLoginConnection(AgentLoginPointer? pointer) {
  final VoidCallback? onConnect = pointer?.onConnect;
  if (onConnect == null) {
    return const <Widget>[];
  }
  return <Widget>[
    AppButton.secondary(label: connectClaudeCodeLabel, onPressed: onConnect),
  ];
}
