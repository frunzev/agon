import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';

import '../../../support/memory_secret_store.dart';
import 'pretend_computer.dart';

final class DesktopRig {
  DesktopRig._({required this.store, required this.control}) {
    control.addListener(_coverScreenWhileAsking);
  }

  static Future<DesktopRig> open() async {
    final MemorySecretStore store = MemorySecretStore();
    return DesktopRig._(
      store: store,
      control: await DesktopControl.load(store),
    );
  }

  static Future<DesktopRig> openAllowed() async {
    final DesktopRig rig = await open();
    await rig.control.allow();
    return rig;
  }

  final MemorySecretStore store;
  final DesktopControl control;
  final PretendComputer computer = PretendComputer();
  late final DesktopGate gate = DesktopGate(
    computer: computer,
    control: control,
  );

  void _coverScreenWhileAsking() {
    if (control.openQuestion != null) {
      computer.coverWithPopup();
    }
  }
}
