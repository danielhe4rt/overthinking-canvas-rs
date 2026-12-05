@ENG-09
Feature: Navigate the canvas
    In order to find my way on a large canvas
    As a Member
    I want to pan, zoom, jump and follow the tour

    @S1 @RN-01
    Scenario: Zoom stays inside its limits
        Given the canvas is at 200%
        When the member presses "+" three times
        Then the zoom label shows "250%"
        When the member zooms out with Ctrl+wheel many times
        Then the zoom label shows "5%"

    @S2 @RN-02
    Scenario: Overview and focus
        Given the camera is on the frame "risks" at 140%
        When the member presses F
        Then all 15 frames fit on the screen
        When the member double-clicks the frame "actions"
        Then the camera fits the frame "actions"

    @S3 @RN-03 @RN-04
    Scenario: Jump with the index and the minimap
        Given a screen 1600 px wide
        Then the index is open and lists "01 Hero" first
        When the member clicks "11 Risks" in the index
        Then the camera flies to the frame "risks"
        And the red box on the minimap moves over "risks"
        When the member clicks the top left corner of the minimap
        Then the camera centers on that spot

    @S4 @RN-05
    Scenario: Present the tour
        Given the document tour is "hero", "actions", "risks" with label "Open risks" on "risks"
        When the member presses T
        Then the tour bar shows "1 of 3"
        When the member presses the right arrow twice
        Then the tour bar shows "Open risks" and "3 of 3"
        When the member presses Space
        Then the tour bar shows "1 of 3"
        When the member presses Esc
        Then the tour bar hides

    @S5 @RN-05
    Scenario: A tour stop to a missing frame
        Given the document tour has a stop for frame "ghost"
        When the canvas boots
        Then the tour skips "ghost"
        And the warnings include 'tour: frame "ghost" does not exist'

    @S6 @RN-06
    Scenario: Reading mode on a phone
        Given a screen 390 px wide and no saved mode for the canvas
        When the member opens the canvas
        Then the frames show in one column in tour order
        And the index is closed
        When the member switches to canvas mode and opens the canvas again
        Then it opens in canvas mode

    @S7 @RN-07
    Scenario: Move a frame and reset it
        Given the member drags the header of the frame "notes" 300 px to the right
        When the member reloads the page
        Then the frame "notes" is still 300 px to the right
        When the member clicks Reset layout
        Then every frame is back in place and the toast says "Original layout restored"
