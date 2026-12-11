---
type: paper
title: "The Pitfalls of Next-Token Prediction"
authors: ["Gregor Bachmann", "Vaishnavh Nagarajan"]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:2296-2318"
arxiv: "2403.06963"
summary: Separates autoregressive inference from teacher-forced training and argues that teacher-forced training can fail in distribution on tasks that need lookahead, with a path-finding experiment.
review: draft
---

## What it shows

- **Every sequence distribution is represented by a next-token predictor** (Fact 1, Section 3): by the chain rule of probability, the predictor that assigns the data's conditional probability to each token reproduces the distribution over responses, so autoregressive expressivity is not the obstacle.
- **A lookahead task can be hard to learn under teacher-forcing** (Proposition 3, Section 4.4): when a task composes $l$ subroutines from a discrete set and its first $k$ tokens change completely if any subroutine changes, learning from supervision on the first $k$ tokens alone needs time exponential in $l$. The paper gives the argument informally, and says in Appendix A that it has no formal proof.
- **Teacher-forced transformers and [[Mamba]] fail in distribution on path-star path-finding** (Section 5, Tables 1 and 2): models trained to fit the training set reach only about $1/d$ exact-match accuracy, the accuracy of guessing a path, on graphs of degree $d$ drawn from the training distribution.
- **The two failure modes are the Clever Hans cheat and the indecipherable token** (Failures 2a and 2b, Section 4.5): the revealed prefix of the answer lets later tokens be fitted without planning, and the first token then loses the supervision that would teach it.
- **Reversing the response or training without a teacher removes the failure in part** (Section 5.1, Tables 3 and 4): reversing the target path gives accuracies between 96.2 and 100 per cent on the graphs of degree at most 10, and 0.0 per cent for GPT-Mini and Mamba on `G_{20,5}` while GPT-2 large reaches 99.9, and teacherless training, which feeds dummy tokens in place of the answer prefix, solves most graphs for pretrained GPT-2 large, but for models trained from scratch only GPT-Mini on `G_{2,5}` (99.9 per cent), and Mamba on none.

## Limits

- The paper's arguments are conceptual and empirical; it states in Appendix A that it has no formal proof of them, and Proposition 3 is an informal complexity argument under the conditions of Remark 1.
- The failure is demonstrated on one synthetic task, path-star path-finding; Appendix F.4 studies three-digit addition and reports that teacherless training is more sample-efficient than standard training but less efficient than reversed training, and that the results hint at a Clever Hans cheat. The paper says it has not demonstrated the failure for very large models, and does not characterize the range of tasks on which it occurs (Appendix A).
- Remark 1 lists the corner cases in which teacher-forcing does learn the first token efficiently: a favourable prior from pretraining, memorization when the graph is small in proportion to the training data (or the training set is large enough), and short paths.
- The teacherless alternative is reported as preliminary: it is too hard for most from-scratch models to fit the training data, and the paper calls its positive result one in "limited settings" (Section 5.1).
