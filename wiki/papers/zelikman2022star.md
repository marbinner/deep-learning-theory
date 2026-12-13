---
type: paper
title: "STaR: Bootstrapping Reasoning With Reasoning"
authors: [Eric Zelikman, Yuhuai Wu, Jesse Mu, Noah D. Goodman]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2203.14465"
doi: "10.52202/068431-1126"
summary: "Introduces STaR, which fine-tunes a language model on the rationales it samples itself that reach the correct answer, plus rationalization for the failures, and reports that the loop lifts GPT-J 6B on arithmetic, CommonsenseQA and GSM8K."
review: draft
---

## What it shows

- Introduces [[Self-taught reasoner]] (STaR): with a small set of questions, rationales and answers written as a few-shot prompt, the model samples a rationale and an answer per question, keeps only the rationales whose answer is correct, fine-tunes on them from the original pretrained model, and repeats the loop as the model gets better (Section 3, Algorithm 1).
- Rationalization: on questions the model answers wrong with the prompt, the correct answer is given as a hint, the model is asked for a rationale that reaches it, and the hint is removed from the pair before it joins the training data; the paper reports that in settings with a high level of chance performance, such as binary decisions, many poor rationales confound the approach, which it leaves as an open problem (Sections 3.2, 5).
- On multi-digit addition (a generated set of 50,000 questions, GPT-J 6B), the loop reaches 89.5% overall accuracy after 16 iterations, against 76.3% for a baseline fine-tuned on 10,000 examples without rationales (Section 4.3, Figure 4).
- On CommonsenseQA, STaR with rationalization reaches 72.5% against 60.0% for the same GPT-J model fine-tuned to predict the answer directly and 73.0% for GPT-3 fine-tuned directly (Section 4.4, Table 1).
- On GSM8K, STaR with rationalization reaches 10.7% having trained on 28.7% of the data, against 5.8% for direct fine-tuning of GPT-J on all of it, and the paper reports that rationalization does not substantially improve performance on this task (Section 4.5, Table 2).
- The paper reads STaR as an approximation to a reinforcement learning-style policy gradient objective, the expected indicator that a sampled generation reaches the correct answer, optimized by the log-derivative trick, and compares it with [[Expert iteration]], which inspired it (Section 3.1 for the policy-gradient reading; Section 2 for the comparison).
## Limits

- The first iteration needs few-shot performance above chance: the paper reports that GPT-2 could not bootstrap from few-shot reasoning even on arithmetic (Section 5), and that settings with a high level of chance performance, such as binary decisions, yield many poor rationales that confound the approach, which the paper leaves as an open problem (Section 5).
- All experiments run one base model, GPT-J 6B, on three tasks (Sections 4.1 to 4.5); the paper leaves a thorough hyperparameter search to future work due to computational constraints (Section 4.1).
- The paper's reading of STaR as a policy gradient is an approximation: the reward is the indicator that the sampled answer is correct and the objective is optimized by the log-derivative trick (Section 3.1), and the paper states that it trains no separate value function (Section 2).
- On GSM8K the number of training steps was capped at the 30th iteration (after 7,912 steps) to keep training from becoming prohibitively long (Section 4.5).