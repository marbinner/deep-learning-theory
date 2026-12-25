---
type: paper
title: "Optimizer-dependent training dynamics converge to the same one-third optimal data scaling"
authors: [Hyunseok Lee, Mihir Basil, Yizhou Liu, Jeff Gore]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.37745"
summary: Finds in a softmax layer trained online on a teacher's hard labels that seven optimizers lower the loss at different rates per step, while the loss at the best learning rate falls close to the inverse cube root of the number of samples.
review: draft
---

## What it shows

The model is one softmax layer with weight matrix $W$, trained with the cross-entropy loss on fresh isotropic inputs that a fixed teacher of the same form labels with its largest logit.

- **The radial gradient is loss minus entropy** (Appendix B.3, Eq. (8)). The paper states as an exact identity for each example of the softmax cross-entropy, without writing out a derivation, that

$$\operatorname{tr}\bigl(W^\top \nabla R(W)\bigr) = R(W) - \mathbb{E}\,[h(x)] .$$

The derivative of the loss in the Frobenius norm of $W$, at a fixed direction of $W$, is this quantity divided by the norm.

- **Growth of the norm under SGD** (Eq. (9)). In one step the mean change of the squared Frobenius norm of $W$ is $-2\eta$ times the same quantity, plus a term from the minibatch noise, $\eta^2/B$ times the trace of the covariance of the gradient of one example. Late in training, and to leading order, the sum is $2\eta R(W)$. The growth measured in the runs is 1.03 times this in the median (Table 5).
- The loss splits into a radial part, which a perfectly aligned student of the same norm would still pay, and a tangential part from misalignment. Each decays as a power of the number of steps. A scaling argument gives that twice the first exponent plus the second is one, which SGD, Adam, Muon and four further optimizers satisfy within a few percent (Section 3, Appendix E).
- From this relation follows the exponent one third for the loss at the best learning rate, whatever the optimizer (Theorem 2). The tangential part is computed by balancing curvature against noise in a stationary state, in the manner of [[mandt2017stochastic]]; the paper also names [[yaida2019fluctuation]] here (Appendix A).

## Limits

- The analysis of the norm and of the two parts of the loss is to leading order at a large norm. It assumes a quasi-stationary misalignment and a scaling form for the preconditioner of an adaptive optimizer, whose exponents are measured and not derived (Appendices C and D).
- The setting is one layer, hard labels and no weight decay, and the analysis assumes isotropic inputs (Section 5). In runs with a power-law input spectrum the exponent of the best loss stays close to one third, under strong anisotropy only at larger budgets (Appendix J). If fewer inputs lie close to the decision boundaries, the exponent of the best loss is larger than one third (Appendix F).
- SignGD reaches the exponent one third only if the batch size is tuned as well (Section 3).

> [!notation]
> - $h(x)$ — the entropy of the softmax output of the student on the input $x$.
