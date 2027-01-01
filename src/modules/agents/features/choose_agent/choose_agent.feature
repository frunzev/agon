Feature: Agent choice

  Rule: A user chooses the agent, its model and its effort

    @ui
    Scenario Outline: The choices of a message box fit the chosen agent
      Given "<agent>" is added to this workspace
      When the user chooses "<agent>" in the message box
      Then the box offers only models of "<agent>"
      And the box offers only effort levels "<agent>" knows

      Examples:
        | agent       |
        | Claude Code |
        | Codex       |

    @ui
    Scenario: A chosen model and effort go with the message to Agon
      Given the user chose "Sonnet 5.6" and "Low" in Agon's message box
      When the user writes "what is running?" to Agon
      Then Agon answers with the model "Sonnet 5.6" and the effort "Low"

    @ui
    Scenario: The app remembers the last choice
      Given the user chose "Codex" with "High" in Agon's message box
      When the user closes the app and opens it again
      Then Agon's message box shows "Codex" with "High"

    @runner
    Scenario Outline: The agent runs with the chosen model and effort
      Given a task for "<agent>" with the model "<model>" and effort "<effort>"
      When a runner starts the task
      Then "<agent>" is started with the model "<model>"
      And "<agent>" is started with the effort "<effort>"

      Examples:
        | agent       | model      | effort |
        | Claude Code | Opus 5.6   | High   |
        | Codex       | GPT-6.2 Sol | Medium |

    @runner
    Scenario: A task without a choice uses the agent's own default
      Given a task for "Claude Code" without a model or an effort
      When a runner starts the task
      Then "Claude Code" is started without naming a model or an effort

    @runner
    Scenario: Codex works on this computer while files are hidden from agents
      Given the workspace hides the default files
      And a task for "Codex" without a model or an effort
      When a runner starts the task
      Then "Codex" is started without naming a model or an effort

    @server
    Scenario: A model of another agent is refused
      Given a task for "Claude Code"
      When a client saves it with the model "GPT-6.2 Sol"
      Then the server refuses the task
      And no task is saved

  Rule: The choices of a message box stay on one line

    @ui
    Scenario: A narrow message box keeps its choices on one line
      Given Agon is to the right of the page
      When the message box offers an agent, a model, an effort and a runner
      Then all of them are on the line of the send button

    @ui
    Scenario: Choices that do not fit can be scrolled to
      Given the chosen model has a name wider than the message box
      When the user scrolls the choices sideways
      Then the user can open the runner choice

  Rule: A user chooses which runner does the work

    @ui
    Scenario: The message box offers the runners of the workspace
      Given the runners "office-pc" and "mac-mini" are paired
      When the user opens the runner choice of Agon's message box
      Then it offers "Any runner", "office-pc" and "mac-mini"

    @ui
    Scenario: The chosen runner goes with the message
      Given the user chose the runner "mac-mini" in Agon's message box
      When the user starts a new chat with Agon
      Then the chat runs on "mac-mini"

    @ui
    Scenario: An offline runner cannot be chosen
      Given the runner "office-pc" is online and the runner "mac-mini" is offline
      When the user opens the runner choice of Agon's message box
      Then the user cannot choose "mac-mini"

    @ui
    Scenario: A paused runner cannot be chosen
      Given the runner "office-pc" is online and the runner "mac-mini" is paused
      When the user opens the runner choice of Agon's message box
      Then the user cannot choose "mac-mini"

  Rule: Agents work only in the sandbox until the user turns it off

    @runner
    Scenario: A new computer keeps its agents in the sandbox
      Given the user never chose where agents work on "office-pc"
      When "office-pc" gets ready to run agents
      Then "office-pc" lets agents work only "In the sandbox"

    @runner
    Scenario: An older choice does not leave the sandbox off
      Given an older app let agents on "office-pc" work "On this computer"
      When "office-pc" gets ready to run agents
      Then "office-pc" lets agents work only "In the sandbox"

    @runner
    Scenario: The sandbox stays on without a clear yes
      Given the user never chose where agents work on "office-pc"
      When "office-pc" is asked to run agents "On this computer" without a clear yes
      Then the app refuses it because the sandbox stays on
      And "office-pc" lets agents work only "In the sandbox"

    @runner
    Scenario: No agent falls back to the computer without the sandbox
      Given the sandbox does not work on "office-pc"
      When "office-pc" gets ready to run agents
      Then no agent can work on "office-pc"
      And "office-pc" says that the sandbox does not work

    @runner
    Scenario: A task never runs less safely than its computer allows
      Given "office-pc" lets agents work only "In the sandbox"
      When it gets a task that asks for "On this computer"
      Then the agent of the task works "In the sandbox"

    @runner
    Scenario: Agon works in the sandbox even when agents may leave it
      Given agents on "office-pc" may work in the sandbox and without it
      When the user talks to Agon
      Then Agon itself works "In the sandbox"

    @ui
    Scenario: The app shows that the sandbox is on
      Given agents on this computer work only in the sandbox
      When the user opens the page of this computer
      Then the switch "Sandbox" is on

    @ui
    Scenario: The question mark tells how dangerous it is without the sandbox
      Given agents on this computer work only in the sandbox
      When the user opens the page of this computer
      And the user presses the question mark beside "Sandbox"
      Then the app says "Without the sandbox this is very, very dangerous"
      And the app says that agents can then read, change and send everything on this computer

    @ui
    Scenario: The sandbox stays on when the user does not confirm
      Given agents on this computer work only in the sandbox
      When the user opens the page of this computer
      And the user turns the switch "Sandbox" off
      And the user keeps the sandbox on
      Then agents on this computer still work only in the sandbox

    @ui
    Scenario: The user turns the sandbox off
      Given agents on this computer work only in the sandbox
      When the user opens the page of this computer
      And the user turns the switch "Sandbox" off
      And the user confirms the danger
      Then agents may work on this computer without the sandbox
      And the page warns that the sandbox is off

    @ui
    Scenario: The user can choose before the sandbox was ever set up
      Given the sandbox was never set up on this computer
      When the user opens the devices
      Then the user can set up the sandbox there
      And the switch "Sandbox" is on
      When the user turns the switch "Sandbox" off
      And the user confirms the danger
      Then agents may work on this computer without the sandbox

    @ui
    Scenario: The user turns the sandbox on again with one press
      Given the sandbox is off on this computer
      When the user opens the page of this computer
      And the user turns the switch "Sandbox" on
      Then agents on this computer still work only in the sandbox

    @ui
    Scenario: The user sets up the sandbox in the app
      Given the sandbox is not set up on this computer
      When the user opens the page of this computer
      And the user presses "Set up the sandbox"
      Then the sandbox is ready on this computer
