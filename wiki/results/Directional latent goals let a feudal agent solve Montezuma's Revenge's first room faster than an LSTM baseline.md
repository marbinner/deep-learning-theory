---
type: result
summary: On Montezuma's Revenge, a FeUdal Networks agent with directional latent goals solves the first room in under 200 epochs and scores up to 2600, while an LSTM baseline needs over 300 epochs to reach score 400.
rigor: empirical
provenance: published
source: "[[vezhnevets2017feudal]]"
locator: "Section 5.1 and Figure 2"
assumes: ["[[Arcade Learning Environment]]", "[[Asynchronous advantage actor-critic]]"]
unreported: [initialization, regime, target]
about: ["[[Exploration through shared representations]]"]
review: draft
---

In the [[Arcade Learning Environment]] game Montezuma's Revenge, an agent trained with [[Asynchronous advantage actor-critic]] as FeUdal Networks — a Manager that sets directional goals in a latent state space at a lower temporal resolution, and a Worker intrinsically rewarded for following them — starts learning much earlier than a recurrent LSTM baseline on the same convolutional representation and reaches much higher scores: the baseline takes more than 300 epochs to reach score 400, which corresponds to solving the first room, stagnates there until about 900 epochs, while FuN solves the first room in fewer than 200 epochs, moves on to other rooms and scores up to 2600 points. The sub-goals the Manager learns in the first room turn out to be meaningful milestones toward the first extrinsic reward, two of them at roughly the locations hand-crafted in earlier work.

```quote
Figure 2b analyses the sub-goals learnt by FuN in the first room. They turn out to be meaningful milestones, which bridge the agents progress to its first extrinsic reward – picking up the key. Interestingly, two of the learnt sub-goals correspond to roughly the same locations as the ones hand-crafted in (Kulkarni et al., 2016) (ladder and key), but here they are learnt by the agent itself. Figure 2a plots the learning curves. Notice how FuN starts learning much earlier and achieves much higher scores. It takes $>300$ epochs for LSTM to reach the score $400$, which corresponds to solving the first room (take the key, open a door); it stagnates at that score until about $900$ epochs, when it starts exploring further. FuN solves the first room in less than $200$ epochs and immediately moves on to explore further, eventually visiting several other rooms and scoring up to $2600$ points.
```

## Method

One epoch is one million environment observations. For each method the paper ran 100 experiments, each using randomly sampled hyperparameters, and the learning curves plot the average per-episode score of the top 5 agents according to the final score; the optimization is A3C with 32 asynchronous threads and shared RMSProp, backpropagation through time of 400 steps for FuN and 40 for the LSTM baseline, discount 0.99 for the baseline, and 0.99 for the Worker and 0.999 for the Manager in FuN. The intrinsic-reward weight is sampled per run from the uniform distribution on $[0,1]$. The paper reports no theory.

## Remarks

- The finding is about an exploration reward defined through the agent's own latent representation: the Worker's intrinsic reward measures how well the latent displacement matches the goal the Manager set, so the reward a state earns depends on the representation the two levels share, and the paper's claim is that this makes progress on a sparse-reward game faster than a flat recurrent baseline.
- The comparison is against one baseline architecture with one discount factor after an intensified hyperparameter search; the paper does not compare against count-based or curiosity bonuses on this game, and the numbers on the learning curves are averages over the top 5 agents according to the final score rather than all runs.
- The claim concerns the first room and the scores reached; it says nothing about whether the intrinsic reward biases exploration in a measurable way, which the paper does not measure.