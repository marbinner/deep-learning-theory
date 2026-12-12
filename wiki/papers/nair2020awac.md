---
type: paper
title: "AWAC: Accelerating Online Reinforcement Learning with Offline Datasets"
authors: ["Ashvin Nair", "Abhishek Gupta", "Murtaza Dalal", "Sergey Levine"]
year: 2020
venue: "arXiv preprint"
arxiv: "2006.09359"
summary: "Introduces AWAC, an off-policy actor-critic that learns from a prior offline dataset and then keeps improving with online interaction: a bootstrapped critic and an advantage-weighted maximum-likelihood policy update."
review: draft
---

## What it shows

- An analysis of why off-policy actor-critic methods do not benefit from a prior dataset, and why offline reinforcement learning methods with an explicit constraint fine-tune slowly: the first accumulate bootstrapping error on actions outside the data distribution (Section III-C), and the second must fit an accurate model of the behaviour policy that the growing buffer keeps moving (Section III-D).
- Advantage weighted actor critic (AWAC): a policy-improvement step that maximizes the expected advantage of the current policy subject to a KL divergence bound to the distribution the data was drawn from, whose closed-form solution the Lagrangian gives, projected onto the parametric policies by a weighted maximum-likelihood update on the replay buffer (Section IV, Equations 8 to 13, Algorithm 1), with the critic trained by off-policy temporal-difference learning (Section IV, Appendix A-B).
- The claim that avoiding an explicit behaviour model makes the update less conservative and better at using new online data than methods that fit one, with the derivation related to advantage-weighted regression but the critic an off-policy Q-function of the current policy, estimated by bootstrapping, in place of the value of the behaviour policy that advantage-weighted regression estimates by Monte-Carlo returns or by the trace of TD errors (Section IV, "Avoiding explicit behavior modeling", Section V).
- Faster online fine-tuning than the compared methods after offline pretraining, on sparse-reward dexterous manipulation in simulation with a 28 DoF five-fingered hand (Section VI-A1, Figure 4), on the MuJoCo locomotion benchmarks with prior data (Appendix A-E, Figure 9), from random-policy and [[D4RL]] data (Sections VI-A2 and A-G), and on three real robot tasks (Section VI-B, Figure 6).

## Limits

- The paper states no theorem for the implemented algorithm: the constraint of the derivation is enforced implicitly, the per-state normalizing constant of the optimal policy is dropped, and the Lagrange multiplier is a fixed hyperparameter, 0.3 for the manipulation environments and 1.0 for the MuJoCo benchmarks (Appendix A-B).
- The comparison with ABM uses the authors' own implementation, since no public implementation of ABM was available; their implementation of MPO, modified from the same code base, improved neither offline nor online in most environments, so that comparison is omitted in favor of ABM (Appendix A-D).
- The paper states no theoretical analysis of what makes a good fine-tuning algorithm, and leaves the choice of the threshold of the constraint to future work (Section VII).
- The paper is an arXiv preprint in the version the wiki reads; its record on arXiv carries no journal reference.
