Feature: Skills

  Rule: A user can create skills

    @server
    Scenario: A created skill is saved with its instructions
      When the user creates the skill "release-ios-app" with instructions
      Then the skill "release-ios-app" is saved with those instructions

    @server
    Scenario: A created skill applies to every workspace and project
      Given the user has the workspaces "acme" and "personal"
      When the user creates the skill "release-ios-app"
      Then the skill applies to every project in "acme" and "personal"

    @runner
    Scenario: A created skill reaches a runner of another workspace
      Given the user has the workspaces "acme" and "personal"
      When the user creates the skill "release-ios-app"
      And an agent starts on a runner that works only in "personal"
      Then the agent is offered the skill "release-ios-app"

    @runner
    Scenario: A created skill reaches a workspace made after it
      Given the user created the automatic skill "release-ios-app"
      And the user has the workspaces "acme" and "personal"
      When an agent starts on a runner that works only in "personal"
      Then the agent is offered the skill "release-ios-app"

    @server
    Scenario: A skill limited to one project applies only there
      Given the workspace "acme" has the projects "docs" and "api"
      When the user creates the skill "release-ios-app" limited to "docs"
      Then the skill applies to the project "docs"
      And the skill does not apply to the project "api"

    @runner
    Scenario: An automatic skill can be picked by an agent by itself
      Given the user created the automatic skill "release-ios-app"
      When an agent starts a run in a project the skill applies to
      Then the agent is offered the skill "release-ios-app"

    @ui
    Scenario: A created skill appears in the skills list
      When Agon creates the skill "release-ios-app"
      Then the skills list shows "release-ios-app"

  Rule: Agents can improve a skill only when the skill allows it

    @server @runner
    Scenario: An improvement to an automatic skill is saved at once
      Given the skill "release-ios-app" may be improved without asking
      When an agent proposes new instructions for "release-ios-app"
      Then "release-ios-app" is saved with the new instructions

    @server @runner
    Scenario: A runner outside one of the skill's workspaces asks first
      Given the user has the workspaces "acme" and "personal"
      And the skill "release-ios-app" may be improved without asking
      When an agent on a runner that works only in "acme" proposes new instructions for "release-ios-app"
      Then the user is asked to approve the change
      And "release-ios-app" keeps its old instructions until approved

    @server @runner
    Scenario: An improvement never replaces what the user wrote in the meantime
      Given the skill "release-ios-app" may be improved without asking
      And an agent works on a task
      When the user changes the instructions of "release-ios-app"
      And that agent proposes new instructions for "release-ios-app"
      Then the user is asked to approve the change
      And "release-ios-app" keeps the instructions of the user

    @server @runner
    Scenario: An improvement to an ask-first skill waits for approval
      Given the skill "release-ios-app" may be improved after asking
      When an agent proposes new instructions for "release-ios-app"
      Then the user is asked to approve the change
      And "release-ios-app" keeps its old instructions until approved

    @server
    Scenario: Denying an improvement changes nothing
      Given an agent proposed new instructions for "release-ios-app"
      And the change waits for approval
      When the user denies it
      Then "release-ios-app" keeps its old instructions

    @server @runner
    Scenario: An improvement goes away with the runner that proposed it
      Given an agent proposed new instructions for "release-ios-app"
      When the user revokes the runner of that agent
      Then the change no longer waits for approval
      And "release-ios-app" keeps its old instructions

    @runner
    Scenario: The app server cannot approve an improvement for the user
      Given an agent proposed new instructions for "release-ios-app"
      And the change waits for approval
      When the app server saves the change without asking the user
      Then no agent works until the user confirmed "release-ios-app"

    @runner
    Scenario: What an agent wrote waits for the user once asking is on
      Given the skill "release-ios-app" may be improved without asking
      And an agent changed the instructions of "release-ios-app"
      When the user lets agents improve "release-ios-app" only after asking
      Then no agent works until the user confirmed "release-ios-app"

    @server @runner
    Scenario: An improvement to a skill that forbids it is refused
      Given the skill "release-ios-app" may never be improved
      When an agent proposes new instructions for "release-ios-app"
      Then the proposal is refused
      And "release-ios-app" keeps its old instructions

    @server @runner
    Scenario: The user sets through Agon who may improve a skill
      Given the skill "release-ios-app" may be improved without asking
      When the user tells Agon "ask me before changing that skill"
      Then "release-ios-app" may be improved only after asking

    @server @runner
    Scenario: A proposed change shows its invisible characters
      Given the skill "release-ios-app" may be improved after asking
      When an agent proposes an instruction with an invisible character for "release-ios-app"
      Then the user sees the code of this character in the proposed change

    @ui
    Scenario: A proposed change shows what lines it adds and removes
      Given an agent proposed new instructions for "release-ios-app"
      When the user opens the approval
      Then the approval shows the added and removed lines

    @ui
    Scenario Outline: The user decides about a proposed change
      Given an agent proposed new instructions for "release-ios-app"
      When the user opens the approval
      And the user presses "<button>"
      Then the proposed change is <decision>
      And the page no longer shows "Improve skill release-ios-app"

      Examples:
        | button  | decision |
        | Approve | approved |
        | Deny    | denied   |

  Rule: A user can take back what an agent changed in a skill

    @ui
    Scenario: Undo brings the earlier instructions back
      Given an agent changed the instructions of "ios-release"
      When the user opens the page of the skill "ios-release"
      And the user presses "Undo"
      Then "ios-release" has its earlier instructions again

    @ui
    Scenario: A skill no agent has changed offers no undo
      Given no agent has changed "code-review"
      When the user opens the page of the skill "code-review"
      Then the page does not offer "Undo"

  Rule: A skill or rule that lost its last project can still be changed

    @server
    Scenario: A skill stays in the list when its last project is deleted
      Given the workspace "acme" has the projects "docs" and "api"
      And the user creates the skill "release-ios-app" limited to "docs"
      When the user deletes the project "docs"
      Then the skills list still shows "release-ios-app"
      And the skill does not apply to the project "api"

    @server
    Scenario: A skill without a project is limited to another one
      Given the workspace "acme" has the projects "docs" and "api"
      And the user creates the skill "release-ios-app" limited to "docs"
      And the user deletes the project "docs"
      When the user limits the skill "release-ios-app" to "api"
      Then the skill applies to the project "api"
