import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/pending_app_starts.dart';
import 'main_agent_ui_world.dart';

typedef PairedMachine = ({String name, DeviceRole role});
typedef BusySlots = ({int busy, int total});
typedef ListedDevice = ({
  String name,
  DeviceRole role,
  List<String> workspaceNames,
  BusySlots? slots,
});

const TargetPlatform computerPlatform = TargetPlatform.macOS;
const String usualClientName = 'laptop';
const List<String> everyWorkspaceName = <String>['acme', 'personal'];

const Map<String, DeviceRole> _rolesByWord = <String, DeviceRole>{
  'Client': DeviceRole.client,
  'Runner': DeviceRole.runner,
  'Client and runner': DeviceRole.clientAndRunner,
};

DeviceRole convertRoleWord(String roleWord) {
  final DeviceRole? role = _rolesByWord[roleWord];
  if (role == null) {
    throw StateError('the scenario names an unknown role $roleWord');
  }
  return role;
}

final class MachineRolesUiWorld implements PageUiWorld {
  MachineRolesUiWorld({required this.tester});

  final WidgetTester tester;
  @override
  late final MainAgentUiWorld app = MainAgentUiWorld(tester: tester);
  final PendingAppStarts appStarts = PendingAppStarts();
  final List<ListedDevice> listedDevices = <ListedDevice>[];
  String? replacedDeviceName;
  Duration sinceDevicesWereRead = Duration.zero;
  PairedMachine? _pairedMachine;

  PairedMachine get pairedMachine {
    final PairedMachine? machine = _pairedMachine;
    if (machine == null) {
      throw StateError('no machine is paired');
    }
    return machine;
  }

  void pairMachine({required String name, required DeviceRole role}) {
    _pairedMachine = (name: name, role: role);
  }

  void listDevice({
    required String name,
    required DeviceRole role,
    List<String> workspaceNames = everyWorkspaceName,
    BusySlots? slots,
  }) {
    listedDevices.add((
      name: name,
      role: role,
      workspaceNames: workspaceNames,
      slots: slots,
    ));
  }
}
