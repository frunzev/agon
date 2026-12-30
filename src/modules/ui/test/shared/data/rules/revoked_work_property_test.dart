import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/revoked_work.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../features/tasks/repeat_as_job/jobs_scene.dart';
import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';

const int _mostJobs = 6;

DeviceId? _randomSaver(Random random, List<Device> devices) {
  if (devices.isEmpty || random.nextInt(_mostJobs) == 0) {
    return null;
  }
  return pickOne(random, devices).id;
}

void main() {
  test('test_find_revoked_saver_property_only_a_revoked_saver_is_found', () {
    final Random random = seededRandom(1830201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = randomDeviceRecords(random);
      final Task job = randomJob(
        random,
        i,
        savedBy: _randomSaver(random, devices),
      );

      final Device? saver = findRevokedSaver(job, devices);

      final Iterable<Device> revokedSavers = devices.where(
        (Device device) => device.revoked && device.id == job.savedBy,
      );
      expect(saver, revokedSavers.firstOrNull);
    }
  });

  test('test_list_jobs_saved_by_property_each_job_is_with_its_saver', () {
    final Random random = seededRandom(1830202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = randomDeviceRecords(random);
      final List<Task> jobs = <Task>[
        for (int index = 0; index < random.nextInt(_mostJobs); index += 1)
          randomJob(random, index, savedBy: _randomSaver(random, devices)),
      ];

      final List<Task> listed = <Task>[
        for (final Device device in devices)
          ...listJobsSavedBy(<DeviceId>{device.id}, jobs),
      ];

      final Iterable<Task> savedJobs = jobs.where(
        (Task job) => job.savedBy != null,
      );
      expect(listed, unorderedEquals(savedJobs));
    }
  });
}
