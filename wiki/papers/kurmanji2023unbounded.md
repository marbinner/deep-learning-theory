---
type: paper
title: "Towards Unbounded Machine Unlearning"
authors: [Meghdad Kurmanji, Peter Triantafillou, Jamie Hayes, Eleni Triantafillou]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2302.09880"
summary: SCRUB, a teacher-student unlearning algorithm that alternates min- and max-steps against a frozen teacher, is evaluated empirically as a top performer across three unlearning applications; the paper gives no theoretical guarantees.
review: draft
---

## What it shows

- A teacher-student unlearning recipe, SCRUB: the student, initialized from the frozen teacher, alternates epochs of updates that push it away from the teacher on the forget set and towards it on the retain set, with a task loss on the retain set, stopping when the forget error has risen without harming the retain error (Section 3.1, Eq. (3)).
- A rewinding variant, SCRUB+R, that stores per-epoch checkpoints and rewinds to the one whose forget error is closest to the error on a held-out validation set drawn from the same distribution as the forget set, to keep the forget error 'just high enough' against membership inference attacks (Section 3.2).
- An empirical evaluation across three applications with application-specific forgetting metrics — removing biases, resolving confusion, user privacy — on ResNet and All-CNN over CIFAR and Lacuna variants, finding SCRUB the most consistent top performer on forget quality with little utility loss and a runtime far below retraining (Sections 5 and 6, Tables 1–28).

## Limits

The paper states that it opts for an empirical approach and that developing theoretical guarantees for its methods is future work (Section 8). Its evaluation is on image classifiers — All-CNN and ResNet-18 on CIFAR-10 and Lacuna-10, and VGG16+BN with almost 138M parameters on CIFAR-100 in Section 13; it says nothing about language models or about unlearning applied repeatedly to a model whose training data changes over time.