import 'package:agent_orchestration/shared/desktop/platform_computer.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

const Set<TargetPlatform> _systemsWithRoundButton = <TargetPlatform>{
  TargetPlatform.macOS,
  TargetPlatform.linux,
};

void main() {
  test(
    'test_find_platform_computer_property_only_macos_and_linux_have_one',
    () {
      for (final TargetPlatform platform in TargetPlatform.values) {
        final Matcher isOffered = _systemsWithRoundButton.contains(platform)
            ? isNotNull
            : isNull;

        expect(findPlatformComputer(platform), isOffered);
        expect(findPlatformDesktopSurface(platform), isOffered);
      }
    },
  );

  test(
    'test_find_platform_voice_property_only_where_the_system_hears_itself',
    () {
      for (final TargetPlatform platform in TargetPlatform.values) {
        final bool hearsItself = platform == TargetPlatform.macOS;
        expect(findPlatformVoice(platform) != null, hearsItself);
      }
    },
  );
}
