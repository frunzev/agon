import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup_gate.dart';
import 'package:flutter/widgets.dart';

Widget buildSingleWindowGate({
  required NodeStartup startup,
  required MessengerKey messengerKey,
}) {
  return NodeStartupGate(
    startup: startup,
    buildStartedApp: (StartedApp started) =>
        _buildSingleWindowApp(started, messengerKey),
  );
}

Widget _buildSingleWindowApp(StartedApp started, MessengerKey messengerKey) {
  return AgentOrchestrationApp(
    dependencies: started.dependencies,
    navigation: started.navigation,
    messengerKey: messengerKey,
    runWindowOpener: null,
    agonSession: started.agonSession,
  );
}
