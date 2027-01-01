import 'dart:math';

import '../../../support/random_inputs.dart';
import 'node_json_primitives.dart';
import 'node_wire_names.dart';
import 'random_catalog_json.dart';
import 'random_wire_numbers.dart';

Map<String, Object?> randomAccountSummaryJson(Random random) {
  return <String, Object?>{
    'device': randomDeviceJson(random),
    'workspaces': randomListOf(random, randomWorkspaceJson),
  };
}

List<Object?> _randomDeviceIdTexts(Random random) {
  return randomListOf(random, randomDeviceIdText).toSet().toList();
}

Map<String, Object?> randomServerHealthJson(Random random) {
  return <String, Object?>{
    'reachable': random.nextBool(),
    'checked_at': randomMomentText(random),
    'problem': randomOptional(random, randomText),
    'old_copy_saved_at': randomOptional(random, randomMomentText),
    'answering_devices': _randomDeviceIdTexts(random),
  };
}

Map<String, Object?> randomPendingJoinJson(Random random) {
  return <String, Object?>{
    'join_id': randomUuidText(random),
    'display_code': randomText(random),
    'role': randomOptional(random, _randomDeviceRole),
  };
}

String _randomDeviceRole(Random random) => pickOne(random, nodeDeviceRoles);

String _randomHostingProblemKind(Random random) {
  return pickOne(random, nodeHostingProblemKinds);
}

Map<String, Object?> randomStatusViewJson(Random random) {
  return <String, Object?>{
    'server_address': randomOptional(random, randomText),
    'server_reachable': random.nextBool(),
    'hosted_server_address': randomOptional(random, randomText),
    'hosting_problem': randomOptional(random, randomText),
    'hosting_problem_kind': randomOptional(random, _randomHostingProblemKind),
    'device_id': randomOptional(random, randomDeviceIdText),
    'account': randomOptional(random, randomAccountSummaryJson),
    'pending_join': randomOptional(random, randomPendingJoinJson),
    'peer': randomOptional(random, randomPeerAnnouncementJson),
    'runner_settings': randomOptional(random, randomRunnerSettingsJson),
    'app_servers': randomAppServersJson(random),
    'offline_devices': _randomDeviceIdTexts(random),
    'answering_devices': _randomDeviceIdTexts(random),
  };
}

Map<String, Object?> randomBackupCopyJson(Random random) {
  return <String, Object?>{
    'changes_behind': random.nextInt(100000),
    'verified_at': randomMomentText(random),
  };
}

Map<String, Object?> randomAppServerJson(Random random) {
  return <String, Object?>{
    'device_id': randomDeviceIdText(random),
    'standing': pickOne(random, nodeServerStandings),
    'copy': randomOptional(random, randomBackupCopyJson),
  };
}

Map<String, Object?> randomAppServersJson(Random random) {
  return <String, Object?>{
    'servers': randomListOf(random, randomAppServerJson),
    'this_device': pickOne(random, nodeThisDeviceStandings),
    'can_keep_backup': random.nextBool(),
    'requested_backups': randomListOf(random, randomDeviceIdText),
  };
}

Map<String, Object?> randomPeerAddressJson(Random random) {
  return <String, Object?>{
    'endpoint_public_key': randomEndpointPublicKey(random),
    'direct_addresses': randomTexts(random),
  };
}

Map<String, Object?> randomPeerAnnouncementJson(Random random) {
  return <String, Object?>{
    'published_address': randomOptional(random, randomPeerAddressJson),
    'problem': randomOptional(random, randomText),
  };
}

Map<String, Object?> randomSandboxSettingsJson(Random random) {
  final List<Map<String, Object?>> sandboxes = <Map<String, Object?>>[
    <String, Object?>{'kind': 'local_process'},
    <String, Object?>{
      'kind': 'container',
      'image': randomText(random),
      'allowed_hosts': randomTexts(random),
    },
  ];
  return pickOne(random, sandboxes);
}

Map<String, Object?> randomRunnerSettingsJson(Random random) {
  return <String, Object?>{
    'labels': randomTexts(random),
    'slot_capacity': randomCount(random),
    'sandbox': randomSandboxSettingsJson(random),
    'clone_url_template': randomOptional(random, randomText),
    'passed_environment': randomTexts(random),
  };
}

Map<String, Object?> randomJoiningDeviceJson(Random random) {
  return <String, Object?>{
    'name': randomText(random),
    'role': pickOne(random, nodeDeviceRoles),
    'kind': pickOne(random, nodeDeviceKinds),
    'key_kind': pickOne(random, nodeHardwareKeyKinds),
    'sealing_public_key': randomBytes(random),
    'fingerprint_words': randomTexts(random),
    'replaces': randomOptional(random, randomText),
  };
}

Map<String, Object?> randomPairingRequestScreenJson(Random random) {
  return <String, Object?>{
    'code': randomText(random),
    'display_code': randomText(random),
    'server_address': randomText(random),
    'started_at': randomMomentText(random),
    'expires_at': randomMomentText(random),
    'joining': randomOptional(random, randomJoiningDeviceJson),
  };
}

Map<String, Object?> randomJoinStatusJson(Random random) {
  final List<Map<String, Object?>> states = <Map<String, Object?>>[
    <String, Object?>{
      'state': 'waiting',
      'fingerprint_words': randomTexts(random),
    },
    <String, Object?>{
      'state': 'approved',
      'fingerprint_words': randomTexts(random),
      ...randomAccountSummaryJson(random),
    },
    <String, Object?>{
      'state': 'rejected',
      'fingerprint_words': randomTexts(random),
    },
    <String, Object?>{
      'state': 'expired',
      'fingerprint_words': randomTexts(random),
    },
  ];
  return pickOne(random, states);
}

Map<String, Object?> randomChangeTopicJson(Random random) {
  final List<Map<String, Object?>> topics = <Map<String, Object?>>[
    <String, Object?>{'topic': pickOne(random, nodeChangeAreas)},
    <String, Object?>{'topic': 'run', 'run_id': randomUuidText(random)},
  ];
  return pickOne(random, topics);
}

Map<String, Object?> randomChangeNotificationJson(Random random) {
  return <String, Object?>{
    'sequence': randomCount(random),
    'topic': randomChangeTopicJson(random),
  };
}

Map<String, Object?> randomEventsResponseJson(Random random) {
  return <String, Object?>{
    'notifications': randomListOf(random, randomChangeNotificationJson),
    'latest_sequence': randomCount(random),
  };
}
