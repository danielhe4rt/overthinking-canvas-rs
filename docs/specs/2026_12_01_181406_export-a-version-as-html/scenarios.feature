@AST-03
Feature: Export a version as one HTML file
    In order to send a canvas to someone who does not run the daemon
    As a Member
    I want to download any version as one self-contained HTML file

    @S1 @RN-01 @RN-02
    Scenario: Download an older version
        Given the canvas "2026-12-01-standup" has version 1 titled "Stand-up 01/12"
        And version 2 is titled "Stand-up revised"
        And the engine is built
        When the member opens "Export" and clicks "Download HTML (v1)"
        Then the browser saves "2026-12-01-standup-v1.html"
        And the HTML has the engine script and style inline and no "/build/assets/" path
        And its payload has version 1, latest 1, embed false and badges {}
        And its payload has the title "Stand-up 01/12"

    @S2 @RN-03
    Scenario: A lab without export_history keeps its history out
        Given the canvas has the agent lab "booking-agent" with 2 entries and no export_history
        When the member exports the latest version
        Then the payload has no labs

    @S3 @RN-03
    Scenario: A lab with export_history carries its history
        Given the agent lab "booking-agent" has export_history true and 2 entries
        When the member exports the latest version
        Then the payload labs has "booking-agent" with 2 entries

    @S4 @RN-04
    Scenario: Export in another language
        Given the latest version is in "pt" with a translation "en"
        When the member opens "/t/studio/c/2026-12-01-standup/export?lang=en"
        Then the payload has lang "en"
        When the member opens "/t/studio/c/2026-12-01-standup/export?lang=english"
        Then the payload has no lang

    @S5 @RN-05
    Scenario: No frontend build
        Given "public/build/manifest.json" does not exist
        When the member opens "/t/studio/c/2026-12-01-standup/export"
        Then the response is 503 and says "Run `npm run build`."

    @S6 @RN-06
    Scenario: Who gets a 404
        When the member opens "/t/studio/c/2026-12-01-standup/export?v=9"
        Then the response is 404
        When a member of the team "acme" opens "/t/studio/c/2026-12-01-standup/export"
        Then the response is 404

    @S7 @RN-06
    Scenario: A visitor needs a signed link
        Given a signed link to "/t/studio/c/2026-12-01-standup/export?v=1" that expires in 1 hour
        When a visitor opens the signed link
        Then the response is the HTML of version 1
        When the visitor changes v=1 to v=2 in the link
        Then the visitor goes to "/login"
