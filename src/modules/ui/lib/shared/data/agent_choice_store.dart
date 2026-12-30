import 'package:agent_orchestration/shared/data/models/agent_choice.dart';

abstract interface class AgentChoiceStore {
  Future<AgentChoice?> readChoice();

  Future<void> saveChoice(AgentChoice choice);
}
