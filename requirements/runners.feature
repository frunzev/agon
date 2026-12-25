Feature: Runners

  Rule: A user can connect many runners

    @server
    Scenario: Pairing another runner keeps the paired ones
      Given the runner "office-pc" is paired
      When the user pairs the runner "home-pc"
      Then the paired runners are:
        | runner    |
        | office-pc |
        | home-pc   |

    @ui
    Scenario: The app lists every paired runner
      Given the runners "office-pc" and "home-pc" are paired
      When the user opens the runners screen
      Then the runners screen lists "office-pc" and "home-pc"

  Rule: Many tasks run at the same time on many runners

    @server @runner
    Scenario: Two tasks run at the same time on two runners
      Given the runners "office-pc" and "home-pc" are paired and idle
      When the user starts the tasks "Fix login" and "Write docs"
      Then both tasks are running at the same time
      And "office-pc" runs one task and "home-pc" runs the other

    @server @runner
    Scenario: A busy runner does not hold back a new task
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" runs the task "Fix login"
      When the user starts the task "Write docs"
      Then "home-pc" runs "Write docs"
      And "office-pc" still runs "Fix login"

    @ui
    Scenario: The app shows every running task with its runner
      Given "office-pc" runs "Fix login" and "home-pc" runs "Write docs"
      When the user opens the tasks screen
      Then "Fix login" shows it runs on "office-pc"
      And "Write docs" shows it runs on "home-pc"

  Rule: Data is saved on the app server

    @server @runner
    Scenario: A finished step is saved on the app server
      Given the runner "office-pc" runs the task "Fix login"
      When "office-pc" finishes the step "Build"
      Then the app server holds the result of the step "Build"

    @server @runner
    Scenario: An agent's log is saved on the app server as it works
      Given the runner "office-pc" runs the task "Fix login"
      When its agent writes "tests pass" to the log
      Then the app server holds the log line "tests pass"

  Rule: When a runner dies, its agent's work continues on another runner

    @server @runner
    Scenario: A dead runner's unfinished step moves to another runner
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" finished the step "Build" of the task "Fix login"
      And "office-pc" runs the step "Test" of the task "Fix login"
      When "office-pc" dies
      Then "home-pc" runs the step "Test" of the task "Fix login"
      And the app server still holds the result of the step "Build"

    @server @runner
    Scenario: The agent continues from the work it already did
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the change to "src/login.rs"

    @server @runner
    Scenario: A step tied to the dead runner also moves
      Given the step "Fix" of "Fix login" is tied to the runner "office-pc"
      And the runner "home-pc" is paired
      When "office-pc" dies
      Then "home-pc" continues the step "Fix"

    @server @runner
    Scenario: Work waits for a runner when none is left
      Given only the runner "office-pc" is paired
      And "office-pc" runs the step "Test" of the task "Fix login"
      When "office-pc" dies
      And the runner "home-pc" comes online later
      Then "home-pc" continues the step "Test" of the task "Fix login"

    @server @runner
    Scenario: A runner that restarts goes on with its lost step
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When "office-pc" stops and starts again within a few seconds
      Then "office-pc" continues the step "Test" of the task "Fix login"
      And the task never shows a step that no runner works on

    @ui
    Scenario: The app shows the dead runner and where work went on
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" runs the task "Fix login"
      When "office-pc" dies
      Then the runners screen shows "office-pc" as offline
      And the task "Fix login" shows it runs on "home-pc"
