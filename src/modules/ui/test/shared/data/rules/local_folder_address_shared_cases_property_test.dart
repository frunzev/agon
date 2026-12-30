import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/rules/local_folder_rendering.dart';
import 'support/mirrored_rule_tables.dart';

String _renderCase(SharedFolderRenderingCase sharedCase) {
  return renderLocalFolderAddress(
    deviceId: DeviceId(sharedCase.deviceId),
    path: sharedCase.path,
  );
}

void _expectRendering(SharedFolderRenderingCase sharedCase) {
  final String reason = '${sharedCase.deviceId} ${sharedCase.path}';
  final String? address = sharedCase.address;
  if (address == null) {
    expect(
      () => _renderCase(sharedCase),
      throwsA(anyOf(isA<ArgumentError>(), isA<PeopleFacingRefusal>())),
      reason: reason,
    );
    return;
  }
  expect(_renderCase(sharedCase), address, reason: reason);
}

void main() {
  final List<SharedFolderAddressCase> addressCases =
      readSharedFolderAddressCases();
  final List<SharedFolderRenderingCase> renderingCases =
      readSharedFolderRenderingCases();

  test(
    'test_parse_local_folder_address_property_agrees_with_shared_table',
    () {
      for (final SharedFolderAddressCase sharedCase in addressCases) {
        final LocalFolderAddress? folder = parseLocalFolderAddress(
          sharedCase.address,
        );

        final String reason = sharedCase.address.runes.toString();
        expect(folder?.deviceId.value, sharedCase.deviceId, reason: reason);
        expect(folder?.path, sharedCase.path, reason: reason);
      }
    },
  );

  test(
    'test_render_local_folder_address_property_agrees_with_shared_table',
    () {
      renderingCases.forEach(_expectRendering);
    },
  );

  test('test_render_local_folder_address_property_reads_back_its_rows', () {
    for (final SharedFolderAddressCase sharedCase in addressCases) {
      final String? deviceId = sharedCase.deviceId;
      final String? path = sharedCase.path;
      if (deviceId == null || path == null) {
        continue;
      }

      final String address = renderLocalFolderAddress(
        deviceId: DeviceId(deviceId),
        path: path,
      );

      expect(address, sharedCase.canonical);
      expect(parseLocalFolderAddress(address)?.path, path);
    }
  });
}
