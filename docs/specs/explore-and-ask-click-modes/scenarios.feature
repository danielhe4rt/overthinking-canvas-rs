@ENG-03
Feature: Explore and Ask click modes
    In order to read more or ask without mixing the two
    As a Member
    I want a click on an item to do what the mode says

    @S1 @RN-01 @RN-02
    Scenario: Explore is the default and opens a detail
        Given the member never chose a click mode
        And the item "/frames/4/body/0/nodes/6" has a detail with title "Why push first" and two paragraphs
        When the member opens the canvas in the viewer
        Then Explore is pressed and the item has a blue dot
        When the member clicks the item
        Then the engine sends detail with anchor "/frames/4/body/0/nodes/6" and title "Why push first"
        And the page shows the Details tab with two paragraphs

    @S2 @RN-02 @RN-05
    Scenario: An item without a detail is quiet in Explore
        Given the click mode is Explore
        And the item "/frames/2/body/1/items/3" and its parents have no detail
        When the member hovers the item
        Then the pill says "ask"
        When the member clicks the item
        Then the engine sends nothing

    @S3 @RN-01 @RN-03
    Scenario: Ask mode is kept for the next canvas
        Given the member clicks Ask in the mode bar
        When the member opens the canvas "2026-12-02-kickoff"
        Then Ask is pressed
        When the member clicks the action "SCO-112" at "/frames/5/body/0/items/2"
        Then the engine sends ask with anchor "/frames/5/body/0/items/2" and frame id "actions"

    @S4 @RN-04
    Scenario: Alt+click asks in Explore
        Given the click mode is Explore
        And the item "/frames/4/body/0/nodes/6" has a detail
        When the member Alt+clicks the item
        Then the engine sends ask with anchor "/frames/4/body/0/nodes/6"
        And the engine sends no detail

    @S5 @RN-05
    Scenario: Press and hold asks on a phone
        Given the member uses a touch screen in Ask mode
        When the member holds a finger on the timeline row "/frames/3/body/0/events/4" for 450 ms
        Then the pill "ask" shows on the row
        When the member taps the pill
        Then the engine sends ask with anchor "/frames/3/body/0/events/4"

    @S6 @RN-06
    Scenario: Dragging and checkboxes do not ask
        Given the click mode is Ask
        When the member drags the paper 40 px and releases it on an item
        Then the engine sends nothing
        When the member ticks the checkbox of an action
        Then the action is done and the engine sends nothing

    @S7 @RN-07
    Scenario: A detail without a title takes the item label
        Given the item "/frames/6/body/0/items/1" has the label "Retry queue" and a detail with only a body
        When the member opens its detail
        Then the detail title is "Retry queue"

    @S8 @RN-08
    Scenario: Point at an item for the page
        Given the page sends pick
        When the member hovers the frame "risks"
        Then the outline is green and the pill says "point here"
        When the member clicks the frame "risks"
        Then the engine sends picked with anchor "/frames/11" and frame id "risks"
        When the page sends pick again and the member presses Esc
        Then the engine sends pick-cancel
