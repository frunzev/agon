import 'package:agent_orchestration/data/models/agent_choice.dart';

abstract interface class AgentChoiceStore {
  Future<AgentChoice?> readChoice();

  Future<void> saveChoice(AgentChoice choice);
}
