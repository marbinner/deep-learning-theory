---
type: result
summary: On all 49 tested Atari games, deep Q-learning's value estimates of the greedy policy end far above the policy's true value, and Double DQN keeps them close to the true value and raises the median normalized score from 93.5% to 114.7%.
rigor: empirical
provenance: published
source: "[[vanhasselt2016deep]]"
locator: "Section 'Empirical results', Figures 3 and 4, Tables 1 and 2"
assumes: ["[[Arcade Learning Environment]]", "[[Deep Q-network]]", "[[Double DQN]]"]
unreported: [target, initialization, objective, regime]
shows: ["[[Overestimation bias in Q-learning]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Overestimation bias in Q-learning]]"]
review: draft
---

On 49 Atari 2600 games of the [[Arcade Learning Environment]], a [[Deep Q-network|deep Q network]] trained as in the source's setting ends with value estimates of its greedy policy that are consistently and sometimes vastly above the true discounted value of that policy, measured by running the learned policy and averaging the actual returns; the source observed overestimations in all 49 tested games, albeit in varying amounts, and on Asterix and Wizard of Wor the rises in the value estimates coincide with drops in the score achieved during training. [[Double DQN]], which differs from DQN only in evaluating the action selected by the online network with the target network, keeps the estimates much closer to the true value, learns more stably on the games where DQN's overestimations are extreme, and with the same hyper-parameters raises the median normalized score over the 49 games from 93.5% to 114.7% and the mean from 241.1% to 330.3%; with human starts the median rises from 47.5% to 88.4%. The source reads the improved stability of Double DQN as evidence that the cause of the instabilities is Q-learning's overoptimism.

```quote
Figure 3 shows examples of DQN's overestimations in six Atari games. DQN and Double DQN were both trained under the exact conditions described by Mnih et al. (2015). DQN is consistently and sometimes vastly overoptimistic about the value of the current greedy policy, as can be seen by comparing the orange learning curves in the top row of plots to the straight orange lines, which represent the actual discounted value of the best learned policy. [...] Figure 3 only shows a few examples, but overestimations were observed for DQN in all 49 tested Atari games, albeit in varying amounts.
```

## Method

The source trains DQN and Double DQN on each game for 200M frames with the network architecture and hyper-parameters of Mnih et al. (2015): a convolutional network of three convolutional layers and one fully connected hidden layer of about 1.5M parameters, trained with RMSProp, a replay memory of 1M transitions, and a target network copied every 10,000 steps. During training it measures the value estimates of the greedy policy over evaluation phases of 125,000 steps, and the ground truth by running the best learned policies for several episodes and computing their actual cumulative rewards; without overestimation the two would match. Policy quality is measured by the normalized score of Equation 5 of the source over 100 episodes of five minutes of play, and over 30 minutes of play from 100 starting points sampled from human expert trajectories.

## Remarks

- The overestimation is measured against the value of the greedy policy of the learned network, not against $Q^\star$: the source compares the averaged value estimates with the actual discounted return obtained from each visited state by the corresponding agent.
- The evaluation of Double DQN with DQN's hyper-parameters is, as the source says, somewhat adversarial: the hyper-parameters were tuned for DQN but not for Double DQN. The tuned version, which copies the target network every 30,000 steps instead of 10,000 — the source notes that immediately after each copy DQN and Double DQN both revert to Q-learning — lowers the exploration rate and shares one bias across the action values, reaches a median of 116.7% and a mean of 475.2% under the human-starts evaluation.
- Overestimation does not always hurt the policy: the source notes that DQN achieves optimal behavior in Pong despite slightly overestimating the policy value, and that if all values were uniformly higher the relative action preferences would be preserved.
- The source does not report the initialization of the networks or the random seeds beyond the six used for the value-estimate curves of Figure 3, and reports no variation across hyper-parameters beyond the tuned version.