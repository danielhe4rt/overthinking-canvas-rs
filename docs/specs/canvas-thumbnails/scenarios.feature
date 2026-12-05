@CNV-07
Feature: Show a thumbnail of each canvas
    In order to spot the right canvas at a glance
    As a Member
    I want each card to show a picture of the latest version

    @S1 @RN-01 @RN-03
    Scenario: A publish takes the thumbnails in the background
        Given the daemon runs as a server
        When the agent publishes version 2 of "2026-12-05-standup" in the team "studio"
        Then the answer comes back before the thumbnails are taken
        And soon the canvas has "storage/app/thumbs/1/2026-12-05-standup.png" and "storage/app/thumbs/1/2026-12-05-standup.dark.png"

    @S2 @RN-02
    Scenario: A publish outside the server takes no thumbnail
        Given the app runs as a test, not as a server
        When the agent publishes "2026-12-05-standup"
        Then no browser runs
        And the canvas has no thumbnail

    @S3 @RN-04
    Scenario: The dark theme gets the dark thumbnail only when it exists
        Given the canvas "2026-12-05-standup" has a light thumbnail and no dark one
        Then the card has thumb_dark_url null
        And "/t/studio/c/2026-12-05-standup/thumb.png?theme=dark" answers 404
        When the dark thumbnail is stored
        Then the card has thumb_dark_url "/t/studio/c/2026-12-05-standup/thumb.png?v=1&theme=dark"
        And that URL answers a PNG

    @S4 @RN-04
    Scenario: A canvas without a thumbnail shows a sketch
        Given the canvas "2026-12-05-standup" has 6 frames and no thumbnail
        When a member opens the list
        Then the card has thumb_url null
        And the card draws a sketch of 6 frames on dotted paper

    @S5 @RN-05
    Scenario: The URL follows the current version
        Given the canvas "2026-12-05-standup" is at version 3 with a thumbnail
        When a member opens the list
        Then the card has thumb_url "/t/studio/c/2026-12-05-standup/thumb.png?v=3"

    @S6 @RN-06
    Scenario: The command takes every thumbnail again
        Given the team has the canvases "2026-12-01-standup" and "2026-12-05-kickoff"
        And the server is running
        When I run "canvases:thumbnails"
        Then it prints "2026-12-01-standup" and "2026-12-05-kickoff"
        And it exits with code 0
        When Chromium fails for one canvas
        Then it prints the error and exits with code 1

    @S7 @RN-03 @RN-07
    Scenario: Only the thumbnails folder is served
        Given the canvas thumb_path is "storage/app/thumbs/../secret.png"
        When a member requests "/t/studio/c/2026-12-05-standup/thumb.png"
        Then the answer is 404
        And "/t/studio/c/..%2F..%2F.env/thumb.png" answers 404

    @S8 @RN-01
    Scenario: A version added from the viewer also refreshes the thumbnail
        Given the daemon runs as a server
        And the canvas "2026-12-05-standup" is at version 1 with a thumbnail
        When a member adds an image from the viewer, which publishes version 2
        Then soon the thumbnails show version 2
