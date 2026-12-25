---
type: paper
title: "Divergence controls entropy in distillation"
authors: [Nicolas Zucchet, Scott W. Linderman]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.03529"
summary: Proves that a softmax model at a stationary point of the forward KL divergence has a higher mean entropy than its teacher, by exactly the divergence that is left, and studies how other divergences shift the entropy in distillation.
review: draft
---

## What it shows

- **Forward divergence raises entropy** (Section 3.3, Eq. (6); proof in Appendix B.3, Eqs. (40)–(48)). Take a model with a softmax output whose logits can be rescaled by a common factor, as those of a language model can through its last linear layer. Let it be at a stationary point of the mean forward Kullback–Leibler divergence, which averages the log-ratio of teacher to model over the tokens that the teacher draws. Then its mean entropy equals the mean entropy of the teacher plus the mean divergence. The means are over the contexts trained on, whose distribution is held fixed.
- **Entropy equals cross-entropy.** The paper restates this as: the mean entropy of the model is its mean cross-entropy with the teacher, which is the training loss when the teacher is known only through samples, as in pretraining.
- The proof uses stationarity in one direction only, that of the common factor. The derivative of the loss there is the mean logit under the model minus the mean logit under the teacher, and its average over contexts is zero (Eqs. (42) and (43)).
- In OLMo 2 and Pythia checkpoints the mean entropy matches the mean cross-entropy on the data each model was last trained on (Figures 4 and 9).
- For the reverse divergence the same argument fixes no sign (Appendix B.4). In a toy model with random embeddings, trained to convergence, it tends to lower the entropy until the task is too hard for the student, and then raises it (Section 3.4).
- In distillation of Qwen3 models the choice of the divergence moves the entropy two to three times more than the choice between on-policy and off-policy samples (Section 4.2).

## Limits

- The identity is about averages over contexts at a stationary point. It holds in each context if the model can also rescale the logits of that context alone (Eq. (49)).
- Large models are usually stopped before convergence. That the identity holds for them is an observation and not a consequence of the proof (Section 4.1).
- The distillation runs of Figures 5 and 6 show a single seed for each setting.
