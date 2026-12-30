import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _largestTaskCount = 4;
const String _takeoverName = 'home-pc';
const AppRoute _devicesPage = SectionRoute(AppSection.devices);
const AppRoute _otherPage = SectionRoute(AppSection.tasks);

typedef _MachineNotices = ({
  RunnerOutNotice runnerOut,
  MachineOutNotice machineOut,
  MachineBackNotice machineBack,
});

_MachineNotices _buildNotices({
  required DeviceId machineId,
  required String machineName,
  int movingTaskCount = 0,
  int waitingTaskCount = 0,
}) {
  return (
    runnerOut: RunnerOutNotice(
      runnerId: machineId,
      runnerName: machineName,
      movingTaskCount: movingTaskCount,
      waitingTaskCount: waitingTaskCount,
      takeoverName: _takeoverName,
    ),
    machineOut: MachineOutNotice(
      machineId: machineId,
      machineName: machineName,
    ),
    machineBack: MachineBackNotice(
      machineId: machineId,
      machineName: machineName,
    ),
  );
}

void _expectOutageLook(AppNotice notice) {
  expect(notice.tone, BannerTone.danger);
  expect(notice.icon, AppIconKind.offline);
  expect(notice.body, isNotEmpty);
  expect(notice.isShownOn(notice.page), isTrue);
  expect(notice.isShownOn(_otherPage), isFalse);
}

void main() {
  test('test_machine_notices_property_name_the_machine_and_its_page', () {
    final Random random = seededRandom(88481);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceId machineId = DeviceId('machine-$i');
      final String machineName = 'Mac ${randomText(random)}';
      final _MachineNotices notices = _buildNotices(
        machineId: machineId,
        machineName: machineName,
        waitingTaskCount: random.nextInt(_largestTaskCount),
      );

      for (final AppNotice notice in <AppNotice>[
        notices.runnerOut,
        notices.machineOut,
        notices.machineBack,
      ]) {
        expect(notice.announcement, startsWith(machineName));
        expect(notice.title, startsWith(machineName));
        expect(notice.cause, contains(machineId.value));
      }
      _expectOutageLook(notices.runnerOut);
      _expectOutageLook(notices.machineOut);
      expect(notices.runnerOut.page, RunnerDetailRoute(machineId));
      expect(notices.runnerOut.actionLabel, 'Open runner');
      expect(notices.machineOut.page, _devicesPage);
      expect(notices.machineOut.actionLabel, 'Open devices');
    }
  });

  test('test_machine_back_notice_property_shows_on_every_page', () {
    final Random random = seededRandom(88482);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _MachineNotices notices = _buildNotices(
        machineId: DeviceId('machine-$i'),
        machineName: randomText(random),
      );
      final MachineBackNotice machineBack = notices.machineBack;
      final AppRoute route = SectionRoute(pickOne(random, AppSection.values));

      expect(machineBack.cause, isNot(notices.machineOut.cause));
      expect(machineBack.page, _devicesPage);
      expect(machineBack.actionLabel, 'Open devices');
      expect(machineBack.tone, BannerTone.neutral);
      expect(machineBack.icon, AppIconKind.online);
      expect(machineBack.body, isNotEmpty);
      expect(machineBack.isShownOn(route), isFalse);
      expect(machineBack.isShownOn(machineBack.page), isFalse);
    }
  });

  test('test_runner_out_notice_body_property_counts_the_waiting_tasks', () {
    final Random random = seededRandom(88483);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int taskCount = random.nextInt(_largestTaskCount);
      final String body = _buildNotices(
        machineId: DeviceId('machine-$i'),
        machineName: randomText(random),
        waitingTaskCount: taskCount,
      ).runnerOut.body;

      switch (taskCount) {
        case 0:
          expect(body, isNot(matches(RegExp(r'\d'))));
        case 1:
          expect(body, startsWith('1 task waits'));
        default:
          expect(body, startsWith('$taskCount tasks wait'));
      }
    }
  });

  test('test_runner_out_notice_body_property_says_where_work_continues', () {
    final Random random = seededRandom(88485);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int movingCount = 1 + random.nextInt(_largestTaskCount);
      final int waitingCount = random.nextInt(_largestTaskCount);
      final String body = _buildNotices(
        machineId: DeviceId('machine-$i'),
        machineName: randomText(random),
        movingTaskCount: movingCount,
        waitingTaskCount: waitingCount,
      ).runnerOut.body;

      final String moving = movingCount == 1
          ? 'Its 1 task continues on $_takeoverName.'
          : 'Its $movingCount tasks continue on $_takeoverName.';
      expect(body, startsWith(moving));
      expect(body.contains('until it is back'), waitingCount > 0);
    }
  });

  test('test_app_server_out_notice_property_leads_to_the_devices', () {
    final Random random = seededRandom(88484);
    const AppNotice notice = AppServerOutNotice();
    _expectOutageLook(notice);
    expect(notice.title, notice.announcement);
    expect(notice.page, _devicesPage);
    expect(notice.actionLabel, 'Open devices');

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppSection section = pickOne(random, AppSection.values);
      final _MachineNotices notices = _buildNotices(
        machineId: DeviceId(randomText(random)),
        machineName: randomText(random),
      );

      expect(
        notice.isShownOn(SectionRoute(section)),
        section == AppSection.devices,
      );
      expect(notice.cause, isNot(notices.machineOut.cause));
    }
  });
}
