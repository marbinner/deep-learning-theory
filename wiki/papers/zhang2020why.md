---
type: paper
title: "Why gradient clipping accelerates training: A theoretical justification for adaptivity"
authors: ["Jingzhao Zhang", "Tianxing He", "Suvrit Sra", "Ali Jadbabaie"]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1905.11881"
summary: Introduces a smoothness condition whose local constant grows with the gradient norm, and proves that clipped gradient descent can converge arbitrarily faster than gradient descent with a fixed step size under it.
review: draft
---

## What it shows

- Measures the local smoothness of the training objective along the trajectory of an AWD-LSTM on Penn Treebank and a ResNet20 on CIFAR-10, and reports that it varies greatly and is positively correlated with the gradient norm, strongly so in language modelling (Section 2 and Figures 1 to 3).
- Defines a function to be `(L_0,L_1)`-smooth when the norm of its Hessian at a point is at most `L_0` plus `L_1` times the norm of its gradient there, a condition that holds for polynomials of degree at least three, such as `x^3`, that are not Lipschitz smooth, and is strictly weaker than a global Lipschitz bound (Definition 1 and Lemma 2).
- Proves that clipped gradient descent reaches a point whose gradient has norm at most `ε` in at most `20L_0(f(x_0)-f*)/ε^2 + 20 max{1,L_1^2}(f(x_0)-f*)/L_0` iterations under that condition, lower bounded and twice differentiable, with a step size `1/(10L_0)` and a clipping threshold chosen from `L_0` and `L_1` (Theorem 3).
- Proves that gradient descent with a fixed step size needs at least `L_1 M(f(x_0)-f*-5ε/8)/(8ε^2(log M+1))` iterations on the same class when the gradient norm is bounded by `M` on the sublevel set, and concludes that clipped gradient descent can be arbitrarily faster when `L_1 M` is large (Theorem 4 and Remark 5).
- Gives the stochastic counterparts: clipped stochastic gradient descent under bounded noise converges at a rate that improves on stochastic gradient descent's dependence on `M` (Theorems 7 and 8).
- Reports that clipping accelerates the training loss of an AWD-LSTM on Penn Treebank and a ResNet20 on CIFAR-10, and reaches 95.2 per cent test accuracy for ResNet20 in 200 epochs (Introduction and Section 5; Figure 4).

## Limits

- The smoothness measurements are on two training runs and are correlations along one trajectory, not a theorem that a network's objective satisfies the condition everywhere; the paper proposes the linear form for simplicity and says that a positive correlation would suffice (Remark 1).
- The clipped algorithm's step size and clipping threshold in Theorem 3 are set from the unknown constants `L_0` and `L_1`, so the theorem is a statement about a tuned algorithm, not about the thresholds used in practice.
- The lower bound for gradient descent assumes the gradient norm is bounded on the sublevel set, and the paper says that this assumption is necessary, as its lower bound for fixed-step gradient descent reveals (Assumption 4 and Theorem 4); the comparison between clipped and unclipped gradient descent is made inside that class.
- The theorem is about reaching a point with small gradient norm, not about the loss reached, the solution selected, or generalization; the reported test accuracy is an experiment.
