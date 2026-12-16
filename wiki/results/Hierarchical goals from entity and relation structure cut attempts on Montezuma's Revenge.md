---
type: result
summary: "On the ATARI game Montezuma's Revenge, a two-phase h-DQN with entity goals starts gradually learning to reach the key and open the door, to around +400 reward per episode, where plain DQN scores 0 and Gorila DQN 4.16."
rigor: empirical
provenance: published
source: "[[kulkarni2016hierarchical]]"
locator: "NIPS 2016 version, Section 4.2, Figure 4"
assumes: ["[[Deep Q-network]]"]
unreported: [data, target, architecture, initialization, objective, regime]
about: ["[[Learning from a sparse success signal]]"]
review: draft
---

On the ATARI game Montezuma's Revenge — sparse, delayed rewards: the explorer picks up a key (+100) and opens the doors in the top right and top left corners of the room (+300), after a long sequence of actions — a two-level agent, a meta-controller that picks a goal from the state and a controller that takes actions until the goal is reached, both [[Deep Q-network]]s, with the goals parameterized by entity candidates from a custom pipeline, was trained in two phases: first the controller on actions with the meta-controller's exploration parameter set to 1, then both jointly. In joint training the model starts gradually learning to reach the key and open the door, to a reward of around +400 per episode, learning the simpler goals such as the right door or the middle ladder first and the key and the bottom ladders later (arXiv v2). The baselines the paper reports on the same game are a plain DQN, which scores 0, and Gorila DQN, the best performing system it reports, which manages only 4.16 on average (both versions); the published NIPS 2016 text adds that asynchronous actor-critic methods reach a non-zero score but require 100s of millions of training frames, and the arXiv text adds that existing deep RL approaches fail to learn in this environment since the agent rarely reaches a state with non-zero reward.

```quote
Existing deep RL approaches fail to learn in this environment since the agent rarely reaches a state with non-zero reward. For instance, the basic DQN [28] achieves a score of 0 while even the best performing system, Gorila DQN [30], manages only 4.16 on average. [...] We follow a two phase training procedure – (1) In the first phase, we set the exploration parameter $\epsilon_{2}$ of the meta-controller to 1 and train the controller on actions. [...] (2) In the second phase, we jointly train the controller and meta-controller. [...] Figure 6(a) shows reward progress from the joint training phase from which it is evident that the model starts gradually learning to both reach the key and open the door to get a reward of around +400 per episode. [...] As training proceeds, we observe that the agent first learns to perform the simpler goals (such as reaching the right door or the middle ladder) and then slowly starts learning the ‘harder’ goals such as the key and the bottom ladders, which provide a path to higher rewards.
```

## Method

The controller is pre-trained for about 2.3 million steps with the meta-controller's exploration parameter set to 1, then controller and meta-controller are trained jointly for about 2 million more steps, the joint training learning to consistently get high rewards after those additional 2 million steps (arXiv v2, Section 4.2, Figure 6; the quote above is copied from the arXiv text, which the note's `arxiv` identifier resolves to; the corresponding figure of the published NIPS 2016 version is Figure 4, and its caption carries no step counts — the 2.3 million and the 2 million are the arXiv figure's numbers). The internal critic is defined over entity-relation-entity triples and computes binary rewards from the relative positions of the agent and the goal; in the published version the agent learns to choose the second entity, and is deemed to have completed a goal — and only then receives the reward — when the agent entity reaches another entity such as the door. The paper reports no theory; the paper does not say how many runs the joint-training curves average, and it does not count the runs.

## Remarks

- The paper describes the game it tests as the ATARI game Montezuma's Revenge, not a variant of it, and lists as missing to scale up to solve the entire game: automatic discovery of objects from videos to aid the goal parameterization considered, a flexible short-term memory, and the ability to intermittently terminate ongoing options (Section 4.2).
- The goals are read on this page as intermediate tasks: they are simpler goals the agent can reach and be rewarded for, learned by the agent's own meta-controller rather than designed by a hand-written schedule, and the order in which they are learned — simpler goals first, the key and bottom ladders later — is what the source reads as the agent building a path to the higher rewards. The paper itself does not use the language of a curriculum or of an intermediate task.
- The comparison is against the baselines the paper reports on the same game — a plain DQN, Gorila DQN, and asynchronous actor-critic methods, which the published version says need 100s of millions of training frames for a non-zero score; the paper reports no comparison against count-based or curiosity bonuses, and reports no attempt or episode count relative to a baseline.