import 'package:agent_orchestration/shared/data/secret_store.dart';
import 'package:agent_orchestration/shared/desktop/computer.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';

Future<DesktopGate?> openDesktopGate({
  required Computer? computer,
  required SecretStore secrets,
}) async {
  if (computer == null) {
    return null;
  }
  return DesktopGate(
    computer: computer,
    control: await DesktopControl.load(secrets),
  );
}
