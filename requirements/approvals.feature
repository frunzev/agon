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

    @ui
    Scenario: A push is denied from the row of its task
      Given the agent of "Fix login" asks to push to "main"
      When the user taps "Deny"
      Then the request is denied
      And the page does not offer "Approve"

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

  Rule: Agents push only to the repos they may push to

    @runner
    Scenario: Nothing is pushed to a repo that agents may only read
      Given agents may only read the repo of "Fix login"
      When the agent of "Fix login" finishes with one commit
      Then nothing is pushed
      And no approval is asked for

    @ui
    Scenario: The project says what agents can do in each repo
      Given agents may push to "acme/app" and only read "acme/api"
      When the user opens the project of these repos
      Then the page says "Read and push" beside "acme/app"
      And the page says "Read only" beside "acme/api"

  Rule: A user answers an agent's question on the Approvals page

    @ui
    Scenario: One press answers the question
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user presses "Release"
      Then the agent of "Fix login" gets the answer "release"

    @ui
    Scenario: An empty answer is not sent
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user presses "Send"
      Then the page shows "Write an answer first"
      And the question of "Fix login" still waits

    @ui
    Scenario: An answer in the user's own words is sent
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user writes the answer "hotfix"
      And the user presses "Send"
      Then the agent of "Fix login" gets the answer "hotfix"

    @ui
    Scenario: The question leads to its task
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user presses the entry "Fix login #1"
      Then the page "Fix login" opens
      And the page shows "Which branch should it use?"
