---
type: paper
title: "Decision Transformer: Reinforcement Learning via Sequence Modeling"
authors: ["Lili Chen", "Kevin Lu", "Aravind Rajeswaran", "Kimin Lee", "Aditya Grover", "Michael Laskin", "Pieter Abbeel", "Aravind Srinivas", "Igor Mordatch"]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.01345"
summary: "Trains a causally masked transformer on sequences of returns-to-go, states and actions and generates actions conditioned on a desired return; it matches or exceeds model-free offline RL baselines on Atari, OpenAI Gym and Key-to-Door."
review: draft
---

## What it shows

- Decision Transformer represents a trajectory as the interleaved sequence of returns-to-go, states and actions, embeds each modality with its own linear layer, the state through a convolutional encoder when the inputs are visual, adds one learned embedding per timestep, and models the sequence with a causally masked GPT; the prediction head of the state token is trained to predict the action, with cross-entropy loss for discrete actions and squared error for continuous ones (Section 3, Algorithm 1).
- At test time the model is conditioned on a desired return and the starting state, and after each action the target return is decremented by the reward actually received, so that the return acts as a prompt for generation (Section 3).
- On four Atari games from 1% of the DQN-replay dataset, Decision Transformer is competitive with CQL in three of four games, scores higher than REM and QR-DQN on all four, and scores higher than behavior cloning on three of the four; behavior cloning scores 17.3 on Qbert against 15.4 (Section 4.1, Table 1).
- On the [[D4RL]] continuous-control datasets it reaches the highest score in a majority of the tasks and is competitive with the state of the art in the rest, with an average of 74.7 over the locomotion settings against 63.9 for CQL (Section 4.2, Table 2).
- On Key-to-Door, where credit must cross actions in the middle of the episode, it reaches 71.8% and 94.6% success from 1K and 10K random trajectories, against 13.1% and 13.3% for CQL (Section 5.4, Table 6).
- Its performance falls sharply on three of the four Atari games when the context is cut to the previous state alone (Qbert barely changes), and it stays close to its dense-reward score when the reward is given only at the end of the trajectory on the Hopper tasks (Sections 5.3 and 5.6, Tables 5 and 7).
- The paper offers a conjecture for why it needs no pessimism or behavior regularization: it does not optimize a learned function as an objective (Section 5.7).

## Limits

The paper studies offline reinforcement learning only, and the online regimes of Section 5.8 are a direction for future work. The largest models it trains have 6 layers, 8 attention heads and an embedding dimension of 128 on Atari, and 3 layers, 1 attention head and an embedding dimension of 128 on the D4RL tasks (Appendix A, Tables 8 and 9); the paper puts the use of large transformer models for RL in future work (Section 7). The comparison with percentile behavior cloning is close: the average row of Table 3 gives Decision Transformer 56.1, 10%BC 56.7 and 25%BC 52.7, but that average spans the Medium and Medium-Replay Reacher tasks too, which are not part of D4RL; the D4RL-only average in Table 2 is 74.7 for Decision Transformer against 63.9 for CQL (Section 5.1). No guarantee is given that conditioning on a target return produces a policy that attains it.