---
type: paper
title: "Large-Scale Study of Curiosity-Driven Learning"
authors: ["Yuri Burda", "Harri Edwards", "Deepak Pathak", "Amos Storkey", "Trevor Darrell", "Alexei A. Efros"]
year: 2018
venue: "arXiv preprint"
arxiv: "1808.04355"
summary: "Studies agents trained purely on an intrinsic reward equal to the prediction error of a learned forward-dynamics model in an embedding space, across 54 environments without extrinsic rewards, and compares feature spaces for the prediction."
review: draft
---

## What it shows

- An intrinsic reward for reinforcement learning as the surprisal of the next state's representation under a learned forward-dynamics model, the negative logarithm of the probability the model gives the next representation, instantiated as the mean-squared error of the model in a fixed feature space, with an embedding network and a forward-dynamics network (Section 2).
- A comparison of four feature spaces for the forward prediction — raw pixels, random frozen features, variational-autoencoder features and inverse-dynamics features — against the qualities compactness, sufficiency and stationarity (Section 2.1, Table 1): random features are stable and work well across many environments, and inverse-dynamics features generalize better to novel levels of Super Mario Bros. (Sections 3.1 and 3.2). Inverse-dynamics features are one of these four choices for the embedding: a network trained to predict the action from two consecutive states supplies the features (Section 2.1).
- Practical choices that make purely curiosity-driven training stable: [[Proximal policy optimization]] as the RL algorithm, reward normalization by a running estimate of the standard deviation of the sum of discounted rewards, batch normalization of the advantages, normalization of the observations by statistics from a random agent, 128 parallel actors, and batch normalization of the feature embedding (Section 2.2).
- Agents trained with no extrinsic reward and no end-of-episode signal achieve extrinsic scores that grow during training on most of the environments of the study — the curves of the 48 Atari games and of Mario rise, though some games end worse than random, e.g. "Atlantis" and "IceHockey" — and collect more game reward than a random agent in 75% of the Atari games with inverse-dynamics features and 70% with random features (Section 3.1; the appendix Figure 8 counts them differently, about 71% and 67% over the training process).
- Adding the curiosity bonus to a sparse extrinsic reward improves performance in 4 of 5 sparse Atari games (Table 2) and lets an agent reach a goal in a Unity maze that an extrinsic-only agent never found in any of the paper's trials (Figure 5) (Section 3.3).

## Limits

The paper reports experiments only, with no theory: the curiosity objective is stated, and its behaviour is measured in the environments tried. The authors state a limitation of prediction-error rewards under stochastic dynamics: with a perfect model the expected reward is the entropy of the transition, so the agent seeks high-entropy transitions, which they illustrate with a noisy-TV maze experiment in which the TV drastically slows learning, though the authors note that if the experiment runs long enough the agents do sometimes converge to getting the extrinsic reward consistently (Section 5). The study of how to combine intrinsic and extrinsic rewards is left to future work, and their sparse-reward experiments combine the two with untuned coefficients ($1.0$ extrinsic, $0.01$ intrinsic). The first three authors contributed equally and are ordered alphabetically, as the paper's comment states.
