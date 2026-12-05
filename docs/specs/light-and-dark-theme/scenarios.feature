@ENG-05
Feature: Light and dark theme
    In order to read a canvas by day and by night
    As a Member
    I want the canvas to follow my theme and keep its colors readable

    @S1 @RN-01 @RN-02
    Scenario: Follow the system until the reader chooses
        Given the system prefers dark and oc.theme is not set
        When the member opens a canvas
        Then html has data-theme "dark" before the first paint
        And the theme-color meta is "#130d1f"

    @S2 @RN-02 @RN-03
    Scenario: A saved choice wins, and system forgets it
        Given the system prefers dark
        When the member chooses light
        Then data-theme is "light" and oc.theme is "light"
        When the member chooses system
        Then data-theme is "dark" and oc.theme is removed

    @S3 @RN-02
    Scenario: A check has a fixed theme
        Given the reader saved oc.theme "dark"
        When the system opens the engine with "?check=1#thumb"
        Then data-theme is "light"
        When the system opens the engine with "?check=1#thumb&dark"
        Then data-theme is "dark"

    @S4 @RN-03
    Scenario: Blocked storage still switches
        Given localStorage throws on every call
        When the member chooses dark
        Then data-theme is "dark" for this visit

    @S5 @RN-04 @RN-05 @RN-08
    Scenario: The viewer and the iframe switch together
        Given the member is on "/c/2026-12-01-standup" in light with a chart in frame "latency"
        And the engine shows no theme button
        When the member chooses dark in the app
        Then the iframe gets data-theme "dark"
        And the chart and the minimap are drawn again in dark colors
        And the camera stays where it was

    @S6 @RN-06
    Scenario: Document colors stay readable on dark paper
        Given a frame band with color "navy" and a sticky with color "#14335a"
        When the theme is dark
        Then the band uses "#8e9bff"
        And the sticky color is lifted to a lightness of 0.68
        And a color "tomato" stays "tomato"

    @S7 @RN-07
    Scenario: The app and the engine agree on every shade
        Given the twelve palette colors and "#000", "#14335a", "#ffe0b3" and "#7C5CFF"
        When the tests compare darkShade and readable
        Then each color gives the same shade in both

    @S8 @RN-08
    Scenario: A standalone page has its own theme button
        Given the member opens "/c/2026-12-01-standup/view" without embed in light
        Then the button "Dark theme" shows
        When the member clicks it
        Then data-theme is "dark" and the button says "Light theme"
