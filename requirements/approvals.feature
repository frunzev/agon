Feature: Approvals

  Rule: A user can approve from the app what an agent asks for

    @ui
    Scenario: Waiting approvals show when the user opens the app
      Given the agent of "Fix login" asks to push to "main"
      When the user opens the app
      Then the app shows "Fix login wants to push to main"
      And it offers "Approve" and "Deny"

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

    @ui
    Scenario: One tap decides, with no password
      Given the agent of "Fix login" asks to push to "main"
      When the user taps "Approve"
      Then the approval is decided
      And the user was not asked for a password or fingerprint

    @server
    Scenario: Any client of the user can decide
      Given the clients "laptop" and "phone" are paired
      And the agent of "Fix login" asks to push to "main"
      When the user approves it on "phone"
      Then "laptop" shows the approval as decided

    @server
    Scenario: An approval of a finished run can no longer be decided
      Given the run of "Fix login" finished with an approval undecided
      When the user tries to approve it
      Then the decision is refused
      And the app no longer lists the approval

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
        | repository               | place                           |
        | github.com/acme/api      | github.com/acme/api             |
        | a folder ~/projects/api  | ~/projects/api on this computer |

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

    @server @runner
    Scenario: The user sets through Agon whether a task asks
      Given the task "Fix login" is set to ask
      When the user tells Agon "let Fix login never ask me"
      Then the task "Fix login" is set to never ask
