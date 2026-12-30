import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';

import '../../../support/random_inputs.dart';

const int _placeCount = 4;
const int _longestText = 40;
const int _mostLines = 9;
const String terminalName = 'Terminal';
const List<String> applicationNames = <String>[
  'Chrome',
  'Notes',
  terminalName,
];
const List<String> sensitiveLabels = <String>[
  'Pay now',
  'BUY',
  'Send',
  'Send\nInbox',
  'Delete forever',
  'Log in',
  'Sign In\nWelcome',
  'Allow',
  'Confirm',
  'Next\nCheckout',
  'Kaufen',
  'Envoyer',
  'Elimina',
  'Trimite',
  'Withdraw\nBank',
];
const List<String> doubtfulLabels = <String>['', '\nToolbar', 'Оплатить'];
const List<String> searchLabels = <String>[
  'Search',
  'Address and search bar\nChrome',
];
const List<String> ordinaryLabels = <String>[
  'Flights',
  'Inbox\nGoogle Search',
  'Back',
  ...searchLabels,
];
const List<String> paymentFieldLabels = <String>[
  'Card number',
  'CVC\nPayment',
  'Security code',
];
const List<List<String>> ordinaryKeys = <List<String>>[
  <String>['tab'],
  <String>['shift', 'tab'],
  <String>['page_down'],
  <String>['command', 'a'],
  <String>['control', 'l'],
  <String>['x'],
];
const List<List<String>> sensitiveKeys = <List<String>>[
  <String>['enter'],
  <String>['command', 'enter'],
  <String>['delete'],
  <String>['command', 'backspace'],
  <String>['command', 'v'],
  <String>['command', 'shift', 'd'],
  <String>['option', 'command', 'escape'],
];

ScreenElement buildElement({
  required String application,
  required String label,
}) {
  return ScreenElement(
    application: application,
    label: label,
    isPartOfThisApp: false,
    holdsSecret: false,
  );
}

ScreenElement randomOrdinaryElement(Random random) {
  return buildElement(
    application: pickOne(random, applicationNames),
    label: pickOne(random, ordinaryLabels),
  );
}

ScreenElement randomSensitiveElement(Random random) {
  return buildElement(
    application: pickOne(random, applicationNames),
    label: pickOne(random, sensitiveLabels),
  );
}

ScreenElement randomSecretElement(Random random) {
  final bool isPaymentField = random.nextBool();
  return ScreenElement(
    application: pickOne(random, applicationNames),
    label: isPaymentField
        ? pickOne(random, paymentFieldLabels)
        : pickOne(random, ordinaryLabels),
    isPartOfThisApp: false,
    holdsSecret: !isPaymentField,
  );
}

ScreenElement randomOwnElement(Random random) {
  return ScreenElement(
    application: 'Agon',
    label: pickOne(random, ordinaryLabels),
    isPartOfThisApp: true,
    holdsSecret: false,
  );
}

ScreenElement? randomElement(Random random) {
  return switch (random.nextInt(12)) {
    0 => null,
    1 => randomOwnElement(random),
    2 => randomSecretElement(random),
    3 || 4 => randomSensitiveElement(random),
    5 => buildElement(
      application: pickOne(random, applicationNames),
      label: pickOne(random, doubtfulLabels),
    ),
    _ => randomOrdinaryElement(random),
  };
}

ScreenPoint randomPlace(Random random) {
  return ScreenPoint(horizontal: random.nextInt(_placeCount), vertical: 0);
}

List<ScreenPoint> listPlaces() {
  return <ScreenPoint>[
    for (int place = 0; place < _placeCount; place += 1)
      ScreenPoint(horizontal: place, vertical: 0),
  ];
}

String randomTypedText(Random random) {
  final int length = 1 + random.nextInt(_longestText);
  return <String>[
    for (int i = 0; i < length; i += 1)
      pickOne(random, const <String>['a', 'B', ' ', '7', 'é', '👍🏽']),
  ].join();
}

DesktopStep randomStep(Random random, StepPurpose purpose) {
  final ScreenPoint point = randomPlace(random);
  return switch (random.nextInt(8)) {
    0 => OpenApplication(
      name: pickOne(random, applicationNames),
      purpose: purpose,
    ),
    1 => MovePointer(point: point, purpose: purpose),
    2 || 3 => Click(point: point, purpose: purpose),
    4 => Scroll(
      point: point,
      lines: random.nextInt(_mostLines) - _mostLines ~/ 2,
      purpose: purpose,
    ),
    5 || 6 => TypeText(text: randomTypedText(random), purpose: purpose),
    _ => PressKeys(keys: pickOne(random, ordinaryKeys), purpose: purpose),
  };
}

DesktopStep randomDoubtfulStep(Random random) {
  if (random.nextBool()) {
    return PressKeys(
      keys: pickOne(random, sensitiveKeys),
      purpose: StepPurpose.ordinary,
    );
  }
  return TypeText(
    text: '${randomTypedText(random)}\n${randomTypedText(random)}',
    purpose: StepPurpose.ordinary,
  );
}
