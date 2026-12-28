Feature: Agon on the desktop

  Rule: Agon controls the computer only while the user allows it

    @ui
    Scenario: Controlling the computer is off until the user turns it on
      Given the app was just installed
      When the user opens Settings
      Then "Agon controls this computer" is off
      And no round Agon button is on the screen

    @ui
    Scenario Outline: While it is off Agon can do nothing on the computer
      Given "Agon controls this computer" is off
      When Agon tries to <action>
      Then the app refuses it
      And nothing on the computer changed

      Examples:
        | action                       |
        | open Chrome                  |
        | click in another app         |
        | type in another app          |
        | take a picture of the screen |

    @ui
    Scenario: Turning it off stops Agon at once
      Given Agon is typing in Chrome
      When the user turns "Agon controls this computer" off
      Then Agon types nothing more
      And Agon gets no more pictures of the screen

    @ui
    Scenario: No agent can turn it on
      Given "Agon controls this computer" is off
      When Agon or the agent of a task tries to turn it on
      Then the app refuses it
      And it is still off

    @ui
    Scenario: The choice holds for this computer only
      Given the user turned it on on "laptop"
      When the user opens Settings on "desktop"
      Then "Agon controls this computer" is off on "desktop"

  Rule: The user reaches Agon from on top of every other app

    @ui
    Scenario Outline: A round button stays on top of every app
      Given the app runs on a computer with "<system>"
      And "Agon controls this computer" is on
      And the user works in another app
      Then a round Agon button is in the top right corner of the screen
      And it is on top of the other app

      Examples:
        | system |
        | macOS  |
        | Linux  |

    @ui
    Scenario Outline: The round button has the colors of the app
      Given the user works in another app
      When the app turns "<appearance>"
      Then the round Agon button turns "<appearance>" too

      Examples:
        | appearance |
        | Light      |
        | Dark       |

    @ui
    Scenario: Clicking the round button opens a chat
      Given the user works in Chrome
      When the user clicks the round Agon button
      Then a popup chat with Agon opens on top of Chrome
      And the user can write to Agon in it

    @ui
    Scenario: The popup chat closes and the round button stays
      Given the popup chat with Agon is open
      When the user closes the popup chat
      Then no popup chat is on the screen
      And a round Agon button is in the top right corner of the screen

    @ui
    Scenario: A started message with its files waits in the closed popup chat
      Given the user typed "Fix this" and added "login.png" in the popup chat
      When the user closes the popup chat
      And the user opens the popup chat again
      Then its message box still holds "Fix this" and "login.png"

    @ui
    Scenario Outline: Other systems have no round button
      Given the app runs on a device with "<system>"
      Then no round Agon button is on the screen

      Examples:
        | system  |
        | Windows |
        | Android |
        | iOS     |

  Rule: Agon uses the computer as its user would

    @ui
    Scenario: Agon opens an app and uses it
      When the user tells Agon "open Chrome and search for flights"
      Then Agon opens Chrome
      And Agon clicks and types in Chrome until the search is done

    @ui
    Scenario Outline: Agon clicks and types in any app
      Given "<application>" is on the screen
      When the user tells Agon to write "hello" in "<application>"
      Then Agon clicks into "<application>"
      And "<application>" shows "hello"

      Examples:
        | application |
        | Chrome      |
        | Notes       |
        | Terminal    |

    @ui
    Scenario: The cursor of Agon differs from the user's
      When Agon moves to a button in Chrome
      Then the screen shows Agon's own cursor at that button
      And Agon's cursor looks different from the user's cursor

    @ui
    Scenario: The popup chat names what Agon touches
      Given the user works in Chrome
      When Agon clicks "Flights" in Chrome
      Then the popup chat shows "Clicking “Flights” in Chrome" until it is done

    @ui
    Scenario: The agent of the app does the work
      Given the user chose "Codex" in Agon's message box
      When the user tells Agon "open Chrome" in the popup chat
      Then "Codex" does the work

  Rule: The user decides about every sensitive step on the computer

    @ui
    Scenario Outline: Agon asks before a sensitive step
      When Agon is about to <step>
      Then the popup chat shows what Agon wants to do
      And it offers "Approve" and "Deny"
      And Agon waits until the user decides

      Examples:
        | step                         |
        | pay for something            |
        | send a message to somebody   |
        | delete a file                |
        | log in to an account         |
        | change a setting of the computer |

    @ui
    Scenario Outline: An approved step happens in the app of the question
      Given Agon waits to send an email with the <input>
      When the user approves it
      Then the popup chat is out of the way
      And the email is sent once

      Examples:
        | input    |
        | mouse    |
        | keyboard |

    @ui
    Scenario: An approved step never goes to another app
      Given Agon waits to send an email with the keyboard
      And the app with the email does not come back to the front
      When the user approves it
      Then the email is not sent
      And Agon is told that the app did not come back

    @ui
    Scenario: A denied step does not happen
      Given Agon waits to send an email
      When the user denies it
      Then the email is not sent
      And Agon is told that the user denied it

    @ui
    Scenario: No setting turns these questions off
      Given the workspace "acme" is set to never ask
      When Agon is about to pay for something
      Then Agon still asks the user first

  Rule: While the private button is on, Agon neither sees nor touches anything

    @ui
    Scenario: The user types a password in private
      Given Agon works in Chrome
      When the user turns the private button on
      And the user types a password
      Then Agon gets no picture and no text of the screen
      And Agon can neither click nor type

    @ui
    Scenario: Agon cannot turn the private button off
      Given the private button is on
      When Agon tries to turn it off or to take a screenshot
      Then the app refuses it
      And the private button is still on

    @ui
    Scenario: Agon goes on when the user turns the private button off
      Given the private button is on while Agon waits
      When the user turns it off
      Then Agon sees the screen again and goes on

    @ui
    Scenario Outline: Private turns on by itself at a sensitive field
      Given Agon works in Chrome
      When the user is in a field for <secret>
      Then Agon gets no picture and no text of the screen

      Examples:
        | secret         |
        | a password     |
        | a payment card |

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

  Rule: The user can talk to Agon

    @ui
    Scenario: Agon does what the user says aloud
      Given the popup chat with Agon is open
      When the user says "open Chrome" into the microphone
      Then the chat shows "open Chrome" as the user's message
      And Agon opens Chrome

    @ui
    Scenario: The voice of the user stays on this computer
      When the user says "open Chrome" into the microphone
      Then this computer turns the voice into text by itself
      And no recording is sent or kept

  Rule: The popup and the full app show the same chat with Agon

    @ui
    Scenario: The full app shows the whole history of the popup chat
      Given the user wrote "open Chrome" to Agon in the popup chat
      When the user opens the full app
      Then its chat with Agon shows "open Chrome" and every older message

    @ui
    Scenario: The popup chat shows what was written in the full app
      Given the user wrote "what is running?" to Agon in the full app
      When the user clicks the round Agon button
      Then the popup chat shows "what is running?" and Agon's answer

    @ui
    Scenario: Both show a new message at once
      Given the popup chat and the full app are both open
      When the user writes "open Chrome" in the popup chat
      Then the full app shows "open Chrome" too
