---
type: definition
kind: procedure
family: rl-algorithm
aliases: [Go-Explore]
summary: "An exploration algorithm for sparse- and deceptive-reward problems: archive promising states in cells, return to a selected one without exploring, explore from it, then robustify the best trajectories by imitation learning."
axis: algorithm
source: "[[ecoffet2019go]]"
locator: "Abstract and Section 2"
world-model: false
action-space: [discrete]
review: draft
---

**Go-Explore** is an exploration algorithm for hard-exploration problems, those with sparse or deceptive rewards, that is an explicit response to two failures the source hypothesizes as root causes of intrinsic-motivation algorithms' failures: detachment — an agent forgetting how to reach a previously visited promising state — and derailment — stochastic perturbations breaking the precise sequence of actions needed to return to one. The variant of the source works in two phases. In the exploration phase (Phase 1), the algorithm groups states into cells of a low-dimensional representation, archives in each cell a trajectory that reaches it together with the state of the environment there, and repeats: select a cell from the archive with probability proportional to a positive heuristic weight (never zero), return to its state without adding exploration — by replaying the stored sequence of actions or, when the simulator is deterministic, by saving and restoring its state — then explore from that state by taking random actions, and add newly encountered cells, and improved trajectories to existing cells, to the archive. No neural network is trained in this phase. In the robustification phase (Phase 2), a policy is trained by imitation learning on the best trajectories Phase 1 found, with stochasticity added, using the Backward Algorithm together with [[Proximal policy optimization]] (PPO), so the final policy is robust to the stochasticity of the test environment.

```quote
It exploits the following principles: (1) remember states that have previously been visited, (2) first return to a promising state (without exploration), then explore from it, and (3) solve simulated environments through exploiting any available means (including by introducing determinism), then robustify (create a policy that can reliably perform the solution) via imitation learning.
```

## Remarks

- The source writes Go-Explore as a family of algorithms around the same key idea and describes one canonical two-phase variant; other variants are discussed in Section 4 of the source (e.g. a goal-conditioned policy for the return, instead of deterministic simulator resets).
- The source's experiments run Phase 1 in a deterministic simulator with no stochasticity (the agent returns to a cell by replaying the stored sequence of actions, or by saving and restoring the emulator state); stochasticity is present only at test time (random no-ops and sticky actions) and, during robustification, in the environment Phase 2 trains in.
- The source's experiments are on the Atari games Montezuma's Revenge and Pitfall; robotics is discussed as a future application. The authors' note in the preprint recommends citing their updated paper, "First return, then explore" (Nature 590, 580–586, 2021), which this wiki has not opened.