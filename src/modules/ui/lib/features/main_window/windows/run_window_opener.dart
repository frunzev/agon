import 'package:agent_orchestration/shared/data/models/identifiers.dart';

abstract interface class RunWindowOpener {
  void openRunWindow({required RunId runId, required String title});

  void openAgonWindow(RunId runId);
}
