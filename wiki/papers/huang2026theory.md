---
type: paper
title: "A Theory of Policy Optimization in Post-Training: Coverage Collapse and Reference Resets"
authors:
  - Audrey Huang
  - Nan Jiang
  - Sham M. Kakade
  - Sadhika Malladi
  - Akshay Krishnamurthy
  - Dylan J. Foster
year: 2026
venue: "arXiv preprint"
arxiv: "2611.14467"
summary: "Proves on a constructed example that exact policy gradient can raise the reward while the best response becomes exponentially rare, and that resetting the reference of a KL penalty prevents this on most prompts if each round is solved well."
review: draft
---

## What it shows

- **A lower bound for one constructed example.** For every accuracy up to 1/64 there is a problem with one prompt, a best response, a decoy that earns slightly less and many responses that earn nothing. The policy has a free logit for each response and starts with probability 1/6 on the best one. Exact policy gradient at a learning rate of at most 1/5, with a KL penalty to the base model of any weight or none, raises the expected reward while the best response becomes exponentially rare. It then needs exponentially many steps to stay within the accuracy (Theorem 2.1, Theorem C.1).
- **A criterion for methods that reset the reference.** Approximate policy mirror descent makes the current policy the reference of the KL penalty in each round. If every round ends within a stated KL tolerance of its target, the reward gap falls as one over the number of rounds, and on most prompts a best response stays at least half as likely as in the base model (Theorem 3.1). Theorem 4.1 is a criterion of the same kind for a mean squared error between log-ratios of probabilities and rewards. Theorem F.1 compares the final policy with any other policy instead of the best one.
- **Polynomial bounds for softmax policies over fixed features with a linear reward.** In the inverse accuracy, the gradient steps grow with the power 3 for a stylized PPO without clipping (Corollary 3.1), 7/2 for a squared-loss algorithm with a mean baseline that is modelled on the training of Kimi K2 (Corollary 4.1), and 3 for a loss on pairs of responses (Corollary 4.2), up to logarithms.
- **Clipping.** For a version with clipped importance weights and a finite class of policies that contains the target of every round, the number of samples is bounded without a bound on the importance weights during training. Each inner problem is assumed to be solved (Corollary 3.2, Corollary H.1).
- **One numerical example** with exact gradients, one prompt and 102 responses: with a fixed reference the reward first reaches 0.99 at step 7,364, with a reset every 100 steps at step 2,911, and with a reset every 10 steps at step 520 (Appendix C.1).

## Limits

- The collapse is proved for one family of constructed problems with a single prompt and a graded reward. The authors expect it to persist with sampled gradients and larger models, and do not prove or test this (Section 2.1).
- The decoy earns only three times the accuracy less than the best response, so what is slow is the last small gain in reward.
- The end-to-end guarantees are limited to softmax policies that are linear in fixed features, with a reward that is linear in the same features (Section 5).
- A response is one unit. Real responses are sequences of tokens, and the ratio of their probabilities under two policies can be large (Section 5).
- The guarantees count the best responses together. They do not say how probability is shared among several responses that are equally good.
- The constants of the upper bounds are very large, and the analysis asks for many gradient steps in each round, where one to four are common in practice (Section 5, Corollary G.1).
- The paper reports no experiment with a language model.
