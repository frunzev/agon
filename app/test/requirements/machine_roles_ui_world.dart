import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/device.dart';

typedef PairedMachine = ({String name, DeviceRole role});

const Map<String, DeviceRole> _rolesByWord = <String, DeviceRole>{
  'Client': DeviceRole.client,
  'Runner': DeviceRole.runner,
  'Both': DeviceRole.clientAndRunner,
};

DeviceRole convertRoleWord(String roleWord) {
  final DeviceRole? role = _rolesByWord[roleWord];
  if (role == null) {
    throw StateError('the scenario names an unknown role $roleWord');
  }
  return role;
}

final class MachineRolesUiWorld {
  MachineRolesUiWorld({required this.tester});

  final WidgetTester tester;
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
}
