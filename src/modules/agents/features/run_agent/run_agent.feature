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
      And no sandbox is left on "office-pc"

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
    Scenario: No sandbox goes on after the app was quit
      Given an agent on "office-pc" works on "Fix login" in the sandbox
      When the user quits the app on "office-pc"
      Then no sandbox is left on "office-pc"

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

    @server @runner
    Scenario: What an agent just wrote in the sandbox outlives the quit
      Given an agent on "office-pc" works on "Fix login" in the sandbox
      And the agent just changed "src/login.rs"
      When the user quits the app on "office-pc"
      And the user opens the app on "office-pc" again
      Then the next agent starts with the change to "src/login.rs"

  Rule: An agent in the sandbox reaches only the allowed hosts

    @runner
    Scenario: The sandbox opens only the allowed hosts
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then the sandbox of "Fix login" can reach only the allowed hosts
      And the sandbox of "Fix login" can reach neither "office-pc" nor its home network
      And nothing of the sandbox is left after the task

    @runner
    Scenario: No agent starts in a sandbox that reaches the whole network
      Given the runner "office-pc" runs agents only "In the sandbox"
      But its sandboxes cannot be cut off from the network
      When the task "Fix login" starts on it
      Then the agent never starts
      And the task says that the reachable sites cannot be limited

    @runner
    Scenario: An allowed name that leads to the computer opens nothing
      Given the runner "office-pc" runs agents only "In the sandbox"
      And the task "Fix login" may reach "localhost"
      When it runs the task "Fix login"
      Then the sandbox of "Fix login" cannot reach "office-pc" through "localhost"

  Rule: An agent in the sandbox sees nothing of the computer

    @runner
    Scenario: The sandbox gets only a copy of the code of its task
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then the sandbox of "Fix login" shares no folder of "office-pc"
      And the agent of "Fix login" can still commit its work

    @runner
    Scenario: Nothing in the sandbox tells about the computer
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then no file, variable or folder name in the sandbox names a folder of "office-pc"
      And the sandbox shows neither the time zone nor the size of "office-pc"

    @runner
    Scenario: The sandbox gets nothing of the computer to use
      Given the runner "office-pc" runs agents only "In the sandbox"
      When it runs the task "Fix login"
      Then the sandbox of "Fix login" gets no SSH key, clipboard, browser, skill or tool of "office-pc"
      And the sandbox of "Fix login" comes only from the one prepared on "office-pc"

    @runner
    Scenario: No agent starts while the sandbox would lend something
      Given the runner "office-pc" runs agents only "In the sandbox"
      But its sandboxes would get to use the SSH keys of "office-pc"
      When the task "Fix login" starts on it
      Then the agent never starts
      And the task says that the sandbox would lend something

    @runner
    Scenario: The sandbox gets nothing of a file that is hidden from agents
      Given the runner "office-pc" runs agents only "In the sandbox"
      And the project holds the hidden file ".env" now and in its history
      When it runs the task "Fix login"
      Then the agent of "Fix login" finds the project with its history
      But it finds nothing that ".env" ever held

    @runner
    Scenario: A hidden file gets no other name in the sandbox
      Given the runner "office-pc" runs agents only "In the sandbox"
      And the project holds the hidden file ".env" now and in its history
      When the agent of "Fix login" saves the hidden file ".env" as "notes.txt"
      Then the task says that the contents of "notes.txt" never were in the sandbox
      And "office-pc" gets the other work of the agent but not "notes.txt"

    @runner
    Scenario: A link that leads out of the project stays in the sandbox
      Given the runner "office-pc" runs agents only "In the sandbox"
      When the agent of "Fix login" leaves a link that leads out of the project
      Then the task says that the link was left in the sandbox
      And "office-pc" gets the other work of the agent but no link

    @runner
    Scenario: No page of an agent in the sandbox opens on the computer
      Given the runner "office-pc" runs agents only "In the sandbox"
      And "office-pc" allows agents to open pages in its browser
      When the agent of "Fix login" opens a page of its project
      Then the task says that no page opens with the sandbox on
      And the browser of "office-pc" stays closed

  Rule: Work from the sandbox never costs a person a file

    @runner
    Scenario: What a person wrote into a hidden file stays
      Given the runner "office-pc" runs agents only "In the sandbox"
      And the project holds the hidden file ".env" now and in its history
      When the agent of "Fix login" works while a person changes ".env" on "office-pc"
      Then "office-pc" gets the other work of the agent
      And ".env" on "office-pc" still holds what the person wrote

    @runner
    Scenario: Work that has to stay in the sandbox is named
      Given the runner "office-pc" runs agents only "In the sandbox"
      When the agent of "Fix login" starts a repository of its own in "web"
      Then the task says that "web" is a repository of its own
      And "office-pc" gets the other work of the agent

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
