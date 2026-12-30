import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import 'pairing_code_entry_probe.dart';

Future<String> _readShownCodeAfterTyping(
  WidgetTester tester,
  Random random,
  String typedCode,
) async {
  final PairingCodeEntryProbe probe = randomPairingCodeEntryProbe(random);
  await pumpPairingCodeEntry(tester, random, probe);
  await enterFieldText(tester, label: pairingCodeLabel, text: typedCode);

  final EditableTextState codeInput = tester.state<EditableTextState>(
    find.descendant(
      of: findFieldInput(pairingCodeLabel),
      matching: find.byType(EditableText),
    ),
  );
  return codeInput.renderEditable.plainText;
}

void main() {
  testWidgets('test_build_text_span_property_shows_typed_codes_in_capitals', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(112201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String typedCode = randomValidPairingCode(random);

      final String shownCode = await _readShownCodeAfterTyping(
        tester,
        random,
        typedCode,
      );

      expect(shownCode, typedCode.toUpperCase());
    }
  });

  testWidgets('test_build_text_span_property_keeps_every_sign_in_its_place', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(112202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String typedText = '${randomText(random)}ß';

      final String shownText = await _readShownCodeAfterTyping(
        tester,
        random,
        typedText,
      );

      expect(shownText.length, typedText.length);
      expect(shownText.toLowerCase(), typedText.toLowerCase());
    }
  });
}
