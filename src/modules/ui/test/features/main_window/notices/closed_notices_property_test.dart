import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/closed_notices.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/fakes/support/workspace_work_rig.dart';
import '../../../shared/data/node_backed/support/run_in_one_workspace.dart';
import '../../../shared/data/node_backed/support/simulated_work_node.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/node_run_window.dart';
import '../../../support/random_inputs.dart';

const int _journeyCount = 10;
const int _stepsPerJourney = 20;
const int _stepKinds = 3;

bool _isHomeOpen(RunInOneWorkspace started) {
  return started.rig.workspaces.currentWorkspace().id == started.workspaceId;
}

final class _RunnersOfOpenWorkspace extends ChangeNotifier
    implements RunnerRepository {
  _RunnersOfOpenWorkspace(this._started);

  final RunInOneWorkspace _started;
  final List<Runner> _answeringRunners = buildGalleryDependencies()
      .runnerRepository
      .listRunners();
  bool isHomeRunnerOnline = false;

  @override
  List<Runner> listRunners() {
    final bool isAnyOnline = !_isHomeOpen(_started) || isHomeRunnerOnline;
    return isAnyOnline ? _answeringRunners : const <Runner>[];
  }

  void switchHomeRunner() {
    isHomeRunnerOnline = !isHomeRunnerOnline;
    notifyListeners();
  }

  @override
  Object? noSuchMethod(Invocation invocation) {
    throw UnsupportedError('notices only list the runners');
  }
}

final class _NoticeJourney {
  _NoticeJourney({
    required this.started,
    required this.runners,
    required AppDependencies dependencies,
  }) : tracker = NoticeTracker(dependencies),
       closedNotices = ClosedNotices(dependencies) {
    tracker.addListener(_forgetEndedCauses);
  }

  final RunInOneWorkspace started;
  final _RunnersOfOpenWorkspace runners;
  final NoticeTracker tracker;
  final ClosedNotices closedNotices;
  bool _hasClosedTheNotice = false;

  int get expectedNoticeCount {
    final bool isTaskWaiting =
        _isHomeOpen(started) && !runners.isHomeRunnerOnline;
    return isTaskWaiting && !_hasClosedTheNotice ? 1 : 0;
  }

  List<AppNotice> listShownNotices() {
    return <AppNotice>[
      for (final AppNotice notice in tracker.notices)
        if (!closedNotices.contains(notice)) notice,
    ];
  }

  Future<void> goOn(Random random) async {
    switch (random.nextInt(_stepKinds)) {
      case 0:
        await _openWorkspace(
          pickOne(random, <WorkspaceId>[
            started.workspaceId,
            started.otherWorkspaceId,
          ]),
        );
      case 1:
        _switchRunnerAtHome();
      default:
        _closeShownNotices();
    }
  }

  Future<void> finish() async {
    tracker.dispose();
    await closeWorkspaceWorkRig(started.rig);
  }

  Future<void> _openWorkspace(WorkspaceId workspaceId) async {
    await started.rig.workspaces.switchWorkspace(workspaceId);
    await pumpEventQueue();
  }

  void _switchRunnerAtHome() {
    if (!_isHomeOpen(started)) {
      return;
    }
    runners.switchHomeRunner();
    if (runners.isHomeRunnerOnline) {
      _hasClosedTheNotice = false;
    }
  }

  void _closeShownNotices() {
    for (final AppNotice notice in listShownNotices()) {
      closedNotices.add(notice);
      _hasClosedTheNotice = true;
    }
  }

  void _forgetEndedCauses() {
    closedNotices.forgetEndedCauses(tracker.notices);
  }
}

Future<_NoticeJourney> _startJourney(Random random) async {
  final RunInOneWorkspace started = await startRunInOneWorkspace(random);
  final WireRecord wireRun =
      started.rig.simulated.work.runs[started.run.id.value]!;
  final List<Object?> steps = wireRun['steps']! as List<Object?>;
  wireRun['steps'] = <Object?>[
    <String, Object?>{...steps.single! as WireRecord, 'status': 'waiting'},
  ];
  await started.rig.nodeTasks.refreshRun(started.run.id);

  final _RunnersOfOpenWorkspace runners = _RunnersOfOpenWorkspace(started);
  return _NoticeJourney(
    started: started,
    runners: runners,
    dependencies: replaceRepositories(
      joinRigToGallery(started.rig),
      runnerRepository: runners,
    ),
  );
}

void main() {
  test('test_closed_notices_property_stay_closed_in_every_workspace_until_'
      'the_cause_ends', () async {
    final Random random = seededRandom(1142081);

    for (int i = 0; i < _journeyCount; i += 1) {
      final _NoticeJourney journey = await _startJourney(random);

      for (int step = 0; step < _stepsPerJourney; step += 1) {
        await journey.goOn(random);

        expect(
          journey.listShownNotices(),
          hasLength(journey.expectedNoticeCount),
        );
      }
      await journey.finish();
    }
  });

  test('test_forget_ended_causes_property_a_machine_is_forgotten_once_it_'
      'is_back', () {
    final Random random = seededRandom(1142082);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ClosedNotices closedNotices = ClosedNotices(
        buildGalleryDependencies(),
      );
      final MachineOutNotice notice = MachineOutNotice(
        machineId: DeviceId('machine-${random.nextInt(1 << 30)}'),
        machineName: randomText(random),
      );
      closedNotices.add(notice);

      closedNotices.forgetEndedCauses(<AppNotice>[notice]);
      expect(closedNotices.contains(notice), isTrue);

      closedNotices.forgetEndedCauses(const <AppNotice>[]);
      expect(closedNotices.contains(notice), isFalse);
    }
  });
}
