Feature: Run agent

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

  Rule: Only one agent works on a step, also when the places change

    @server @runner
    Scenario: The agent goes on alone when a place is added
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When the user adds the place "In the sandbox" on "office-pc"
      Then "office-pc" continues the step "Test" of the task "Fix login"
      And only one agent works on "office-pc"

    @server @runner
    Scenario: No agent stays in a place that was taken back
      Given an agent on "office-pc" works on "Fix login" in the sandbox
      When the user lets agents on "office-pc" work only "On this computer"
      Then no agent works on "office-pc" any more
      And no container is left on "office-pc"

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

  Rule: Quitting the app stops the agents on this computer

    @server @runner
    Scenario: No agent goes on after the app was quit
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When the user quits the app on "office-pc"
      Then the app is closed within 10 seconds
      And no agent works on "office-pc" any more

    @server @runner
    Scenario: No container goes on after the app was quit
      Given an agent on "office-pc" works on "Fix login" in the sandbox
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

  Rule: An agent in a container reaches only the allowed hosts

    @runner
    Scenario: An agent in Docker reaches only the allowed hosts
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then the agent can reach only the allowed hosts
      And nothing of the container network is left after the task

    @runner
    Scenario: No agent starts in a container that reaches the whole network
      Given the runner "office-pc" runs agents only "In the sandbox"
      But its containers cannot be cut off from the network
      When the task "Fix login" starts on it
      Then the agent never starts
      And the task says that the reachable sites cannot be limited

  Rule: An agent in a container sees nothing of the computer

    @runner
    Scenario: The container gets only the code of its task
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then the container of "Fix login" gets no other folder of "office-pc"
      And the agent of "Fix login" can still commit its work

    @runner
    Scenario: Nothing in the container names a folder of the computer
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then no file, variable or folder name in the container names a folder of "office-pc"

    @runner
    Scenario: The container gets no rights over the computer
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then the container of "Fix login" runs without any extra right
      And the container of "Fix login" comes only from the image built on "office-pc"

  Rule: The programs of an agent never reach the screen or the keyboard

    @guard
    Scenario Outline: A program of an agent is refused
      Given an agent works directly on the Mac "macbook"
      When a program of the agent asks for "<part of the computer>"
      Then the computer refuses it

      Examples:
        | part of the computer       |
        | the picture of the screen  |
        | the keyboard and the mouse |
        | the windows of other apps  |
        | the clipboard              |
        | the microphone             |
        | the camera                 |
        | the other open terminals   |
        | the other running programs |

    @guard
    Scenario: The agent still does its own work
      Given an agent works directly on the Mac "macbook"
      When a program of the agent changes a file of its task
      Then the file is changed
