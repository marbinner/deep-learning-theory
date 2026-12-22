---
type: paper
title: "Emergent One-Third Scaling Law as Attention Tries to Concentrate"
authors: [Yizhou Liu, Sara Kangaslahti, Jeff Gore]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.32100"
doi:
summary: "Argues that a softmax that has to become almost one-hot makes the loss fall as the inverse cube root of training time whatever the data, and finds exponents near one third in Pythia and OLMo-2 checkpoints."
review: draft
---

## What it shows

- **Theorem 1**: if a softmax points in the direction of a much colder teacher and the data contain near ties, any regular loss is of the order of one over the scale of its logits ([[Every regular loss of an aligned softmax falls as one over the scale of its logits]]).
- **Section 3**: if this scale follows gradient flow, it grows as $t^{1/3}$ and the loss falls as $t^{-1/3}$. The softmax may be in the middle of the network, as in an attention head ([[The loss of a growing softmax falls as the inverse cube root of training time]]).
- **Section 2 and Appendix A**: small models with one gate and one output layer follow lines of slope $-1/3$, for gradient descent and for Adam, when the teacher has a cold softmax.
- **Section 4**: the loss of Pythia and OLMo-2 checkpoints above a fitted constant has exponents close to $1/3$, and the logits of many attention heads grow along a line of slope $1/3$ ([[The loss of Pythia and OLMo-2 models above a fitted floor falls with an exponent near one third in training time]]).

## Limits

- The law of the training time is not proved. It takes for granted that the student is aligned with its teacher and that the rest of the network has converged.
- The analysis leaves out the noise of the gradient and the optimizer (Section 6).
- The exponents of the language models depend on a constant that is fitted for each model. The growth of the attention logits is compared with a line by eye.
- The exponent is one in training time. The paper carries it over to the amount of data for runs that use each example once with a fixed shape of the schedule (Section 5). It says nothing about the exponent in the number of parameters.
