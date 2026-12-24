import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/count_text.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/device_text.dart';
import 'package:agent_orchestration/presentation/runner_target_text.dart';
import 'package:agent_orchestration/screens/chat/message_box_room.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

const String _anyRunnerLabel = 'Any runner';
const String _anyRunnerDetail = 'The first one that is free';
const String _onlineHeading = 'Online';
const String _offlineHeading = 'Offline';
const String _offlineText = 'Offline';
const String _pausedText = 'Paused';
const String _lockedHeading = 'Start a new chat to change the runner';
const String _labelSeparator = ', ';

enum RunnerSwitching { possible, needsNewChat }

String describeFreeSlots(Runner runner) {
  final int freeSlots = runner.slotsTotal - runner.slotsBusy;
  final String slots = freeSlots == runner.slotsTotal
      ? '${describeCount(freeSlots, singular: 'slot', plural: 'slots')} free'
      : '$freeSlots of ${runner.slotsTotal} slots free';
  if (runner.labels.isEmpty) {
    return slots;
  }
  return '$slots · ${runner.labels.join(_labelSeparator)}';
}

final class RunnerMenu {
  const RunnerMenu({
    required this.dependencies,
    required this.agent,
    required this.switching,
  });

  final AppDependencies dependencies;
  final AgentKind agent;
  final RunnerSwitching switching;

  Widget build({
    required RunnerTarget chosen,
    required MessageBoxRoom room,
    required ValueChanged<RunnerTarget> onChosen,
  }) {
    return SelectField<RunnerTarget>.quiet(
      menuLabel: runnerMenuLabel,
      leading: const AppIcon(AppIconKind.computer, size: AppIconSize.small),
      placeholder: _describeTarget(chosen),
      parts: room.nameParts,
      value: chosen,
      entries: listEntries(chosen),
      onChanged: onChosen,
    );
  }

  Widget buildField({
    required RunnerTarget chosen,
    required ValueChanged<RunnerTarget> onChosen,
  }) {
    return SelectField<RunnerTarget>(
      leading: const AppIcon(AppIconKind.computer, size: AppIconSize.small),
      placeholder: _describeTarget(chosen),
      value: chosen,
      entries: listEntries(chosen),
      onChanged: onChosen,
    );
  }

  String _describeTarget(RunnerTarget target) {
    final List<TextSegment> segments = describeRunnerTarget(
      target,
      DeviceNames(dependencies.deviceRepository.listDevices()),
    );
    return segments.map((TextSegment segment) => segment.text).join();
  }

  List<SelectEntry<RunnerTarget>> listEntries(RunnerTarget chosen) {
    final List<Runner> runners = dependencies.runnerRepository.listRunners();
    final List<Runner> online = <Runner>[
      for (final Runner runner in runners)
        if (runner.online) runner,
    ];
    final List<Runner> offline = <Runner>[
      for (final Runner runner in runners)
        if (!runner.online) runner,
    ];

    return <SelectEntry<RunnerTarget>>[
      if (switching == RunnerSwitching.needsNewChat)
        const SelectGroupHeading<RunnerTarget>(_lockedHeading),
      SelectOption<RunnerTarget>(
        value: const AnyFreeRunner(),
        label: _anyRunnerLabel,
        detail: _anyRunnerDetail,
        isEnabled: _canSwitchTo(const AnyFreeRunner(), chosen),
      ),
      if (online.isNotEmpty)
        const SelectGroupHeading<RunnerTarget>(_onlineHeading),
      for (final Runner runner in online)
        _buildOption(runner, chosen, detail: _describeOnline(runner)),
      if (offline.isNotEmpty)
        const SelectGroupHeading<RunnerTarget>(_offlineHeading),
      for (final Runner runner in offline)
        _buildOption(runner, chosen, detail: _describeOffline(runner)),
    ];
  }

  SelectOption<RunnerTarget> _buildOption(
    Runner runner,
    RunnerTarget chosen, {
    required String detail,
  }) {
    final RunnerTarget target = SpecificRunner(runner.deviceId);
    return SelectOption<RunnerTarget>(
      value: target,
      label: _describeTarget(target),
      detail: detail,
      isEnabled:
          runner.online &&
          runner.acceptingNewRuns &&
          !_lacksAgent(runner) &&
          _canSwitchTo(target, chosen),
    );
  }

  bool _canSwitchTo(RunnerTarget target, RunnerTarget chosen) {
    return switching == RunnerSwitching.possible || target == chosen;
  }

  bool _lacksAgent(Runner runner) {
    final AgentStanding standing = findAgentStanding(
      agent: agent,
      runners: <Runner>[runner],
    );
    return standing == AgentStanding.notAdded;
  }

  String _describeOnline(Runner runner) {
    if (_lacksAgent(runner)) {
      return '${agent.label} is not added here';
    }
    if (!runner.acceptingNewRuns) {
      return _pausedText;
    }
    return describeFreeSlots(runner);
  }

  String _describeOffline(Runner runner) {
    final Device? device = _findDevice(runner.deviceId);
    if (device == null) {
      return _offlineText;
    }
    return describeDevicePresence(
      device: device,
      thisDeviceId: dependencies.deviceRepository.currentDevice().id,
      now: dependencies.clock.now(),
    );
  }

  Device? _findDevice(DeviceId deviceId) {
    for (final Device device in dependencies.deviceRepository.listDevices()) {
      if (device.id == deviceId) {
        return device;
      }
    }
    return null;
  }
}
