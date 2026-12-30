import 'dart:math';

import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_parts.dart';
import 'package:agent_orchestration/shared/widgets/monogram.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const String _menuLabel = 'Agent';

void main() {
  testWidgets('test_quiet_property_shows_its_parts_and_always_its_name', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1700401);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final SelectParts parts = pickOne(random, SelectParts.values);
      final bool isKnown = random.nextBool();
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: SelectField<int>.quiet(
          menuLabel: _menuLabel,
          leading: const Monogram('C'),
          placeholder: 'placeholder',
          parts: parts,
          value: isKnown ? i : -1,
          entries: <SelectEntry<int>>[
            SelectOption<int>(value: i, label: 'option $i'),
          ],
          onChanged: (int _) {},
        ),
      );

      final String shownValue = isKnown ? 'option $i' : 'placeholder';
      expect(find.byTooltip(_menuLabel), findsOneWidget);
      expect(find.byType(Monogram), findsOneWidget);
      expect(
        find.text(shownValue),
        parts.showsValue ? findsOneWidget : findsNothing,
      );
      expect(
        find.byType(AppIcon),
        parts.showsChevron ? findsOneWidget : findsNothing,
      );
      expect(tester.takeException(), isNull);
    }
  });
}
