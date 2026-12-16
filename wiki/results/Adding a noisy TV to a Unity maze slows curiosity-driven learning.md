---
type: result
summary: Adding a noisy TV that randomly changes channels to the Unity maze drastically slows curiosity-driven learning, and if the experiment runs long enough the agents do sometimes converge to getting the reward consistently.
rigor: empirical
provenance: published
source: "[[burda2018large]]"
locator: "Section 5 and Figure 6"
assumes: ["[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime, data, target]
about: ["[[Exploration through shared representations]]"]
review: draft
---

In the 9-room Unity maze of the source's sparse-reward setting, a TV that randomly changes channels when the agent takes the channel-changing action — the noisy-TV thought experiment taken literally — drastically slows learning for both feature spaces the source studies, inverse-dynamics features (IDF) and random frozen features (RF), while the agents do sometimes converge to getting the extrinsic reward consistently if the experiment runs long enough. The source reads this as empirical evidence that stochasticity is a problem for prediction-error curiosity: with random transitions, even a perfect dynamics model earns the entropy of the transition, so the agent seeks the highest-entropy transitions.

```quote
We return to the maze of Section 3.3 to empirically validate a common thought experiment called the noisy-TV problem. The idea is that local sources of entropy in an environment like a TV that randomly changes channels when an action is taken should prove to be an irresistible attraction to our agent. We take this thought experiment literally and add a TV to the maze along with an action to change the channel. In Figure 6 we show how adding the noisy-TV affects the performance of IDF and RF. As expected the presence of the TV drastically slows down learning, but we note that if you run the experiment for long enough the agents do sometimes converge to getting the extrinsic reward consistently. We have shown empirically that stochasticity can be a problem, and so it is important for future work to address this issue in an efficient manner.
```

## Method

The environment is the Unity ML-agents 3D maze of Section 3.3: nine rooms, a sparse terminal reward of +1 for reaching the goal room, and a discrete action space of move forward, look left and right 15 degrees and no-op. The TV is added with an action that changes its channel, so its pixels are a stochastic function of the action taken. The agents are [[Proximal policy optimization]] trained with the source's intrinsic reward — the surprisal of the next state's representation under a learned forward-dynamics model — with inverse-dynamics features and random frozen features as the embedding. The paper plots the mean extrinsic reward during training with and without the TV (Figure 6); the text gives no number of runs specific to this experiment, and the paper's general statement is that all curves are the average of three runs with different seeds (Section 3).

## Remarks

- The finding is that a local source of entropy redirects curiosity away from the goal-bearing part of the environment; the agents are not permanently trapped — the source notes that long enough runs do sometimes reach the reward — so what the experiment shows is a slowdown, not an impossibility.
- The source does not report the number of seeds or the training length of the plotted curves specific to this experiment, and the maze is the one of Section 3.3, to which the TV is added for this experiment.
- The same failure mode is attacked from the design side by [[Random network distillation avoids the noisy-TV problem by construction]], which removes the stochasticity of the prediction target rather than coping with it.