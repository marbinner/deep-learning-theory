---
type: paper
title: "Curiosity-driven Exploration by Self-supervised Prediction"
authors: ["Deepak Pathak", "Pulkit Agrawal", "Alexei A. Efros", "Trevor Darrell"]
year: 2017
venue: "ICML 2017"
arxiv: "1705.05363"
summary: "Introduces the intrinsic curiosity module: a forward-dynamics model predicts the next state's features in a space learned by an inverse dynamics model, and its prediction error is the intrinsic reward."
review: draft
---

## What it shows

- A formulation of curiosity as the error in an agent's ability to predict the consequence of its own actions, measured in a visual feature space learned by a self-supervised inverse dynamics model (Abstract, Section 2.2).
- The intrinsic curiosity module: a feature encoder shared by an inverse dynamics model, which predicts the action taken between two consecutive states and so learns a feature space with no incentive to represent variation that neither the agent's actions cause nor the agent is affected by, and a forward dynamics model that predicts the feature representation of the next state from the current features and the action; the intrinsic reward is the squared prediction error of the forward model in that feature space (Section 2.2, Eqs. (2)-(6)).
- A joint objective that weighs the policy-gradient loss against the two auxiliary losses, with the forward and inverse models trained alongside the policy; the weight of the inverse loss against the forward one is 0.2 and the weight of the policy loss 0.1 in the experiments (Section 2.2, Eq. (7)).
- On VizDoom 3-D navigation with a sparse terminal reward, the curious agent reaches the goal in 66% of random runs in the hardest, "very sparse" setting, where the baseline [[Asynchronous advantage actor-critic]] agent and a pixel-prediction curiosity both never succeed; with 40% of the image replaced by white noise, the curious agent is unaffected while the pixel-prediction baseline fails (Sections 4.1 and 3).
- With no extrinsic reward at all, the agent learns to walk corridors and cover the VizDoom map, and crosses over 30% of Level-1 of Super Mario Bros.; pre-training on Level-1 with curiosity alone and then fine-tuning on Level-2 reaches a higher score than training on Level-2 from scratch, while fine-tuning on Level-3 deteriorates compared to running the policy "as is" (Section 4.2, Table 1).
- In the paper's experiments, curiosity measured in the raw observation space performs worse than in the learned feature space, which the authors ascribe to the difficulty of learning a pixel-prediction model as the number of textures increases, and a curiosity network replaced by random noise sources reaches the goal in no run, which the authors read as evidence that the module does not learn degenerate solutions (Sections 3 and 4.1).

## Limits

The paper reports experiments only, on two simulated environments (VizDoom and Super Mario Bros.) with an [[Asynchronous advantage actor-critic]] policy; it states no theory. The authors note that the approach does not directly extend to scenarios where opportunities for interaction are rare, which they leave to a replay-memory extension for future work (Section 6). The comparison with VIME+TRPO uses the hyperparameters and accuracy of the concurrent work (Fu et al., 2017) rather than runs of their own (Section 4.1).
