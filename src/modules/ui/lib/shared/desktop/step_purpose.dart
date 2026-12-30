import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum StepPurpose implements WireNamed {
  ordinary('ordinary', 'Go on with this?'),
  pay('pay', 'Pay for something?'),
  send('send', 'Send a message?'),
  delete('delete', 'Delete something?'),
  logIn('log_in', 'Log in to an account?'),
  changeSetting('change_setting', 'Change a setting of this computer?'),
  unclear('unclear', 'Go on with this?');

  StepPurpose(this.wireName, this.questionTitle);

  @override
  final String wireName;
  final String questionTitle;

  static StepPurpose decode(Object? json) => decodeWireName(values, json);
}
