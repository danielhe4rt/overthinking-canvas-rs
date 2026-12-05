@ENG-07
Feature: Charts
    In order to see trends and goals in a report
    As a Member
    I want real charts drawn from the document

    @S1 @RN-01 @RN-02 @RN-04 @RN-06
    Scenario: A line chart with a goal
        Given a chart of type "line" with categories Mon to Sun, two series, y_format "{v} ms" and an annotation y 800 "goal"
        When the canvas boots
        Then an SVG chart is drawn before data-booted
        And the y axis labels end in " ms"
        And a line labeled "goal" crosses y 800
        And the chart has no toolbar and no animation

    @S2 @RN-01
    Scenario: Sharp at zoom
        Given the canvas has a chart
        When the member zooms to 250%
        Then the chart is still an SVG

    @S3 @RN-03
    Scenario: Series without color take the palette in order
        Given a bar chart with three series and no colors
        When the canvas renders in light
        Then the series are blue "#3567d6", orange "#e57a1f" and teal "#109a8a"

    @S4 @RN-02 @RN-04
    Scenario: A donut uses the categories as labels
        Given a chart of type "donut" with categories "API", "Web", "Jobs" and one series 50, 30, 20
        And an annotation y 40
        When the canvas renders
        Then the slices are labeled "API", "Web" and "Jobs"
        And no annotation line is drawn
        And a radialBar of 72 without y_format shows "72%"

    @S5 @RN-05
    Scenario: apex overrides the engine
        Given a line chart with apex {"stroke": {"curve": "stepline"}}
        When the canvas renders
        Then the line is drawn in steps
        And the toolbar is still hidden

    @S6 @RN-06
    Scenario: A broken chart does not block the canvas
        Given a chart titled "Errors" whose options make ApexCharts throw "bad series"
        When the canvas boots
        Then the block shows "The chart did not render."
        And the warnings include 'chart "Errors" did not render: bad series'
        And data-booted is "1"

    @S7 @RN-07
    Scenario: A short series warns
        Given categories with 7 days and a series "p95" with 6 values
        When the canvas renders
        Then the warnings include 'chart: series "p95" has 6 values and categories has 7'

    @S8 @RN-08
    Scenario: The chart follows the theme
        Given a line chart in light
        When the member switches to dark
        Then the chart is drawn again with the dark palette and dark axis text
