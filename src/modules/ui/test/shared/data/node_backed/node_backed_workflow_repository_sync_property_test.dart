import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/held_reply_workflow_rigs.dart';
import 'support/out_of_order_replies.dart';
import 'support/workflow_sync_test_settings.dart';
import 'support/workflow_workspace_rig.dart';

const String _listCommand = 'list_workflows';
const int _longestAnnouncementRun = 5;
const node.AreaChanged _workflowsChanged = node.AreaChanged(
  area: node.ChangeArea.workflows,
);
const node.AreaChanged _devicesChanged = node.AreaChanged(
  area: node.ChangeArea.devices,
);
const Set<node.ChangeArea> _signatureAreas = <node.ChangeArea>{
  node.ChangeArea.workflows,
  node.ChangeArea.devices,
};

final class _NotificationTally {
  int count = 0;

  void record() {
    count += 1;
  }
}

void _changeTheNodeElsewhere(Random random, WorkflowWorkspaceRig rig) {
  final List<Map<String, Object?>> views = rig.simulated.views;
  if (views.isNotEmpty && random.nextBool()) {
    views.removeAt(random.nextInt(views.length));
    return;
  }
  seedWorkflowAvailableOver(random, rig.simulated, rig.workspaceIds);
}

List<node.ChangeTopic> _listTopicsOutsideSignatures(Random random) {
  return <node.ChangeTopic>[
    for (final node.ChangeArea area in node.ChangeArea.values)
      if (!_signatureAreas.contains(area)) node.AreaChanged(area: area),
    node.RunChanged(runId: RunId('run-${randomText(random)}')),
  ];
}

void _expectListingMatchesCurrentWorkspace(WorkflowWorkspaceRig rig) {
  expect(
    listShownWorkflowIds(rig.repository),
    predictListedWorkflowIds(rig.simulated, currentRigWorkspaceId(rig)),
  );
}

Future<void> _expectChangeReloadsWhatTheNodeHolds({
  required int seed,
  required node.AreaChanged change,
}) async {
  final Random random = seededRandom(seed);
  for (int i = 0; i < syncPropertyIterations; i += 1) {
    final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
    await rig.repository.load();
    _changeTheNodeElsewhere(random, rig);

    await rig.repository.applyChange(change);

    _expectListingMatchesCurrentWorkspace(rig);
    rig.repository.dispose();
  }
}

void main() {
  test(
    '${syncTestTypePrefix}_load_property_each_accepted_load_notifies_once_and_'
    'repeats_the_same_listing',
    () async {
      final Random random = seededRandom(90801);
      for (int i = 0; i < syncPropertyIterations; i += 1) {
        final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
        final _NotificationTally tally = _NotificationTally();
        rig.repository.addListener(tally.record);

        await rig.repository.load();
        final List<String> first = listShownWorkflowIds(rig.repository);
        await rig.repository.load();

        expect(listShownWorkflowIds(rig.repository), first);
        expect(tally.count, 2);
        rig.repository.dispose();
      }
    },
  );

  test(
    '${syncTestTypePrefix}_load_property_a_refused_load_throws_and_keeps_the_'
    'listing',
    () async {
      final Random random = seededRandom(90802);
      for (int i = 0; i < syncPropertyIterations; i += 1) {
        final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
        await rig.repository.load();
        final List<String> before = listShownWorkflowIds(rig.repository);
        final _NotificationTally tally = _NotificationTally();
        rig.repository.addListener(tally.record);
        rig.simulated.failingCommands.add(_listCommand);

        await expectLater(rig.repository.load(), throwsStateError);

        expect(listShownWorkflowIds(rig.repository), before);
        expect(tally.count, 0);
        rig.repository.dispose();
      }
    },
  );

  test(
    '${syncTestTypePrefix}_apply_change_property_workflow_changes_reload_what_'
    'the_node_now_holds',
    () async {
      await _expectChangeReloadsWhatTheNodeHolds(
        seed: 90803,
        change: _workflowsChanged,
      );
    },
  );

  test(
    '${syncTestTypePrefix}_apply_change_property_device_changes_reload_what_'
    'the_node_now_holds',
    () async {
      await _expectChangeReloadsWhatTheNodeHolds(
        seed: 90809,
        change: _devicesChanged,
      );
    },
  );

  test(
    '${syncTestTypePrefix}_apply_change_property_other_topics_ask_nothing_and_'
    'stay_silent',
    () async {
      final Random random = seededRandom(90804);
      for (int i = 0; i < syncPropertyIterations; i += 1) {
        final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
        await rig.repository.load();
        final int exchangesBefore = rig.transport.exchanges.length;
        final List<String> before = listShownWorkflowIds(rig.repository);
        final _NotificationTally tally = _NotificationTally();
        rig.repository.addListener(tally.record);
        _changeTheNodeElsewhere(random, rig);

        for (final node.ChangeTopic topic in _listTopicsOutsideSignatures(
          random,
        )) {
          await rig.repository.applyChange(topic);
        }

        expect(rig.transport.exchanges.length, exchangesBefore);
        expect(listShownWorkflowIds(rig.repository), before);
        expect(tally.count, 0);
        rig.repository.dispose();
      }
    },
  );

  test(
    '${syncTestTypePrefix}_apply_change_property_overlapping_announcements_end_'
    'on_the_newest_node_state',
    () async {
      final Random random = seededRandom(90805);
      for (int i = 0; i < syncPropertyIterations; i += 1) {
        final HeldReplyWorkflowRig held = await openHeldReplyWorkflowRig(
          random,
        );
        final PendingRaceWork pending = PendingRaceWork();
        final int announcementCount =
            1 + random.nextInt(_longestAnnouncementRun);

        for (int step = 0; step < announcementCount; step += 1) {
          _changeTheNodeElsewhere(random, held.rig);
          final node.AreaChanged announced = pickOne(
            random,
            const <node.AreaChanged>[_workflowsChanged, _devicesChanged],
          );
          pending.start(held.repository.applyChange(announced));
          if (random.nextBool()) {
            held.transport.releaseRandomReply();
          }
          await pumpEventQueue();
        }
        await releaseEveryReplyInRandomOrder(held.transport);
        await pending.finish();
        await releaseEveryReplyInRandomOrder(held.transport);

        expect(
          listShownWorkflowIds(held.repository),
          predictListedWorkflowIds(
            held.rig.simulated,
            currentRigWorkspaceId(held.rig),
          ),
        );
        held.repository.dispose();
        held.rig.repository.dispose();
      }
    },
  );
}
