import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/repository/data_of_another_device.dart';
import 'package:agent_orchestration/shared/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/shared/data/repository/device_without_account.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_app_server_refusals.dart';
import '../../../support/random_inputs.dart';
import '../../bridge/support/hostile_texts.dart';

const String _rustNoAccountKind = 'no_account';
const String _rustPairAgainKind = 'pair_again';
const String _rustOtherDeviceKind = 'other_device';
const String _rustServerUnreachableKind = 'server_unreachable';
const Set<String> _knownKinds = <String>{
  _rustNoAccountKind,
  _rustPairAgainKind,
  _rustOtherDeviceKind,
  _rustServerUnreachableKind,
};
const String _noAccountMessage = 'this device has no account yet';

String _randomNodeMessage(Random random) {
  final List<String> messages = <String>[
    _noAccountMessage,
    randomRefusal(random).nodeMessage,
    'project ${randomHostileText(random)} was not found',
    randomHostileText(random),
  ];
  return pickOne(random, messages);
}

String _randomOtherKind(Random random) {
  while (true) {
    final String kind = randomHostileText(random);
    if (!_knownKinds.contains(kind)) {
      return kind;
    }
  }
}

String _describeTranslation(Object translated) {
  return '${translated.runtimeType}: $translated';
}

void main() {
  test(
    'test_translate_node_failure_property_no_account_kind_decides_the_type',
    () {
      final Random random = seededRandom(47631);
      expect(noAccountFailureKind, _rustNoAccountKind);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = _randomNodeMessage(random);

        final Object translated = translateNodeFailure(
          NodeCommandFailure(message, kind: noAccountFailureKind),
        );

        expect(translated, isA<DeviceWithoutAccount>());
        expect((translated as StateError).message, message);
      }
    },
  );

  test(
    'test_translate_node_failure_property_pair_again_kind_decides_the_type',
    () {
      final Random random = seededRandom(47634);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = _randomNodeMessage(random);

        final Object translated = translateNodeFailure(
          NodeCommandFailure(message, kind: _rustPairAgainKind),
        );

        expect(translated, isA<DeviceToPairAgain>());
        expect((translated as StateError).message, message);
      }
    },
  );

  test(
    'test_translate_node_failure_property_other_device_kind_decides_the_type',
    () {
      final Random random = seededRandom(47636);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = _randomNodeMessage(random);

        final Object translated = translateNodeFailure(
          NodeCommandFailure(message, kind: _rustOtherDeviceKind),
        );

        expect(translated, isA<DataOfAnotherDevice>());
        expect((translated as StateError).message, message);
      }
    },
  );

  test(
    'test_translate_node_failure_property_unreachable_kind_decides_the_type',
    () {
      final Random random = seededRandom(47635);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = _randomNodeMessage(random);

        final Object translated = translateNodeFailure(
          NodeCommandFailure(message, kind: _rustServerUnreachableKind),
        );

        expect(translated, isA<AppServerUnreachable>());
        expect((translated as StateError).message, message);
      }
    },
  );

  test(
    'test_translate_node_failure_property_the_text_alone_is_no_account_kind',
    () {
      final Random random = seededRandom(47632);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = pickOne(random, <String>[
          _noAccountMessage,
          ' $_noAccountMessage',
          '$_noAccountMessage${randomHostileText(random)}',
        ]);

        final Object translated = translateNodeFailure(
          NodeCommandFailure(message),
        );

        expect(translated, isNot(isA<DeviceWithoutAccount>()));
        expect(translated, isA<StateError>());
        expect((translated as StateError).message, message);
      }
    },
  );

  test(
    'test_translate_node_failure_property_other_kinds_translate_like_none',
    () {
      final Random random = seededRandom(47633);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = _randomNodeMessage(random);

        final Object kinded = translateNodeFailure(
          NodeCommandFailure(message, kind: _randomOtherKind(random)),
        );
        final Object plain = translateNodeFailure(NodeCommandFailure(message));

        expect(_describeTranslation(kinded), _describeTranslation(plain));
      }
    },
  );
}
