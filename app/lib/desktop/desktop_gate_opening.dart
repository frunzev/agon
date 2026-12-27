import 'package:agent_orchestration/data/secret_store.dart';
import 'package:agent_orchestration/desktop/computer.dart';
import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/desktop/desktop_gate.dart';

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
