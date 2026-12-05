@ENG-06
Feature: Diagram layout for flow and entities
    In order to read diagrams that never overlap
    As an Agent
    I want to give only the graph and let the engine place it

    @S1 @RN-01 @RN-02
    Scenario: A flow is laid out without coordinates
        Given a flow in frame "deploy" with nodes "push", "build", "test", "ship" and edges push to build to test to ship
        And the edge test to ship has the label "all green"
        When the canvas renders
        Then the four nodes show left to right without overlap
        And the label "all green" sits on its edge and is not cut

    @S2 @RN-01
    Scenario: A tall chain goes top to bottom
        Given the same flow with direction "TB"
        When the canvas renders
        Then "push" is above "build" and "build" is above "test"

    @S3 @RN-03
    Scenario: Groups become lanes
        Given the nodes "push" and "build" are in group "ci" with label "CI"
        And the group "prod" has no nodes
        When the canvas renders
        Then a lane labeled "CI" surrounds "push" and "build"
        And no lane is drawn for "prod"

    @S4 @RN-04
    Scenario: A relation leaves from its column
        Given the tables "teams" and "canvases"
        And a relation from "teams" column "id" to "canvases" column "team_id" with kind "1:N" and label "owns"
        When the canvas renders
        Then the line starts at the row "id" and ends at the row "team_id"
        And its label is "1:N · owns"

    @S5 @RN-05
    Scenario: Broken links warn but do not break the diagram
        Given a flow in frame "deploy" with two nodes "push", an edge "push" to "ghost" and a node in group "nope"
        When the canvas renders
        Then the warnings include 'flow in "deploy": node id "push" repeats'
        And the warnings include 'flow in "deploy": edge push -> ghost names a node that does not exist'
        And the warnings include 'flow in "deploy": group "nope" does not exist'
        And the other nodes still draw

    @S6 @RN-06
    Scenario: A diagram too wide for its frame warns
        Given a flow of 12 nodes in a row in a frame 900 px wide
        When the canvas renders
        Then a warning says the flow shrinks to a percent below 70 in the frame
        And it says "widen the frame or change direction"

    @S7 @RN-07
    Scenario: Ask on a column
        Given the click mode is Ask
        When the member clicks the column "team_id" of the table at "/frames/7/body/0/tables/1"
        Then the engine sends ask with anchor "/frames/7/body/0/tables/1/columns/2"
