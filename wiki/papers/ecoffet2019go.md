---
type: paper
title: "Go-Explore: a New Approach for Hard-Exploration Problems"
authors: ["Adrien Ecoffet", "Joost Huizinga", "Joel Lehman", "Kenneth O. Stanley", "Jeff Clune"]
year: 2019
venue: "arXiv preprint"
arxiv: "1901.10995"
summary: "Introduces Go-Explore, an exploration algorithm for sparse- and deceptive-reward problems that archives promising states, returns to them without exploring, explores from them, then robustifies the best trajectories by imitation learning."
review: draft
---

## What it shows

- Go-Explore is a family of algorithms that answers detachment and derailment, two root causes the source hypothesizes for why intrinsic-motivation algorithms fail on hard-exploration problems: detachment, that an agent driven by intrinsic reward forgets how to return to a frontier of high intrinsic reward it had discovered, and derailment, that stochastic perturbations break the precise sequence of actions needed to return to a discovered state. It does so by (1) remembering states that have previously been visited, (2) first returning to a promising state (without exploration), then exploring from it, and (3) solving simulated environments by exploiting any available means, including by introducing determinism, and then robustifying (creating a policy that can reliably perform the solution) via imitation learning.
- The variant presented works in two phases. In the exploration phase (Phase 1), states are grouped into cells of a low-dimensional representation; the agent archives a trajectory to each interesting cell, selects a cell probabilistically by heuristic weights, returns to its state by restoring simulator state, and explores from it with random actions, adding new cells to the archive.
- In the robustification phase (Phase 2), a policy is trained by imitation learning on the best trajectories Phase 1 found, with stochasticity added, so the final policy handles the stochasticity of the test environment. The paper uses PPO for this phase.
- Experiments: on the hard-exploration Atari games, Go-Explore reaches a mean of 43,763 on Montezuma's Revenge without domain knowledge (666,474 with domain knowledge, best run over 18 million, solving 1,441 levels), and a mean of 59,494 on Pitfall with domain knowledge, the first algorithm to score above zero there in a stochastic test environment without a human demonstration; robotics is discussed as a future application, not tested.

## Limits

- The exploration phase in the paper relies on a deterministic training simulator (the return is by replayed actions or by saving and restoring the emulator state), so the trajectories it finds are not robust to test-time stochasticity; in this paper only Phase 2 produces a robust policy, though the source notes that Phase 2 is in principle not necessary if Phase 1 itself produces a policy that handles stochastic environments.
- The cell representation and the selection heuristics are problem-specific; in Montezuma's Revenge the best results combine domain knowledge (x, y, room, level, keys) with the algorithm.
- The paper reports empirical results; it proves no theorem.
- The authors later published an updated version, "First return, then explore", Nature 590, 580–586 (2021), which this preprint's authors' note says to cite instead; that version was not opened for this wiki.