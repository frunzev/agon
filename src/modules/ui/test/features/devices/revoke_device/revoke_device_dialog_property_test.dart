import 'dart:math';

import 'package:agent_orchestration/features/devices/revoke_device/revoke_device_dialog.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/presentation/joined_names.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/device_dialog_harness.dart';
import '../../../support/screens/refused_action_properties.dart';
import 'support/random_names.dart';

const String _keepLabel = 'Keep device';
const String _revokeLabel = 'Revoke device';
const String _revokeWithLetInLabel = 'Revoke it and all it let in';
const String _stoppedJobsTerm = 'Jobs that stop';
const String _letInTerm = 'It also let in';
const String _letInJobsTerm = 'Jobs of those it let in';
const String _warning =
    'Its key stops working in every workspace at once, and the work it '
    'started stops. To come back, it has to be paired again.';
const List<String> _factTerms = <String>[
  'Role',
  'Used in',
  'Last seen',
  'Paired',
];
const int _mostRepeats = 6;

String _randomLongText(Random random) {
  final int repeats = 1 + random.nextInt(_mostRepeats);
  return 'x${randomHostileText(random) * repeats}';
}

RevokeDeviceDialog _randomDialog(Random random) {
  return RevokeDeviceDialog(
    device: randomDeviceRecord(random, approvedBy: null),
    role: _randomLongText(random),
    workspaceNames: _randomLongText(random),
    lastSeen: _randomLongText(random),
    pairing: _randomLongText(random),
    workspaceLoss: random.nextBool() ? null : _randomLongText(random),
    letInLoss: random.nextBool() ? null : _randomLongText(random),
    serverChange: random.nextBool() ? null : _randomLongText(random),
    stoppedJobs: randomNames(random),
    letIn: randomNames(random),
    letInJobs: randomNames(random),
  );
}

Future<OpenedDeviceDialog<RevokeChoice>> _openDialog(
  WidgetTester tester,
  Random random,
  RevokeDeviceDialog dialog,
) {
  return openDeviceDialog<RevokeChoice>(
    tester,
    random: random,
    open: (BuildContext context) => showAppDialog<RevokeChoice>(
      context: context,
      builder: (BuildContext _) => dialog,
    ),
  );
}

Finder _findInDialog(String text) {
  return find.descendant(
    of: find.byType(RevokeDeviceDialog),
    matching: find.text(text, findRichText: true),
  );
}

void main() {
  testWidgets('test_revoke_device_dialog_build_property_states_every_fact', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RevokeDeviceDialog dialog = _randomDialog(random);

      await _openDialog(tester, random, dialog);

      final List<String> shownTexts = <String>[
        'Revoke ${dialog.device.name}?',
        _warning,
        ..._factTerms,
        dialog.role,
        dialog.workspaceNames,
        dialog.lastSeen,
        dialog.pairing,
        ?dialog.workspaceLoss,
        ?dialog.letInLoss,
        ?dialog.serverChange,
        if (dialog.stoppedJobs.isNotEmpty) ...<String>[
          _stoppedJobsTerm,
          joinNames(dialog.stoppedJobs),
        ],
        if (dialog.letIn.isNotEmpty) ...<String>[
          _letInTerm,
          joinNames(dialog.letIn),
        ],
        if (dialog.letInJobs.isNotEmpty) ...<String>[
          _letInJobsTerm,
          joinNames(dialog.letInJobs),
        ],
      ];
      for (final String text in shownTexts) {
        expect(_findInDialog(text), findsWidgets, reason: text);
      }
      expect(
        find.text(_revokeWithLetInLabel),
        dialog.letIn.isEmpty ? findsNothing : findsOneWidget,
      );
    }
  });

  testWidgets('test_revoke_device_dialog_build_property_buttons_choose', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RevokeDeviceDialog dialog = _randomDialog(random);
      final RevokeChoice wanted = pickOne(random, <RevokeChoice>[
        RevokeChoice.keep,
        RevokeChoice.revoke,
        if (dialog.letIn.isNotEmpty) RevokeChoice.revokeWithLetIn,
      ]);
      final String label = switch (wanted) {
        RevokeChoice.keep => _keepLabel,
        RevokeChoice.revoke => _revokeLabel,
        RevokeChoice.revokeWithLetIn => _revokeWithLetInLabel,
      };
      final OpenedDeviceDialog<RevokeChoice> opened = await _openDialog(
        tester,
        random,
        dialog,
      );

      await tapButtonLabelled(tester, label);

      expect(opened.hasClosed, isTrue);
      expect(opened.chosen, wanted);
      expect(find.byType(RevokeDeviceDialog), findsNothing);
    }
  });

  testWidgets('test_revoke_device_dialog_build_property_long_facts_fit', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openDialog(tester, random, _randomDialog(random));

      expect(tester.takeException(), isNull);
      expect(find.text(_keepLabel), findsOneWidget);
      expect(find.text(_revokeLabel), findsOneWidget);
    }
  });

  test('test_revoke_device_dialog_new_property_keeps_every_field', () {
    final Random random = seededRandom(73704);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = randomDeviceRecord(random, approvedBy: null);
      final String role = randomHostileText(random);
      final String workspaceNames = randomHostileText(random);
      final String lastSeen = randomHostileText(random);
      final String pairing = randomHostileText(random);
      final String? workspaceLoss = randomOptionalHostileText(random);
      final String? letInLoss = randomOptionalHostileText(random);
      final String? serverChange = randomOptionalHostileText(random);
      final List<String> stoppedJobs = randomNames(random);
      final List<String> letIn = randomNames(random);
      final List<String> letInJobs = randomNames(random);
      final Key key = UniqueKey();

      final RevokeDeviceDialog dialog = RevokeDeviceDialog(
        device: device,
        role: role,
        workspaceNames: workspaceNames,
        lastSeen: lastSeen,
        pairing: pairing,
        workspaceLoss: workspaceLoss,
        letInLoss: letInLoss,
        serverChange: serverChange,
        stoppedJobs: stoppedJobs,
        letIn: letIn,
        letInJobs: letInJobs,
        key: key,
      );

      expect(identical(dialog.device, device), isTrue);
      expect(dialog.role, role);
      expect(dialog.workspaceNames, workspaceNames);
      expect(dialog.lastSeen, lastSeen);
      expect(dialog.pairing, pairing);
      expect(dialog.workspaceLoss, workspaceLoss);
      expect(dialog.letInLoss, letInLoss);
      expect(dialog.serverChange, serverChange);
      expect(dialog.stoppedJobs, stoppedJobs);
      expect(dialog.letIn, letIn);
      expect(dialog.letInJobs, letInJobs);
      expect(dialog.key, key);
    }
  });
}
