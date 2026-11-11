import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import '../../support/random_inputs.dart';
import 'random_listed_tasks.dart';

const int _mostMenuActions = 4;

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

List<ItemAction> _randomMenuActions(Random random, List<String> chosen) {
  final int count = random.nextInt(_mostMenuActions);
  return <ItemAction>[
    for (int index = 0; index < count; index += 1)
      ItemAction(
        label: 'Action $index',
        onSelected: () => chosen.add('Action $index'),
      ),
  ];
}

ListRowData _buildRowWithMenu(
  Random random, {
  required List<ItemAction> menuActions,
  required VoidCallback onTap,
}) {
  final Task task = randomListedTask(random, random.nextInt(100));
  final Run? run = random.nextBool() ? null : randomListedRun(random, task, 0);

  return buildTaskRow(
    task: task,
    latestRun: run,
    projectName: 'project',
    doerLabel: 'doer',
    keptBranches: const <KeptBranch>[],
    deviceNames: _deviceNames,
    now: galleryNow,
    onTap: onTap,
    menuActions: menuActions,
  );
}

void main() {
  test('test_build_task_row_property_keeps_menu_actions_in_order', () {
    final Random random = seededRandom(116201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[];
      final List<ItemAction> actions = _randomMenuActions(random, chosen);

      final ListRowData row = _buildRowWithMenu(
        random,
        menuActions: actions,
        onTap: () {},
      );

      expect(row.menuActions, actions);
    }
  });

  test('test_build_task_row_property_building_runs_no_action', () {
    final Random random = seededRandom(116202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[];
      int taps = 0;

      _buildRowWithMenu(
        random,
        menuActions: _randomMenuActions(random, chosen),
        onTap: () => taps += 1,
      );

      expect(chosen, isEmpty);
      expect(taps, 0);
    }
  });

  test('test_build_task_row_property_tap_stays_apart_from_the_menu', () {
    final Random random = seededRandom(116203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[];
      int taps = 0;
      final ListRowData row = _buildRowWithMenu(
        random,
        menuActions: _randomMenuActions(random, chosen),
        onTap: () => taps += 1,
      );

      row.onTap!();

      expect(taps, 1);
      expect(chosen, isEmpty);
    }
  });
}
