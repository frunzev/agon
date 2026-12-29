import 'simulated_server_group.dart';

Map<String, Object?> buildRunnerStatusJson(List<String> runnerLabels) {
  return <String, Object?>{
    'server_reachable': true,
    'runner_settings': <String, Object?>{
      'labels': runnerLabels,
      'slot_capacity': 1,
      'sandbox': const <String, Object?>{'kind': 'local_process'},
    },
    'app_servers': describeStandaloneServer(),
    'offline_devices': const <Object?>[],
    'answering_devices': const <Object?>[],
  };
}
