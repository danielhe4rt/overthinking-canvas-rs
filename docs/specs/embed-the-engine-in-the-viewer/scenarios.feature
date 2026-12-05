@ENG-02
Feature: Embed the engine in the viewer
    In order to see questions on the items they are about
    As a Member
    I want the canvas and the panel to talk to each other

    @S1 @RN-01 @RN-03
    Scenario: The page sends the badges after the engine is ready
        Given the item "/frames/5/body/0/items/0" has 2 questions that show in version 1
        When the member opens "/c/2026-12-01-standup" on version 1
        Then the engine sends ready with slug "2026-12-01-standup" and version 1
        And the page sends badges {"/frames/5/body/0/items/0": 2}
        And the item shows a badge "2"

    @S2 @RN-01
    Scenario: A standalone page has no bridge
        When the member opens "/c/2026-12-01-standup/view" without embed
        Then the engine sends no ready message

    @S3 @RN-02
    Scenario: A message from another origin is dropped
        Given the engine is embedded in the viewer at "http://localhost:8090"
        When a window at "http://other.test" posts {"source": "oc-host", "type": "focus", "anchor": "/frames/2"}
        Then the camera does not move

    @S4 @RN-04
    Scenario: Badges add up on the closest rendered element
        Given the page sends badges {"/frames/3/body/1/items/0": 150, "/frames/3/body/1/items/0/sub": 1, "meta": 4}
        And "/frames/3/body/1/items/0/sub" has no element of its own
        Then the item "/frames/3/body/1/items/0" shows a badge "99+"
        And no badge shows for "meta"

    @S5 @RN-05
    Scenario: A badge opens the questions of its item
        Given the item "/frames/2/body/1/items/0" shows a badge "1"
        When the member clicks the badge
        Then the engine sends open with anchor "/frames/2/body/1/items/0"
        And the Questions tab lists only the questions of that anchor

    @S6 @RN-06
    Scenario: A question flies to its item
        Given the canvas is zoomed out to 20%
        When the member clicks a question on "/frames/11/body/0/items/2" in the panel
        Then the page sends focus with that anchor
        And the camera flies to the frame "risks" and the item flashes

    @S7 @RN-06
    Scenario: A focus before boot waits for the boot
        Given the viewer opens with a question in the address
        When the page sends focus before data-booted is set
        Then the engine flies to the item right after boot

    @S8 @RN-07
    Scenario: A timestamp opens the transcript
        Given the version has a transcript block at "00:06:50"
        When the page sends transcript with ts "00:06:50"
        Then the transcript drawer opens on the block "00:06:50"
