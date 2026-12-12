---
type: paper
title: "Model-Based Reinforcement Learning for Atari"
authors: [Lukasz Kaiser, Mohammad Babaeizadeh, Piotr Miłoś, Błażej Osiński, Roy H Campbell, Konrad Czechowski, Dumitru Erhan, Chelsea Finn, Piotr Kozakowski, Sergey Levine, Afroz Mohiuddin, Ryan Sepassi, George Tucker, Henryk Michalewski]
year: 2020
venue: "ICLR 2020"
arxiv: "1903.00374"
summary: "Introduces Simulated Policy Learning (SimPLe), a model-based reinforcement learning algorithm with a learned video-prediction world model, and evaluates it on 26 Atari games with a budget of 100 thousand environment steps per game."
review: draft
---

## What it shows

- Introduces **Simulated Policy Learning** (SimPLe), a model-based reinforcement learning algorithm that alternates between collecting data in the real environment, training a video-prediction world model on the collected data, and training a policy with PPO inside the learned model (Algorithm 1, Sections 3–5).
- Proposes a stochastic video-prediction world model with discrete latent variables, in which the latent values are discretized into bits and an auxiliary LSTM predicts the bits autoregressively at inference time; the paper reports that this model outperforms the deterministic and other discrete-latent variants it tries (Sections 4 and 6.4, Table 2).
- Evaluates the algorithm on 26 Atari games in a low-data regime of 100 thousand interactions with the environment per game, which is 400 thousand frames at a frame skip of 4 and about two hours of play time, and reports that SimPLe is more sample-efficient than a tuned Rainbow baseline on nearly all of the games (Sections 1, 2 and 6, Figures 3 and 4).
- Reports that the advantage over model-free methods disappears as the number of interactions grows, and that a policy trained with SimPLe at 100 thousand steps is a useful initialization for further PPO training (Section 6.2, Figure 5).

## Limits

The paper reports experiments and no theoretical guarantee. The evaluation is five runs per game on 26 Atari games selected as those on which SimPLe or Rainbow reached non-random scores, and the paper notes substantial variance between runs and final scores below the best model-free methods (Sections 6.1 and 7, Appendix D). The comparison with Rainbow uses the authors' own tuning of Rainbow for 1 million steps (Appendix E), and the paper itself notes that later work tuned Rainbow to comparable low-data performance, with each method better on 13 of the 26 games (Section 1).
