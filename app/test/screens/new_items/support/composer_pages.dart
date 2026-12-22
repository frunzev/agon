import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/new_items/change_request_composer.dart';

import '../../support/random_page_windows.dart';
import '../change_request_composer_steps.dart';

Future<void> pumpComposerIgnoringSends(
  WidgetTester tester,
  Random random, {
  required String example,
}) async {
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: buildComposerPage(
      ChangeRequestComposer(example: example, onSend: <String>[].add),
    ),
  );
}
