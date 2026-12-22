import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/lists/item_action.dart';

import '../../support/menu_target_harness.dart';

typedef RecordedMenuTarget = ({
  RecordedChoices choices,
  List<ItemAction> actions,
});

Future<RecordedMenuTarget> pumpRecordedMenuTarget(
  WidgetTester tester, {
  required Random random,
  required TargetPlatform platform,
}) async {
  final RecordedChoices choices = <String>[];
  final List<ItemAction> actions = buildRandomActions(
    random,
    choices,
    leastCount: 1,
  );
  await pumpMenuTarget(tester, actions: actions, platform: platform);
  return (choices: choices, actions: actions);
}
