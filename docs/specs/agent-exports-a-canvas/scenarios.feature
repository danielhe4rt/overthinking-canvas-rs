@AST-04
Feature: Agent exports a canvas
    In order to hand a canvas over as a file or a link
    As an Agent
    I want to export a version through the MCP

    @S1 @RN-02 @RN-04
    Scenario: A local agent writes the latest version to a folder
        Given the canvas "2026-12-01-standup" has 1 version and the engine is built
        When the local agent calls canvas_export with slug "2026-12-01-standup" and write_to "/tmp/exports"
        Then the file "/tmp/exports/2026-12-01-standup-v1.html" exists with the engine inline
        And the result has that path and bytes greater than 0
        And nothing is sent to WaifuVault

    @S2 @RN-02
    Scenario: write_to names the file
        When the local agent calls canvas_export with slug "2026-12-01-standup", version 1 and write_to "/tmp/share/standup.html"
        Then the result path is "/tmp/share/standup.html"

    @S3 @RN-02 @RN-05
    Scenario: Export in a language the version has, and refuse one it lacks
        Given version 1 is in "pt" with a translation "en"
        When the local agent exports it with lang "en" and write_to "/tmp/exports"
        Then the result path ends with "2026-12-01-standup-v1-en.html"
        When the local agent exports it with lang "fr"
        Then the result is an error "lang \"fr\" is not in this version. It has: pt, en."

    @S4 @RN-01 @RN-03
    Scenario: A remote agent gets a signed link by default
        Given the agent calls the MCP with a team token for "studio" from another machine
        When the agent calls canvas_export with slug "2026-12-01-standup"
        Then the result url starts with "http://127.0.0.1:8090/t/studio/c/2026-12-01-standup/export?v=1&expires="
        And the url has a signature
        And the result has expires_in "1 hour"

    @S5 @RN-01
    Scenario: An unknown destination is refused
        When the local agent calls canvas_export with destination "s3"
        Then the result is an error "destination \"s3\" does not exist here. Use local, link or waifuvault."

    @S6 @RN-01
    Scenario: A remote agent cannot write to disk
        Given the agent calls the MCP with a team token from another machine
        When the agent calls canvas_export with destination "local"
        Then the result is an error "destination \"local\" does not exist here. Use link or waifuvault."

    @S7 @RN-06
    Scenario: No frontend build
        Given "public/build/manifest.json" does not exist
        When the local agent calls canvas_export with slug "2026-12-01-standup"
        Then the result is an error "Run `npm run build`."
        And no file is written
