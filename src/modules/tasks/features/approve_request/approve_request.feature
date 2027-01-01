Feature: Approvals

  Rule: A user can approve from the app what an agent asks for

    @ui
    Scenario: Waiting approvals show when the user opens the app
      Given the agent of "Fix login" asks to push to "main"
      When the user opens the app
      Then the app shows "Fix login wants to push to main"
      And it offers "Approve" and "Deny"

    @ui
    Scenario: A request that came while the phone slept shows when it wakes
      Given the phone of the user sleeps with the app open
      And meanwhile the agent of "Fix login" asks to push to "main"
      When the phone wakes
      Then the app shows "Fix login wants to push to main"

    @server @runner
    Scenario: Approving lets the agent go on
      Given the agent of "Fix login" waits to run "rm -rf build"
      When the user approves it
      Then the agent runs "rm -rf build"
      And the agent keeps working

    @server @runner
    Scenario: Denying stops the action but not the agent
      Given the agent of "Fix login" waits to run "rm -rf build"
      When the user denies it
      Then "rm -rf build" does not run
      And the agent is told "The person denied this command."
      And the agent keeps working

    @runner
    Scenario Outline: Codex and Gemini CLI ask only before a push
      Given the task "Fix login" of a "<agent>" agent is set to ask
      When its agent runs "rm -rf build"
      Then "rm -rf build" runs
      And no approval is asked for

      Examples:
        | agent      |
        | Codex      |
        | Gemini CLI |

    @ui
    Scenario: One tap decides, with no password
      Given the agent of "Fix login" asks to push to "main"
      When the user taps "Approve"
      Then the approval is decided
      And the user was not asked for a password or fingerprint

    @ui
    Scenario: Two quick taps decide only one request
      Given the agent of "Fix login" asks to push to "main"
      And it also asks to push to "develop"
      When the user quickly taps "Approve" twice
      Then only one of the two pushes is approved

    @ui
    Scenario: Nothing to approve is hidden at the side
      Given the agent of "Fix login" asks to push a commit with a long name
      When the user opens the Approvals page
      And the user presses the entry "Push 1 commit to main"
      Then the whole name of the commit is in view

    @ui
    Scenario: A push is denied from the row of its task
      Given the agent of "Fix login" asks to push to "main"
      When the user taps "Deny"
      Then the request is denied
      And the page does not offer "Approve"

    @ui
    Scenario Outline: A command runs in the task list only when it may run
      Given the user <decided> the agent of "Fix login" to run "npm test"
      When the user opens the app
      Then the app shows "<work> on office-server"

      Examples:
        | decided | work             |
        | allowed | Running npm test |
        | denied  | Working          |

    @server
    Scenario: Any client of the user can decide
      Given the clients "laptop" and "phone" are paired
      And the agent of "Fix login" asks to push to "main"
      When the user approves it on "phone"
      Then "laptop" shows the approval as decided

    @server
    Scenario: An approval that changed after it was shown is not given
      Given the agent of "Fix login" asks to push to "main"
      And the user looks at the request
      When the request changes to a push to "release"
      And the user approves the request as it was shown
      Then nothing is approved
      And the user is told to look at the request again

    @server
    Scenario Outline: An approval of a finished run can no longer be decided
      Given "Fix login" runs on a computer that is <role>
      And its run finished with an approval undecided
      When the user tries to approve it on every device
      Then the decision is refused
      And no device shows the approval as open

      Examples:
        | role                |
        | only a runner       |
        | a client and runner |

  Rule: A request ends with the work that asked for it

    @runner
    Scenario Outline: The request of an ended agent never opens again
      Given the agent of "Fix login" waits to run "rm -rf build"
      When <event>
      And the next agent asks to run "rm -rf build"
      Then only the request of the next agent is open
      And the earlier one can no longer be approved

      Examples:
        | event                                            |
        | the user stops the work and starts it again      |
        | the user stops the work and writes "Go on"       |
        | the computer of the agent stops and starts again |

    @ui
    Scenario: The chat says that the command was never allowed
      Given the chat of "Fix login" is open and its agent asks to run "npm test"
      When the work of "Fix login" is stopped
      Then the page shows "Never allowed npm test"
      And the page does not show "Ran npm test"

    @ui
    Scenario: The entry and the number in the menu go at once
      Given the agent of "Fix login" asks to push to "main"
      And the user opens the Approvals page
      When the work of "Fix login" is stopped
      Then the page no longer shows "Push 1 commit to main"
      And the menu counts no waiting approval

  Rule: A request opens where the user decides about it

    @ui
    Scenario: A push opens the chat of its task
      Given the agent of "Fix login" asks to push to "main"
      When the user opens the Approvals page
      And the user presses the entry "Push 1 commit to main"
      Then the page "Fix login" opens
      And the page shows "Approve push"

    @ui
    Scenario: A command opens the chat of its task
      Given the agent of "Fix login" asks to run "rm -rf build"
      When the user opens the Approvals page
      And the user presses the entry "Run rm -rf build"
      Then the page "Fix login" opens
      And the page shows "Approve command"

    @ui
    Scenario: A changed workflow opens its change
      Given the changed workflow "train-ranker" waits for a signature
      When the user opens the Approvals page
      And the user presses the entry "Sign workflow train-ranker"
      Then the page "train-ranker" opens
      And the page shows "Sign change"

    @ui
    Scenario: A request of another workspace says where its task is
      Given an agent of another workspace asks to push to "main"
      When the user opens the Approvals page
      And the user presses the entry "Push 1 commit to main"
      Then the page shows "This task is in another workspace. Switch to it first."

    @ui
    Scenario: A changed workflow of another workspace says where it is
      Given a changed workflow of another workspace waits for a signature
      When the user opens the Approvals page
      And the user presses the entry "Sign a workflow"
      Then the page shows "This workflow is in another workspace. Switch to it first."

  Rule: Only clients of a workspace can act on its tasks

    @server
    Scenario Outline: A client outside the workspace is refused
      Given the task "Fix login" runs in the workspace "acme"
      And the client "guest-laptop" is not in "acme"
      When "guest-laptop" tries to <action>
      Then the request is refused
      And "Fix login" goes on unchanged

      Examples:
        | action                              |
        | approve a push of "Fix login"       |
        | cancel the run of "Fix login"       |
        | retry the run of "Fix login"        |
        | write to the agent of "Fix login"   |

    @runner
    Scenario: A runner accepts only approvals from its workspace
      Given the agent of "Fix login" waits to push in "acme"
      When an approval signed by a client outside "acme" arrives
      Then the runner does not push

  Rule: A user can set a task to never ask for approval

    @runner
    Scenario: The agent of a never-ask task runs commands without asking
      Given the task "Fix login" is set to never ask
      When its agent runs "rm -rf build"
      Then "rm -rf build" runs
      And no approval is asked for

    @runner
    Scenario: The agent of a never-ask task pushes without asking
      Given the task "Fix login" is set to never ask
      When its agent pushes to "fix-login"
      Then the push happens
      And no approval is asked for

    @runner
    Scenario Outline: A finished push says where it went
      Given the task "Fix login" works in "<repository>"
      When the push of its one commit to "fix-login" is approved
      Then the task says "Pushed 1 commit to fix-login in <place>"

      Examples:
        | repository              | place               |
        | github.com/acme/api     | github.com/acme/api |
        | a folder ~/projects/api | api                 |

    @server
    Scenario: The setting holds for its own task only
      Given the tasks "Fix login" and "Write docs" are in the project "api"
      And "Fix login" is set to never ask
      And "Write docs" is set to ask
      When both agents run "rm -rf build"
      Then only the agent of "Write docs" asks for approval

    @server
    Scenario: The task's setting wins over its workspace's
      Given the workspace "acme" is set to ask
      And its task "Fix login" is set to never ask
      When the agent of "Fix login" runs "rm -rf build"
      Then no approval is asked for

    @server
    Scenario: The setting of a workflow's step wins over its task's
      Given the task "Fix login" is set to never ask but its workflow's step to ask
      When its agent runs "rm -rf build"
      Then an approval is asked for

    @server @runner
    Scenario: The user sets through Agon whether a task asks
      Given the task "Fix login" is set to ask
      When the user tells Agon "let Fix login never ask me"
      Then the task "Fix login" is set to never ask

  Rule: The user decides for each workspace whether agents ask first

    @ui
    Scenario: Agents ask before risky actions
      Given the user chose "Auto" for the agents of "acme"
      When the user chooses "Ask me" in the settings of "acme"
      Then agents of "acme" ask before risky actions

    @ui
    Scenario: Agents act on their own again
      Given the user chose "Ask me" for the agents of "acme"
      When the user chooses "Auto" in the settings of "acme"
      Then agents of "acme" act without asking

    @ui
    Scenario: The choice of one workspace leaves the others as they are
      Given the user chose "Auto" for the agents of "personal"
      When the user chooses "Ask me" in the settings of "acme"
      Then agents of "personal" act without asking
