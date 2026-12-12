---
type: paper
title: "Distilling the Knowledge in a Neural Network"
authors: [Geoffrey E. Hinton, Oriol Vinyals, Jeff Dean]
year: 2015
venue: "Deep Learning Workshop at NIPS 2014"
arxiv: "1503.02531"
summary: Introduces distillation, training a small model on the temperature-softened outputs of a large model or an ensemble, and reports that it transfers much of the ensemble's accuracy to a single model.
review: draft
---

## What it shows

- A trained classifier's full output distribution, not only its predicted class, carries information about how it generalizes, and a small model can be trained on it: the paper calls these *soft targets* and the procedure *distillation*.
- Raising the temperature of the final softmax softens the targets, and at high temperature matching the soft targets is equivalent to matching the logits of the teacher.
- On MNIST, a small network whose only regularizer is the task of matching the soft targets of a large regularized network reaches 74 test errors, against 146 for the same small network trained on the hard labels.
- On a speech-recognition acoustic model, distilling an ensemble of 10 networks into a single network of the same size as one member recovers most of the ensemble's improvement in frame accuracy and word error rate.
- With only 3% of the training set, soft targets let the speech model reach 57.0% test frame accuracy where hard targets overfit at 44.5%.

## Limits

The evidence is experimental and on two tasks. The paper gives no generalization bound and no convergence guarantee; it argues that soft targets carry more information per example and less variance in the gradient, and supports this with the experiments. The equivalence of distillation and logit matching is derived in the limit of high temperature, with the logits zero-meaned, and the paper says which of the two effects dominates at lower temperatures is an empirical question. The paper was presented at the Deep Learning Workshop at NIPS 2014; the arXiv posting of 9 March 2015 is the version read here.
