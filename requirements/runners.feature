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

    @server @runner
    Scenario: A computer whose runner does not work holds back no task
      Given the runner "home-pc" is paired
      And "office-pc" can work on two tasks at a time
      And the runner on "office-pc" stops while its app stays open
      When the user starts the task "Fix login"
      Then "home-pc" runs "Fix login"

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
      Then the app server holds the encrypted log line "tests pass"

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
    Scenario: The step of a dead runner moves while its app stays open
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" runs the step "Test" of the task "Fix login"
      When the runner on "office-pc" stops while its app stays open
      Then "home-pc" runs the step "Test" of the task "Fix login"

    @server @runner
    Scenario: The agent continues from the work it already did
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the change to "src/login.rs"

    @server @runner
    Scenario: Work the agent committed is not lost
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" committed "src/login.rs" in "Fix login"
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
    Scenario: A task moves even if the user chose the dead runner for it
      Given the runners "office-pc" and "home-pc" are paired
      And the task "Fix login" runs only on "office-pc"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"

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

  Rule: Work saved for a lost step is never dropped

    @server @runner
    Scenario: A runner that worked on the task before takes the saved work
      Given the runners "office-pc" and "home-pc" are paired
      And "home-pc" finished the step "Build" of the task "Fix login"
      And "office-pc" runs the step "Test" of the task "Fix login"
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the change to "src/login.rs"

    @server @runner
    Scenario: Saved work that does not fit is kept beside the folder
      Given the runners "office-pc" and "home-pc" are paired
      And "home-pc" finished the step "Build" of the task "Fix login"
      And "office-pc" runs the step "Test" of the task "Fix login"
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      And "home-pc" has another version of "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And "home-pc" keeps both versions of "src/login.rs"
      And the agent and the log of "Fix login" name the file that was kept

    @server @runner
    Scenario: A file in an old text encoding is saved too
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" wrote Latin-1 to "docs/old.txt" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the same Latin-1 text in "docs/old.txt"

    @server @runner
    Scenario: The log tells when changes cannot be saved
      Given "office-pc" runs the step "Build" of the task "Fix login"
      When nobody can read a file of "Fix login" on "office-pc"
      Then the log of "Fix login" says "could not be saved"

  Rule: Quitting the app stops the agents on this computer

    @server @runner
    Scenario: No agent goes on after the app was quit
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When the user quits the app on "office-pc"
      Then the app is closed within 10 seconds
      And no agent works on "office-pc" any more

    @server @runner
    Scenario: No container goes on after the app was quit
      Given an agent on "office-pc" works on "Fix login" in Docker
      When the user quits the app on "office-pc"
      Then no container is left on "office-pc"

    @server @runner
    Scenario Outline: No agent goes on after the app was ended by force
      Given an agent on "office-pc" works on "Fix login" and <asks>
      When the app on "office-pc" is ended by force
      Then no agent works on "office-pc" any more

      Examples:
        | asks                      |
        | never asks                |
        | asks before risky actions |

    @server @runner
    Scenario: The stopped work goes on after the next start
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When the user quits the app on "office-pc"
      And the user opens the app on "office-pc" again
      Then "office-pc" continues the step "Test" of the task "Fix login"
      And only one agent works on "office-pc"

  Rule: Only one agent works on a step, also when the places change

    @server @runner
    Scenario: The agent goes on alone when a place is added
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When the user adds the place "In Docker" on "office-pc"
      Then "office-pc" continues the step "Test" of the task "Fix login"
      And only one agent works on "office-pc"

    @server @runner
    Scenario: No agent stays in a place that was taken back
      Given an agent on "office-pc" works on "Fix login" in Docker
      When the user lets agents on "office-pc" work only "On this computer"
      Then no agent works on "office-pc" any more
      And no container is left on "office-pc"

  Rule: Agents work only in whole copies of a repository

    @server @runner
    Scenario: A copy that was cut off is made anew
      Given the app on "office-pc" crashed while copying the code of "Fix login"
      When the user opens the app on "office-pc" again
      Then an agent on "office-pc" works on "Fix login"
      And nothing of the cut-off copy is left on "office-pc"

    @server @runner
    Scenario: A task folder that was cut off is filled anew
      Given the app on "office-pc" crashed while filling the folder of "Fix login"
      When the user opens the app on "office-pc" again
      Then an agent on "office-pc" works on "Fix login"
      And the agent on "office-pc" finds all files of "Fix login"

    @server @runner
    Scenario: A half copy of an older app is put aside with all it holds
      Given an older app left a half copy with "notes.txt" on "office-pc"
      When the user starts the task "Fix login"
      Then an agent on "office-pc" works on "Fix login"
      And "notes.txt" of the half copy is still on "office-pc"

  Rule: An agent goes on while the app server cannot be reached

    @server @runner
    Scenario: What the agent writes meanwhile is saved once
      Given "office-pc" runs the step "Build" of the task "Fix login"
      When the app server cannot be reached
      And the agent writes "tests pass" meanwhile
      And the app server answers again
      Then the app server holds the encrypted log line "tests pass" once
      And the agent was started only once

    @server @runner
    Scenario: A step that ends meanwhile is not done again
      Given "office-pc" runs the step "Build" of the task "Fix login"
      When the app server cannot be reached
      And the agent ends its work meanwhile
      And the app server answers again
      Then the step "Build" ends
      And the agent was started only once

    @server @runner
    Scenario: A task whose answer is lost on the way is still worked on
      Given "office-pc" can work on two tasks at a time
      And "office-pc" runs the step "Build" of the task "Fix login"
      When the answer that gives "office-pc" the task "Write docs" is lost
      Then an agent on "office-pc" works on "Write docs"

  Rule: A user decides which work a runner takes

    @ui
    Scenario: A paused runner takes no new runs
      Given the runner "office-server" takes new runs
      When the user opens the page of the runner "office-server"
      And the user presses "Pause new runs"
      Then the runner "office-server" takes no new runs

    @ui
    Scenario: A paused runner is resumed
      Given the runner "office-server" is paused
      When the user opens the page of the runner "office-server"
      And the user presses "Resume new runs"
      Then the runner "office-server" takes new runs

    @server
    Scenario: A runner is paused and resumed on its own computer
      Given the runner "office-pc" is paired
      When the user presses "Pause new runs" on "office-pc" itself
      Then "office-pc" takes no new runs
      And the user can press "Resume new runs" on "office-pc" itself

    @ui
    Scenario: This computer offers a second place for agents
      Given this computer runs agents only "In Docker"
      When the user opens the page of the runner "air-laptop"
      And the user clicks the choice "On this computer"
      Then this computer offers "In Docker" and "On this computer"

    @ui
    Scenario: The last place for agents cannot be turned off
      Given this computer runs agents only "In Docker"
      When the user opens the page of the runner "air-laptop"
      And the user clicks the choice "In Docker"
      Then this computer offers only "In Docker"

    @ui
    Scenario: A computer without Docker runs agents without it
      Given this computer runs agents only "In Docker"
      And Docker is not running on this computer
      When the user opens the section "Devices"
      And the user presses "Run agents without Docker"
      Then this computer offers "In Docker" and "On this computer"
      And the page no longer shows "This computer can't run tasks"

  Rule: The place a task needs decides which runner takes it

    @server @runner
    Scenario: A task for Docker goes to the runner that offers Docker
      Given the runner "office-pc" runs agents only "On this computer"
      And the runner "home-pc" runs agents only "In Docker"
      When the user starts the task "Fix login" that runs "In Docker"
      Then "home-pc" runs "Fix login"

    @server @runner
    Scenario: A task for Docker waits while no runner offers Docker
      Given the runner "office-pc" runs agents only "On this computer"
      When the user starts the task "Fix login" that runs "In Docker"
      And the user starts the task "Write docs" that runs "On this computer"
      Then "office-pc" runs "Write docs"
      And the task "Fix login" still waits for a runner

    @server @runner
    Scenario: Work on this computer goes on while Docker does not answer
      Given Docker on "office-pc" does not answer
      And the runner "office-pc" runs agents "In Docker" and "On this computer"
      When the user starts the task "Write docs" that runs "On this computer"
      Then "office-pc" runs "Write docs"

  Rule: A task that its computer cannot run says so

    @server @runner
    Scenario: A task fails when its computer is removed
      Given the runner "office-pc" is paired
      And the task "Fix login" runs only on "office-pc"
      When the user removes the computer "office-pc"
      Then the task "Fix login" fails and names "office-pc"

    @server @runner
    Scenario: The task goes on once the user chose another computer
      Given the runners "office-pc" and "home-pc" are paired
      And the task "Fix login" runs only on "office-pc"
      And the user removes the computer "office-pc"
      And the task "Fix login" fails and names "office-pc"
      When the user chooses "home-pc" for "Fix login" and retries it
      Then "home-pc" runs "Fix login"

    @server @runner
    Scenario: A task fails when its files are on another computer
      Given the runner "office-pc" is paired
      And the computer of the user runs tasks and holds the project folder
      When the user starts the task "Fix login" only on "office-pc"
      Then the task "Fix login" fails and names "office-pc"

  Rule: A user is told when the app server cannot be reached

    @ui
    Scenario: The devices say that the runners still work
      Given the app server cannot be reached
      When the user opens the section "Devices"
      Then the page shows "Can't reach the app server"
      And the page shows "Runners on this network still work."

    @ui
    Scenario: The devices say it too when there is no runner
      Given the app server cannot be reached
      And the user has no runner
      When the user opens the section "Devices"
      Then the page shows "Can't reach the app server"
      And the page does not show "Runners on this network still work."

    @ui
    Scenario: A runner that answers directly stays online
      Given the app server cannot be reached
      And the runner "mac-studio" answers on its direct link
      When the user opens the section "Devices"
      Then the runner "mac-studio" shows "Online"
      And the slots of "mac-studio" are shown as "1 of 4 busy"

    @ui
    Scenario: The runs of a runner that does not answer wait
      Given the app server cannot be reached
      And the runner "gpu-box" does not answer on its direct link
      When the user opens the section "Devices"
      Then the runner "gpu-box" shows "Unreachable"
      And the slots of "gpu-box" are shown as "Unknown"
      And the page shows "Runs for gpu-box wait until the server is back."

    @ui
    Scenario: A runner on the computer of the app server is gone with it
      Given the app server on "mac-studio" cannot be reached
      When the user opens the section "Devices"
      Then the runner "mac-studio" shows "Unreachable"
      And the slots of "mac-studio" are shown as "Unknown"

    @ui
    Scenario: The computer of the app server does not read online
      Given the app server on "main-mac" cannot be reached
      When the user opens the section "Devices"
      Then the device "main-mac" shows "Seen just now"

    @ui
    Scenario: The user tries at once to reach it again
      Given the app server cannot be reached
      When the user opens the section "Devices"
      And the user presses "Try now"
      Then the app server is reached again
      And the page no longer shows "Can't reach the app server"
