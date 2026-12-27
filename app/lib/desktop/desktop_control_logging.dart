import 'dart:developer' as developer;

const String _logName = 'desktop_control';

void logUnreadableDesktopControl(Object problem, StackTrace stackTrace) {
  developer.log(
    'Could not read whether Agon may control this computer: $problem',
    name: _logName,
    error: problem,
    stackTrace: stackTrace,
  );
}
