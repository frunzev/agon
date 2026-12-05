import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/gallery/gallery_pairing.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/screens/setup/pairing_code_entry_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/widget_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'linked_pairing.dart';
import 'secure_by_default_ui_world.dart';

const DeviceRole _joiningRole = DeviceRole.runner;
const String _joiningDeviceKind = 'computer';
const String _pairDeviceLabel = 'Pair a device';
const String _pairingCodeLabel = 'Pairing code';
const String _approveLabel = 'Approve';
const SectionRoute _devicesRoute = SectionRoute(AppSection.devices);
const List<String> _secretWords = <String>[
  'key',
  'certificate',
  'password',
  'passphrase',
];

Future<void> pairClient(
  SecureByDefaultUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.clientName = captures.texts.single;
}

Device _renameDevice(Device device, String name) {
  return Device(
    id: device.id,
    name: name,
    role: device.role,
    kind: device.kind,
    keyKind: device.keyKind,
    signingPublicKey: device.signingPublicKey,
    sealingPublicKey: device.sealingPublicKey,
    workspaces: device.workspaces,
    pairedAt: device.pairedAt,
    approvedBy: device.approvedBy,
    lastSeen: device.lastSeen,
    revoked: device.revoked,
  );
}

FakeDeviceRepository _buildClientDevices(
  AppDependencies gallery,
  String clientName,
) {
  final Device client = gallery.deviceRepository.currentDevice();
  return FakeDeviceRepository(
    devices: <Device>[
      for (final Device device in galleryDevices)
        if (device.id == client.id)
          _renameDevice(device, clientName)
        else
          device,
    ],
    currentDeviceId: client.id,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );
}

String _describeField(WidgetTester tester, Finder field) {
  final TextField textField = tester.widget<TextField>(field);
  final InputDecoration? decoration = textField.decoration;
  final List<String> parts = <String>[
    decoration?.labelText ?? '',
    decoration?.hintText ?? '',
    decoration?.helperText ?? '',
  ];
  final Finder blocks = find.ancestor(
    of: field,
    matching: find.byType(FormFieldBlock),
  );
  for (final FormFieldBlock block in tester.widgetList<FormFieldBlock>(
    blocks,
  )) {
    parts.add(block.label);
    parts.add(block.hint ?? '');
  }
  return parts.join(' ').trim();
}

void _recordAskedFields(SecureByDefaultUiWorld world) {
  final WidgetTester tester = world.tester;
  final Finder fields = find.byType(TextField);
  final int fieldCount = fields.evaluate().length;
  for (int i = 0; i < fieldCount; i += 1) {
    final Finder field = fields.at(i);
    if (tester.widget<TextField>(field).obscureText) {
      world.hiddenInputCount += 1;
    }
    world.askedFields.add(_describeField(tester, field));
  }
}

Future<void> _showPairingCode(
  SecureByDefaultUiWorld world,
  AppDependencies client,
) async {
  final WidgetTester tester = world.tester;
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: _devicesRoute,
    dependencies: client,
  );
  await tapVisible(tester, find.widgetWithText(AppButton, _pairDeviceLabel));
  await pumpFrames(tester);
  _recordAskedFields(world);
  expect(find.text(world.linkedPairing.shownCode), findsOneWidget);
}

Future<void> _enterCodeOnRunner(
  SecureByDefaultUiWorld world,
  String runnerName,
) async {
  final WidgetTester tester = world.tester;
  final PairingCodeEntryScreen screen = PairingCodeEntryScreen(
    role: _joiningRole,
    deviceKind: _joiningDeviceKind,
    deviceName: runnerName,
    scanner: null,
    hostAppServer: null,
    pairingRepository: world.linkedPairing.joining,
    navigation: AppNavigation(
      initialRoute: const PairingCodeEntryRoute(_joiningRole),
    ),
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(tester, width: desktopWidth, child: screen);
  await enterFieldText(
    tester,
    label: _pairingCodeLabel,
    text: world.linkedPairing.shownCode,
  );
  _recordAskedFields(world);
  await tapVisible(
    tester,
    find.widgetWithText(AppButton, 'Pair this $_joiningDeviceKind'),
  );
  await tester.pump();
}

Future<void> _approveWithOneTap(
  SecureByDefaultUiWorld world,
  AppDependencies client,
  String runnerName,
) async {
  final WidgetTester tester = world.tester;
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const PairingCodeRoute(),
    dependencies: client,
  );
  await tapVisible(
    tester,
    find.widgetWithText(AppButton, 'Check $runnerName'),
  );
  await pumpFrames(tester);
  _recordAskedFields(world);
  await tapVisible(tester, find.widgetWithText(AppButton, _approveLabel));
  await pumpFrames(tester);
}

Future<void> pairRunnerWithCode(
  SecureByDefaultUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String runnerName = captures.texts.single;
  final AppDependencies gallery = buildGalleryDependencies();
  final FakeDeviceRepository clientDevices = _buildClientDevices(
    gallery,
    world.clientName,
  );
  final LinkedPairing linked = LinkedPairing(
    clock: gallery.clock,
    approverDevices: clientDevices,
    shownCode: galleryPairingSession.code,
  );
  world.linkedPairing = linked;
  final AppDependencies client = replaceRepositories(
    gallery,
    deviceRepository: clientDevices,
    pairingRepository: linked.approving,
  );

  await _showPairingCode(world, client);
  await _enterCodeOnRunner(world, runnerName);
  await _approveWithOneTap(world, client, runnerName);
}

Future<void> checkRunnerPaired(
  SecureByDefaultUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String runnerName = captures.texts.single;
  final LinkedPairing linked = world.linkedPairing;
  expect(linked.finishedJoin?.deviceName, runnerName);
  final List<String> listedNames = <String>[
    for (final Device device in linked.approverDevices.listDevices())
      device.name,
  ];
  expect(listedNames, contains(runnerName));
}

Future<void> checkNoSecretAsked(
  SecureByDefaultUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.askedFields, isNotEmpty);
  expect(world.hiddenInputCount, 0);
  for (final String askedField in world.askedFields) {
    final String lowercaseField = askedField.toLowerCase();
    for (final String secretWord in _secretWords) {
      expect(lowercaseField, isNot(contains(secretWord)));
    }
  }
}
