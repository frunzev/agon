import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/data/agent_choice_store.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String _choiceKey = 'agon_agent_choice';

final class SharedPreferencesAgentChoiceStore implements AgentChoiceStore {
  const SharedPreferencesAgentChoiceStore();

  @override
  Future<AgentChoice?> readChoice() async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    final String? storedChoice = preferences.getString(_choiceKey);
    if (storedChoice == null) {
      return null;
    }
    return decodeAgentChoice(jsonDecode(storedChoice));
  }

  @override
  Future<void> saveChoice(AgentChoice choice) async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    await preferences.setString(
      _choiceKey,
      jsonEncode(encodeAgentChoice(choice)),
    );
  }
}
