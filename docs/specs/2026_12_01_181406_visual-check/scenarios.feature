@CNV-06
Feature: Check a version in a headless browser
    In order to never hand over a canvas with a broken layout
    As an Agent
    I want screenshots and a list of layout problems for a version

    @S1 @RN-01 @RN-02 @RN-04 @RN-05
    Scenario: A clean check passes and refreshes the thumbnails
        Given the team "studio" has the canvas "2026-12-01-clean" at version 1
        And the engine reports overview zoom 0.21 and the warning "owner \"ana\" does not exist in people"
        When the agent calls canvas_check with slug "2026-12-01-clean"
        Then Chromium opens "/t/studio/c/2026-12-01-clean/view?v=1&check=1" with a signature
        And the answer has ok true, no problems and that warning
        And the folder "storage/app/checks/1/2026-12-01-clean/v1" has "overview.png", "thumb.png" and "mobile.png"
        And the canvas thumbnails are "storage/app/thumbs/1/2026-12-01-clean.png" and "storage/app/thumbs/1/2026-12-01-clean.dark.png"

    @S2 @RN-03 @RN-04
    Scenario: Layout problems and a JavaScript error fail the check
        Given the engine reports overview zoom 0.05, aspect 3.1, frames "opening" and "thursday" on top of each other, an overflow in frame "risks" and the link label "blocks" under frame "message"
        And Chromium logs "Uncaught TypeError: x is undefined"
        When the agent checks the canvas
        Then the answer has ok false and 6 problems
        And the problems contain "overview zoom 0.05 below 0.12"
        And the problems contain "overall aspect ratio 3.1 outside 0.9 to 2.6"
        And the problems contain "overlapping frames: opening and thursday"

    @S3 @RN-03
    Scenario: An engine that does not boot
        Given the view page has no canvas payload
        When the agent checks the canvas
        Then the answer has ok false and report null
        And the problems contain "the engine did not write the report (data-report): the canvas did not finish opening"

    @S4 @RN-02
    Scenario: One screenshot per frame
        Given the canvas has the frames "opening", "thursday", "queue", "message", "risks" and "actions"
        When the agent calls canvas_check with frames true
        Then the answer lists 6 frame screenshots by frame id
        And "risks" is at "storage/app/checks/1/2026-12-01-frames/v1/frames/risks.png"

    @S5 @RN-03
    Scenario: Chromium cannot start
        Given Chromium is not installed at "/usr/bin/chromium"
        When the agent checks the canvas
        Then the answer is not a tool error
        And it has ok false with a problem that starts with "measurement: could not run Chromium (/usr/bin/chromium)"

    @S6 @RN-06
    Scenario: An unknown canvas or version is refused
        Given the canvas "2026-12-01-refused" has version 1 only
        When the agent checks "2026-12-01-nothing"
        Then the error is "the canvas \"2026-12-01-nothing\" does not exist. See canvas_list."
        When the agent checks "2026-12-01-refused" version 3
        Then the error is "v3 does not exist in 2026-12-01-refused (the latest is v1)"
        And no browser ran

    @S7 @RN-07
    Scenario: A remote agent gets the images
        Given an agent connects with a team token from another machine
        And the canvas has 15 frames
        When it calls canvas_check with frames true
        Then the answer holds the overview, the mobile view and 12 frame screenshots as images
        And the answer names them "overview", "mobile" and "frame <id>"

    @S8 @RN-05
    Scenario: Checking an older version keeps the thumbnail
        Given the canvas has versions 1 and 2, and its thumbnail shows version 2
        When the agent checks version 1
        Then the canvas thumbnail still shows version 2
