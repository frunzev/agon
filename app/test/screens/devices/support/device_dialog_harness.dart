import 'dart:async';
import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fresh_app_pumps.dart';

const Key _launchSurfaceKey = ValueKey<String>('device-dialog-launch-surface');

typedef OpenDeviceDialog<Choice> = Future<Choice?> Function(
  BuildContext context,
);

final class OpenedDeviceDialog<Choice> {
  Choice? chosen;
  bool hasClosed = false;

  void close(Choice? choice) {
    chosen = choice;
    hasClosed = true;
  }
}

Future<OpenedDeviceDialog<Choice>> openDeviceDialog<Choice>(
  WidgetTester tester, {
  required Random random,
  required OpenDeviceDialog<Choice> open,
}) async {
  await pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: const SizedBox.expand(key: _launchSurfaceKey),
  );

  final BuildContext context = tester.element(find.byKey(_launchSurfaceKey));
  final OpenedDeviceDialog<Choice> opened = OpenedDeviceDialog<Choice>();
  unawaited(open(context).then(opened.close));
  await pumpFrames(tester);
  return opened;
}
