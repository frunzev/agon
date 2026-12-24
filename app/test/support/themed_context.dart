import 'package:agent_orchestration/theme/app_theme.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

const Key _probeKey = Key('themed-context');

Future<BuildContext> pumpThemedContext(WidgetTester tester) async {
  await tester.pumpWidget(
    Theme(
      data: buildLightAppTheme(),
      child: const SizedBox(key: _probeKey),
    ),
  );
  return tester.element(find.byKey(_probeKey));
}
