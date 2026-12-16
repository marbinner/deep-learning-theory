---
type: result
summary: On VizDoom 3-D navigation with a sparse terminal reward, curiosity in the inverse-dynamics feature space reaches the goal in 66% of runs in the hardest setting, where pixel-space curiosity and vanilla A3C never succeed.
rigor: empirical
provenance: published
source: "[[pathak2017curiosity]]"
locator: "Section 4.1 and Figure 5"
assumes: ["[[ViZDoom]]", "[[Intrinsic curiosity module]]", "[[Asynchronous advantage actor-critic]]"]
unreported: [initialization, regime, target]
about: ["[[Exploration through shared representations]]"]
review: draft
---

In the VizDoom 3-D navigation task, an agent that maximizes the sum of a sparse terminal reward and the intrinsic reward of the [[Intrinsic curiosity module]] — the forward-dynamics prediction error in the feature space of an inverse-dynamics network — reaches the goal in 66% of random runs in the hardest, "very sparse" setting, where the agent spawns in Room-17, about 350 steps from the goal. There the baseline [[Asynchronous advantage actor-critic]] agent with epsilon-greedy exploration and a pixel-space curiosity variant of the module, which predicts the next observation in pixel space, never succeed. The source offers as one possible explanation for the inferior performance of the pixel-space variant in the "dense" setting, where the agent spawns in one of seventeen rooms with different textures each episode, that it is hard to learn a pixel-prediction model as the number of textures increases. With 40% of the image replaced by white noise, the module's agent still achieves a perfect score while the pixel-space variant, which had succeeded without the noise, suffers significantly.

```quote
Results shown in Figure 5 indicate that while the performance of the baseline A3C degrades with sparser rewards, curious A3C agents are superior in all cases. [...] In the “sparse” reward case, as expected, the baseline A3C agent fails to solve the task, while the curious A3C agent is able to learn the task quickly. [...] Finally, in the “very sparse” reward case, both the A3C agent and ICM-pixels never succeed, while the ICM agent achieves a perfect score in $66\%$ of the random runs. This indicates that ICM is better suited than ICM-pixels and vanilla A3C for hard goal directed exploration tasks.
```

## Method

The environment is the 'DoomMyWayHome-v0' map of ViZDoom, nine rooms connected by corridors, four discrete actions, episodes of at most 2100 steps, and a terminal reward of +1 for reaching the vest. The three reward settings vary the distance from spawn to goal: "dense" (spawn uniform over 17 rooms), "sparse" (Room-13, about 270 steps) and "very sparse" (Room-17, about 350 steps). The compared agents are A3C with epsilon-greedy exploration, ICM-pixels — the module with the inverse model removed, its forward model deconvolved back to pixels — and ICM + A3C, trained with 20 asynchronous workers; the protocol is three independent runs per algorithm with no seed tuning. The white-noise robustness test replaces 40% of each observation by fixed white noise. The paper reports no theory and no other environment for this finding.

## Remarks

- The finding is about which state features the prediction error is measured in: the learned feature space keeps only variation the agent's actions can cause or that affects the agent, and the source reads the pixel-space failure as the difficulty of predicting textures that vary across rooms. It does not measure bias in a formal sense; it measures whether the agent reaches the goal.
- The "sparse" setting does not separate the two curiosities: with one fixed spawn the pixel-space model sees the same textures each episode and converges like the module. The separation appears only in the "dense", "very sparse" and white-noise settings.
- The comparison with VIME + TRPO quotes the numbers of the concurrent work rather than rerunning it ([[pathak2017curiosity]], Section 4.1), and the paper's Mario results use a different setting; neither is part of this statement.