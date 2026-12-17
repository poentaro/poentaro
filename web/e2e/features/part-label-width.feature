Feature: Part label width

  Scenario: Joined Chinese labels end before the bar line once fonts load
    Given a score with joined Chinese part labels is loaded
    Then the part label "女高 女低" ends before the first bar line
