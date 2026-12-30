import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_status_label.dart';
import 'package:agent_orchestration/features/agents/run_agent/running_steps.dart';
import 'package:agent_orchestration/features/devices/keep_backup/app_server_section.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_done_screen.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/workspace_devices_section.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_runners.dart';
import '../../../support/random_inputs.dart';
import '../../../support/record_changes.dart';
import '../../../support/sample_runners.dart';
import '../../../support/sample_scopes.dart';

void main() {
  test('test_list_workspace_members_property_live_members_only', () {
    final Random random = seededRandom(9804);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = <Device>[
        for (final Device device in galleryDevices)
          if (random.nextBool()) device.asRevoked() else device,
      ];
      final WorkspaceId workspaceId = pickOne(random, sampleWorkspaceIds);
      final List<Device> members = listWorkspaceMembers(
        devices: devices,
        workspaceId: workspaceId,
      );

      for (final Device device in devices) {
        final bool isMember =
            !device.revoked && device.workspaces.contains(workspaceId);
        expect(members.contains(device), isMember);
      }
    }
  });

  test('test_build_app_server_status_label_property_online_is_calm', () {
    for (final AppServerState state in AppServerState.values) {
      final StatusLabel label = buildAppServerStatusLabel(state);

      expect(label.tone == StatusTone.normal, state == AppServerState.online);
    }
    expect(buildAppServerStatusLabel(AppServerState.online).text, 'Online');
  });

  test('test_build_runner_status_label_property_text_follows_runner', () {
    final Random random = seededRandom(9805);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = randomRunner(random);
      final RunnerReach reach = pickOne(random, RunnerReach.values);
      final StatusLabel label = buildRunnerStatusLabel(
        runner: runner,
        reach: reach,
      );

      final String expectedText = switch (reach) {
        RunnerReach.reachable => runner.acceptingNewRuns ? 'Online' : 'Paused',
        RunnerReach.unreachable => 'Unreachable',
        RunnerReach.offline => 'Offline',
      };
      expect(label.text, expectedText);
    }
  });

  test('test_find_steps_running_on_property_only_running_steps_there', () {
    final AppDependencies dependencies = buildGalleryDependencies();
    final TaskRepository taskRepository = dependencies.taskRepository;
    final JobRepository jobRepository = dependencies.jobRepository;

    for (final Runner runner in galleryRunners) {
      final List<RunningStep> steps = findStepsRunningOn(
        deviceId: runner.deviceId,
        taskRepository: taskRepository,
        jobRepository: jobRepository,
      );

      for (final RunningStep running in steps) {
        expect(running.step.runner, runner.deviceId);
        expect(running.run.taskId, running.task.id);
      }
    }
    final List<RunningStep> onMacStudio = findStepsRunningOn(
      deviceId: GalleryDeviceIds.macStudio,
      taskRepository: taskRepository,
      jobRepository: jobRepository,
    );
    expect(onMacStudio.single.task.title, 'Ship release 2.4');
    expect(onMacStudio.single.step.name, 'build-ios');
  });

  test('test_describe_paired_role_note_property_runner_roles_share_note', () {
    for (final String trayName in <String>['menu bar', 'tray']) {
      expect(
        describePairedRoleNote(role: DeviceRole.runner, trayName: trayName),
        describePairedRoleNote(
          role: DeviceRole.clientAndRunner,
          trayName: trayName,
        ),
      );
      expect(
        describePairedRoleNote(role: DeviceRole.client, trayName: trayName),
        isNot(
          describePairedRoleNote(role: DeviceRole.runner, trayName: trayName),
        ),
      );
      for (final DeviceRole role in DeviceRole.values) {
        expect(
          describePairedRoleNote(role: role, trayName: trayName),
          endsWith('.'),
        );
      }
    }
  });

  test('test_describe_paired_role_note_property_runners_name_their_tray', () {
    final Random random = seededRandom(9809);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final String trayName = randomWordPhrase(random);
      final String note = describePairedRoleNote(
        role: role,
        trayName: trayName,
      );
      final String trayPhrase = 'stays in the $trayName and keeps';

      expect(note.contains(trayPhrase), roleRunsTasks(role));
    }
    expect(
      describePairedRoleNote(role: DeviceRole.runner, trayName: 'menu bar'),
      'It stays in the menu bar and keeps running tasks after you close '
      'this window. Your other devices can send it work now.',
    );
    expect(
      describePairedRoleNote(role: DeviceRole.runner, trayName: 'tray'),
      startsWith('It stays in the tray and keeps'),
    );
  });
}
