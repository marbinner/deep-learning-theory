---
type: paper
title: "Training Language Models to Self-Correct via Reinforcement Learning"
authors: [Aviral Kumar, Vincent Zhuang, Rishabh Agarwal, Yi Su, John D. Co-Reyes, Avi Singh, Kate Baumli, Shariq Iqbal, Colton Bishop, Rebecca Roelofs, Lei M. Zhang, Kay McKinney, Disha Shrivastava, Cosmin Paduraru, George Tucker, Doina Precup, Feryal Behbahani, Aleksandra Faust]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2409.12917"
summary: "Introduces SCoRe, a two-stage multi-turn reinforcement-learning procedure that trains a language model to correct its own first attempts on entirely self-generated data."
review: draft
---

## What it shows

- Reports that variants of supervised fine-tuning on offline, model-generated correction traces fail to instill self-correction, for two reasons the paper names: a distribution mismatch between the mistakes of the data-collection policy and the model's own responses, and behavior collapse, in which learning prefers producing a good first attempt followed by no or superficial edits (Abstract, Section 4).
- Trains with SCoRe, a two-stage multi-turn reinforcement-learning procedure: Stage I optimizes the second-attempt reward while a Kullback–Leibler penalty keeps the first-attempt distribution close to the base model, and Stage II jointly optimizes both attempts with a bonus on the change of correctness between them (Sections 5.1 and 5.2).
- On MATH with Gemini 1.5 Flash, SCoRe reaches an accuracy of 60.0% at the first attempt and 64.4% at the second, a net self-correction gain of 4.4 percentage points over the two attempts, against $-11.2$ for the base model and $1.8$ for the best offline fine-tuning baseline it compares with (Table 2, Section 6.1).
- On the code tasks, trained on MBPP and evaluated on HumanEval, SCoRe reaches a net self-correction gain of 12.2 percentage points and improves the offline repair task MBPP-R from 47.3% to 60.6%, while the Pair-SFT baseline degrades the base model in the self-correction setting (Table 3, Section 6.1).
- Reports that at a budget of 32 solutions per problem, spending it on 16 parallel samples followed by one round of self-correction on each gains 10.5% accuracy, against 7.4% for 32 parallel samples with majority voting (Section 6.2, Figure 1 right).
- Reports ablations: removing Stage I, removing the reward bonus, replacing Stage II's policy gradient with STaR-style filtering, or training only single-turn, each lowers the net self-correction gain relative to the full method (Table 4, Section 6.3).

## Limits

- The results are on two closed models, Gemini 1.5 Flash for MATH and Gemini 1.0 Pro for the code tasks, whose weights are not public (Section 6).
- Training uses an oracle reward that compares each response with the ground-truth answer; the paper excludes this oracle at test time but it is part of training (Section 3).
- The main results cover one round of self-correction; the paper reports that over up to ten attempts the SCoRe model improves slightly past two turns and then plateaus, which it attributes to the distribution over responses shifting quickly (Appendix A.1).
- The reward bonus is a hyperparameter the paper sets, with its multiplier "ideally larger than 1.0", and the paper does not report a sensitivity study of it (Section 5.2).
