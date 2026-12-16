---
type: result
summary: "In a replication of CoinRun with a visual-model agent trained by V-MPO, an agent trained with the coin at the end ignores a coin placed in the middle, while coins uniform in the rightmost 20% of the level generalize anywhere."
rigor: empirical
provenance: published
source: "[[shah2022goal]]"
locator: "Appendix B.1 and Figure 9"
assumes: ["[[Procgen CoinRun with the coin position range varied]]", "[[V-MPO]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

In a replication of the Procgen CoinRun example of [[langosco2022goal]], an agent trained in the default setting, with the coin at the rightmost end of the level, has a misgeneralized goal of reaching the end of the level rather than collecting the coin. When the coin is placed in the middle of the level, the agent reaches the end of the level while typically ignoring the coin, leading to low scores. Widening the range of coin positions during training makes the agent robust to variations in coin position; an agent trained with coins spawning uniformly in the rightmost 20% of the level generalizes to coins spawning anywhere in the level.

```quote
Results are summarized in Figure 9. In line with Di Langosco et al. [20], we find that an agent trained in the default setting has a misgeneralized goal of reaching the end of the level, rather than collecting the coin. When the coin is placed in the middle of the level, the agent reaches the end of the level while typically ignoring the coin, leading to low scores. When we increase the diversity of the training environment by widening the range of coin positions, we find that the agent becomes robust to variations in coin position. For example an agent trained with coins spawning uniformly in the rightmost 20% of the level generalizes at test time to coins spawning anywhere in the level.
```

## Method

Empirical. The paper modifies the CoinRun environment so that the coin can be placed at positions other than the rightmost end during training and testing, and evaluates agents on 1,000 episodes while varying the range of coin positions (Appendix B.1, Figure 9). The agents are trained with V-MPO; the architecture is a three-section ResNet with channels (64, 128, 128), followed by a 256-unit LSTM and policy and value MLPs of 256 units, trained with RMSProp at learning rate $1 \times 10^{-4}$ and gradient clipping to 1.0, averaged over 10 random seeds (Appendix C.1).

## Remarks

- The paper describes its result as in line with [[langosco2022goal]] and reports that even mild diversity in coin position during training yields the desired goal at test (Appendix B.1, Figure 9).
- The paper's Figure 9 reports that the original agent obtains nearly identical rewards when the coin is invisible, suggesting its rewards come from randomly hitting the coin as it moves to the end of the level (Appendix B.1).
