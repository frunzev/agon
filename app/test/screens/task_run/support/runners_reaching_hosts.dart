import 'package:agent_orchestration/data/models/runner.dart';

Runner copyRunnerReaching(Runner base, List<String> hosts) {
  return Runner(
    deviceId: base.deviceId,
    labels: base.labels,
    slotsTotal: base.slotsTotal,
    slotsBusy: base.slotsBusy,
    link: base.link,
    online: base.online,
    acceptingNewRuns: base.acceptingNewRuns,
    offers: base.offers,
    allowedHosts: hosts,
  );
}
