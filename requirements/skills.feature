Feature: Skills

  Rule: A user can create skills

    @server
    Scenario: A created skill is saved with its instructions
      When the user creates the skill "Release iOS app" with instructions
      Then the skill "Release iOS app" is saved with those instructions

    @server
    Scenario: A created skill applies to every workspace and project
      Given the user has the workspaces "acme" and "personal"
      When the user creates the skill "Release iOS app"
      Then the skill applies to every project in "acme" and "personal"

    @server
    Scenario: A skill limited to one project applies only there
      Given the workspace "acme" has the projects "docs" and "api"
      When the user creates the skill "Release iOS app" limited to "docs"
      Then the skill applies to the project "docs"
      And the skill does not apply to the project "api"

    @runner
    Scenario: An automatic skill can be picked by an agent by itself
      Given the user created the automatic skill "Release iOS app"
      When an agent starts a run in a project the skill applies to
      Then the agent is offered the skill "Release iOS app"

    @ui
    Scenario: A created skill appears in the skills list
      When Agon creates the skill "Release iOS app"
      Then the skills list shows "Release iOS app"

  Rule: Agents can improve a skill only when the skill allows it

    @server @runner
    Scenario: An improvement to an automatic skill is saved at once
      Given the skill "Release iOS app" may be improved without asking
      When an agent proposes new instructions for "Release iOS app"
      Then "Release iOS app" is saved with the new instructions

    @server @runner
    Scenario: An improvement to an ask-first skill waits for approval
      Given the skill "Release iOS app" may be improved after asking
      When an agent proposes new instructions for "Release iOS app"
      Then the user is asked to approve the change
      And "Release iOS app" keeps its old instructions until approved

    @server
    Scenario: Denying an improvement changes nothing
      Given an agent proposed new instructions for "Release iOS app"
      And the change waits for approval
      When the user denies it
      Then "Release iOS app" keeps its old instructions

    @server @runner
    Scenario: An improvement to a skill that forbids it is refused
      Given the skill "Release iOS app" may never be improved
      When an agent proposes new instructions for "Release iOS app"
      Then the proposal is refused
      And "Release iOS app" keeps its old instructions

    @server @runner
    Scenario: The user sets through Agon who may improve a skill
      Given the skill "Release iOS app" may be improved without asking
      When the user tells Agon "ask me before changing that skill"
      Then "Release iOS app" may be improved only after asking

    @ui
    Scenario: A proposed change shows what lines it adds and removes
      Given an agent proposed new instructions for "Release iOS app"
      When the user opens the approval
      Then the approval shows the added and removed lines
