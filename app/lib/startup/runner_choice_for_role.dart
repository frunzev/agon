import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';

RunnerChoice chooseRunnerForRole(DeviceRole? rememberedRole) {
  if (rememberedRole == null || roleRunsTasks(rememberedRole)) {
    return const DetectedRunnerSettings();
  }
  return const NoRunner();
}
