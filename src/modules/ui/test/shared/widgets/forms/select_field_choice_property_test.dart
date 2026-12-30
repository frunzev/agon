import 'dart:math';

import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Duration _menuTime = Duration(seconds: 1);
const List<String?> _choices = <String?>[null, 'first', 'second', 'third'];

String _labelChoice(String? choice) => 'option ${choice ?? 'none'}';

void main() {
  testWidgets('test_select_field_property_reports_every_choice_even_none', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731301);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final List<String?> reported = <String?>[];
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: SelectField<String?>(
          value: pickOne(random, _choices),
          entries: <SelectEntry<String?>>[
            for (final String? choice in _choices)
              SelectOption<String?>(
                value: choice,
                label: _labelChoice(choice),
              ),
          ],
          onChanged: reported.add,
        ),
      );
      final String? picked = pickOne(random, _choices);

      await tester.tap(find.byType(SelectField<String?>));
      await tester.pump(_menuTime);
      await tester.pump(_menuTime);
      await tester.tap(find.text(_labelChoice(picked)).last);
      await tester.pump(_menuTime);
      await tester.pump(_menuTime);

      expect(reported, <String?>[picked]);
    }
  });
}
