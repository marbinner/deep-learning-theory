---
type: paper
title: "RLAIF vs. RLHF: Scaling Reinforcement Learning from Human Feedback with AI Feedback"
authors: [Harrison Lee, Samrat Phatale, Hassan Mansoor, Thomas Mesnard, Johan Ferret, Kellie Lu, Colton Bishop, Ethan Hall, Victor Carbune, Abhinav Rastogi, Sushant Prakash]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:26874-26901"
arxiv: "2309.00267"
summary: "Google DeepMind's comparison of RLAIF and RLHF on three tasks: a reward model trained on an off-the-shelf language model's preferences gives policies human evaluators prefer as often as RLHF."
review: draft
---

## What it shows

- A reward model trained on soft preference labels from an off-the-shelf instruction-tuned language model, and then used as the reward of reinforcement learning, gives policies that human evaluators prefer over a supervised fine-tuned baseline as often as a reward model trained on human labels does (Section 2.2.1, Section 4.1, Table 1).
- In a head-to-head comparison the two are preferred equally often: the win rate of RLAIF over RLHF is not statistically significantly different from 50% on summarization and on helpful dialogue generation (Section 4.1, Table 1).
- On harmless dialogue generation, rated independently rather than by comparison, RLAIF reaches a higher harmless rate than RLHF and both are above the supervised fine-tuned baseline (Section 4.1, Table 1).
- The gains stay when the labeler is the same size as the policy, and on the helpful dialogue task when it is the same checkpoint as the initial policy, which the paper calls strict self-improvement (Section 4.2, Section 4.3).
- Chain-of-thought rationales from the labeler tend to raise the agreement of its labels with human labels, while detailed preambles and few-shot exemplars help on some tasks only (Section 4.4, Table 2).
- The agreement of the labels with human labels rises with the size of the labeler: 78.0%, 73.8% and 62.7% for PaLM 2 Large, Small and Extra-Small on summarization (Section 4.5, Table 3).
- Smaller labelers show more position bias: they prefer the same position of the two candidates on 18%, 21% and 56% of the pairs for PaLM 2 Large, Small and Extra-Small, and the paper averages the two orders of a pair to reduce it (Appendix B, Section 2.1.1, Table 4).
- Direct-RLAIF, which takes the reward from the labeler's own scores during reinforcement learning instead of first training a reward model, matches or beats the canonical setup (Section 2.2.2, Section 4.3).
- Estimating the cost of the labelling, the authors put LLM labelling at over ten times cheaper than human annotation (Section 4.1, Appendix L).

## Limits

- The comparison is run on three text tasks only, with policies and reward models all initialized from PaLM 2 Extra-Small checkpoints, and the labelers are instruction-tuned models that were not themselves trained with reinforcement learning (Section 3.2, Section 3.3).
- The win rates are measured by human evaluators on the test splits of the datasets, and the authors report that both kinds of policy generate longer responses than the supervised fine-tuned one, which may bias that evaluation; their post-hoc analysis controls for length and still finds both above the baseline (Section 3.4, Section 4.1, Appendix J).
- Mixing human and AI feedback labels gave no improvement over human labels alone in their experiments, which the paper leaves to alternative setups (Section 4.1, Appendix K).
- The study of how sensitive a policy is to the agreement of its labels compares two policies only, and the authors say that rigorous experimentation is required to draw definitive conclusions (Section 4.4, Appendix N).
