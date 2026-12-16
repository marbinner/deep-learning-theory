---
type: paper
title: "First return, then explore"
authors: ["Adrien Ecoffet", "Joost Huizinga", "Joel Lehman", "Kenneth O. Stanley", "Jeff Clune"]
year: 2021
venue: "Nature 590, 580-586 (2021)"
arxiv: "2004.12919"
doi: "10.1038/s41586-020-03157-9"
summary: "The Nature version of Go-Explore: remember promising states, first return to one and then explore from it; it solves all heretofore unsolved Atari games and a sparse-reward pick-and-place robotics task in 99% of 200 runs."
review: draft
---

## What it shows

- Go-Explore as a family of algorithms that answers two hypothesized root causes of exploration failure — detachment, forgetting how to reach a previously visited promising state, and derailment, the exploratory mechanisms of the algorithm preventing it from returning to previously visited states — by explicitly remembering promising states, first returning to such states without exploring, and then exploring from them (Abstract, Section 1).
- On the eleven focus games — the hard-exploration games of the community or those whose state of the art was still below human performance — the final mean performance of Go-Explore is both superhuman and surpasses the state of the art in all eleven (except in Freeway, where both it and the state of the art reach the maximum score): on Montezuma's Revenge the mean score of the robustified policies is 1,731,645, exceeding the previous state of the art by a factor of 150 and the human world record of 1.2 million, and on Pitfall the mean score is 102,571 against a maximum of 112,000, where the paper reports previous algorithms were unable to score any points (Figure 2, Results).
- On a sparse-reward pick-and-place task in a simulated Fetch environment, a reward is given only when the object is put into a target shelf; ordinary [[Proximal policy optimization]] (PPO) with no exploration mechanism does not encounter a single reward after training in this environment for a billion frames, while Go-Explore solves the task in 99% of 200 runs, and a count-based intrinsic-motivation control with the same cell representation discovers no reward (Figure 4 and Evaluation).
- A policy-based variant that learns to return rather than restoring simulator states beats the state of the art and human performance on Montezuma's Revenge and Pitfall with mean rewards of 97,728 and 20,093 points (Figure 5), showing that the performance is not merely a result of the ability to leverage simulator restorability.

## Limits

The results are empirical; the paper proves no theorem. The Atari results depend on a cell representation built from easy-to-provide domain knowledge (room number, coordinates, level, keys) extracted by hand-written classifiers from pixels, and the exploration phase relies on a simulator whose state can be saved and restored. The robotics experiment is a single simulated environment with a binary success metric and 200 runs; the paper reports no measurement of how many attempts a curriculum of intermediate tasks would have needed, and the two-phase structure is presented as a design rather than a law.