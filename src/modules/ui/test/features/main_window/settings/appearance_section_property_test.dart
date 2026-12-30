import 'dart:math';

import 'package:agent_orchestration/features/main_window/settings/appearance_section.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes/fake_appearance_store.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Duration _menuTime = Duration(seconds: 1);

void main() {
  testWidgets('test_appearance_section_property_keeps_the_picked_colors', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88361);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FakeAppearanceStore store = FakeAppearanceStore();
      final Appearance first = pickOne(random, Appearance.values);
      final Appearance picked = pickOne(random, Appearance.values);
      final AppearanceSetting setting = AppearanceSetting(store, first);
      final Finder field = find.byType(SelectField<Appearance>);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: AppearanceSection(key: UniqueKey(), setting: setting),
      );
      expect(find.text(appearanceSectionTitle), findsOneWidget);
      expect(find.text(colorsLabel), findsOneWidget);
      expect(
        find.descendant(of: field, matching: find.text(first.label)),
        findsOneWidget,
      );

      await tester.tap(field);
      await tester.pump(_menuTime);
      await tester.pump(_menuTime);
      await tester.tap(find.text(picked.label).last);
      await tester.pump(_menuTime);
      await tester.pump(_menuTime);

      expect(setting.appearance, picked);
      expect(await store.readAppearance(), picked);
      expect(
        find.descendant(of: field, matching: find.text(picked.label)),
        findsOneWidget,
      );
    }
  });
}
