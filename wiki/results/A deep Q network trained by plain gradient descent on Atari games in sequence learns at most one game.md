---
type: result
summary: A deep Q network trained by plain gradient descent on ten Atari 2600 games in sequence never learns to play more than one game, while the same agent with elastic weight consolidation learns several.
rigor: empirical
provenance: published
source: "[[kirkpatrick2017overcoming]]"
locator: "Section 2.2, Figure 3"
about: ["[[Catastrophic forgetting]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
review: draft
---

[[kirkpatrick2017overcoming]] tested whether elastic weight consolidation could support continual learning in the reinforcement learning domain, with a deep Q network on sets of ten Atari 2600 games chosen at random from those that a standalone deep Q network plays at human level or above. The games were presented in a randomized order, with returns to the same games, and the agent's score on each game was measured at regular intervals without training on it. The performance is the total human-normalized score across all ten games, averaged across random seeds and across the choice of games, clipped at 1 per game, so that it runs from 0, for an agent as good as a random agent, to 10. Relying on plain gradient descent methods, the agent never learns to play more than one game, and the harm inflicted by forgetting the old games means that the total human-normalized score remains below one. With elastic weight consolidation the agents do learn to play multiple games. Being given the true task labels instead of the learned task recognition improved the score only modestly.

```quote
If we rely on plain gradient descent methods as in (Mnih et al., 2015), the agent never learns to play more than one game and the harm inflicted by forgetting the old games means that the total human-normalized score remains below one. By using EWC, however, the agents do indeed learn to play multiple games.
```

## Method

Each experiment is a sequence of ten Atari 2600 games chosen randomly from a pool of 19 games that a standalone deep Q network plays at human level in $50 \times 10^6$ frames (Appendix 4.2 of the source). The agent is a deep Q network very similar to the one the source cites, with a task-recognition model trained by a procedure inspired by the forget-me-not process, per-task biases and gains, and the full action set. The network has three convolutional layers of 32, 64 and 128 filters with kernels of $8 \times 8$ and stride 4, $4 \times 4$ and stride 2, and $3 \times 3$ and stride 1, then a fully connected layer of 1024 units, and every layer carries task-specific gains and biases (Appendix 4.2 of the source). The elastic weight consolidation penalty is computed at each task switch from the diagonal of the Fisher information matrix, with a scaling factor optimized by hyperparameter search, and is added only to games that have experienced at least 20 million frames (Section 2.2 of the source). The curves of Figure 3B of the source average across random seeds and over the choice of which ten games were played.

## Remarks

- The result is empirical, and the source does not report the initialization, the loss or the sizes at which the experiment runs in the main text; Appendix 4.2 of the source gives the hyperparameters, most of them taken from the reference implementation it cites.
- The agent is trained by the Double Q-learning algorithm with RMSProp (Appendix 4.2 of the source), which is no condition the wiki states; the algorithm is therefore listed as unreported, and the main text's "plain gradient descent methods" (Section 2.2) refers to training without the elastic weight consolidation penalty.
- The source reports that the elastic weight consolidation agent does not reach the score that would have been obtained by training ten separate deep Q networks (Section 2.2 of the source), and that perturbing the weights in the nullspace of the Fisher hurts as much as perturbing along the inverse Fisher, which the authors read as over-confidence that the nullspace parameters are unimportant; both are separate findings, stated in their own notes.
- The network is a deep Q network, which the source says is similar to the one of Mnih et al. (2015), with about four times as many parameters and with task-specific gains and biases on every layer (Appendix 4.2 of the source); the wiki has no architecture page for this network, so the note names no architecture.
