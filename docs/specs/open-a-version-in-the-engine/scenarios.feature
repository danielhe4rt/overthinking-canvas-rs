@ENG-01
Feature: Open a canvas version in the engine
    In order to read a canvas the same way everywhere
    As a Member
    I want one engine page for each version

    @S1 @RN-01
    Scenario: Open a version by number
        Given the canvas "2026-12-01-standup" has versions 1, 2 and 3
        When the member opens "/c/2026-12-01-standup/view?v=2"
        Then the page holds a canvas-payload with version 2 and latest 3
        And the page title is the meta title of version 2

    @S2 @RN-01
    Scenario: An unknown version is not found
        Given the canvas "2026-12-01-standup" has 1 version
        When the member opens "/c/2026-12-01-standup/view?v=9"
        Then the response is a 404

    @S3 @RN-02
    Scenario: A closing script tag stays in the payload
        Given the text of a block is "</script><script>alert(1)</script>"
        When the member opens the engine page
        Then the HTML does not contain "<script>alert(1)"
        And the payload text is "</script><script>alert(1)</script>"

    @S4 @RN-03
    Scenario: Only the viewer gets the embed payload
        When the member opens "/c/2026-12-01-standup/view?v=1&embed=1"
        Then the payload has embed true
        When the member opens "/c/2026-12-01-standup/view"
        Then the payload has embed false

    @S5 @RN-04
    Scenario: Boot waits for a slow image, but not forever
        Given the frame "evidence" has an image that takes 6 s to load
        When the engine page opens
        Then data-booted is "1" after about 4 s
        And the warnings say "1 image(s) took more than 4 s to load"

    @S6 @RN-05
    Scenario: The hash picks the first view
        Given the canvas has a frame with id "risks"
        When the member opens the engine page with "#risks"
        Then the camera is focused on the frame "risks"
        When the member opens the engine page with "#lista"
        Then the frames show in reading mode

    @S7 @RN-06 @RN-07
    Scenario: The check writes a report and keeps no state
        Given the canvas has 15 frames and the frames "hero" and "thursday" overlap
        When the system opens the engine page with "?check=1"
        Then data-report holds frames 15 and the overlap ["hero", "thursday"]
        And localStorage has no "canvas:2026-12-01-standup" entry

    @S8 @RN-08
    Scenario: A page without a payload explains itself
        Given the engine page has no canvas-payload element
        When the page loads
        Then it shows "The canvas did not open." with the reason
        And html has data-error set
