---
type: paper
title: "On-line Q-learning using connectionist systems"
authors: ["G. A. Rummery", "M. Niranjan"]
year: 1994
venue: "Technical Report CUED/F-INFENG/TR 166, Cambridge University Engineering Department"
url: "https://web.archive.org/web/20220809021010if_/https://citeseerx.ist.psu.edu/viewdoc/download?doi=10.1.1.17.2539&rep=rep1&type=pdf"
summary: "Introduces an on-line temporal-difference update for Q-learning with connectionist function approximation, called Modified Connectionist Q-Learning, and records Rich Sutton's suggested name SARSA for the update."
review: draft
---

## What it shows

- **The report extends Q-learning to continuous state spaces with neural networks** (Abstract and Section 1): one network estimates the action values of each action, and the weights are trained from the temporal-difference error of the action that the agent actually takes.
- **The proposed update is Modified Connectionist Q-Learning (MCQ-L)** (Section 3.2, Equation 9): the error uses the action value of the next state for the action that is selected there, rather than the maximum over actions that Q-learning uses, so that the temporal-difference errors add up correctly whether or not a greedy action is taken and without zeroing the trace parameter `λ` after an exploratory action.
- **The update is made on-line, during each trial** (Section 4 and Figures 1 and 2): each weight keeps an eligibility trace, and the weights are updated at every step from the reward, the last action value and the trace, instead of waiting until the end of the trial as backward replay does.
- **The name SARSA is recorded in a footnote** (Section 3.2, footnote 3): the report says that Rich Sutton suggests SARSA, as one needs to know State-Action-Reward-State-Action before performing an update.
- **The report compares the methods on a mobile-robot task** (Section 5, Tables 1 and 2 and Figures 4-6): it trains robots to reach a goal while avoiding obstacles from range sensors, reports the number of successful robots out of 36 and the trial lengths in Tables 1 and 2, and plots the average reward of standard Q-learning, Q(λ) and MCQ-L over trials and over updates in Figures 4-6.

## Limits

- The update is stated for connectionist function approximation, with one network for each action and an eligibility trace for each weight; the report does not treat the tabular one-step form of the algorithm.
- The report reports experiments on one robot task and gives no convergence theorem for MCQ-L; it gives the fixed point that the Q-function approaches as the exploration policy decays (Equation 10).