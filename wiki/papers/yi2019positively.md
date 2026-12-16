---
type: paper
title: "Positively Scale-Invariant Flatness of ReLU Neural Networks"
authors: [Mingyang Yi, Qi Meng, Wei Chen, Zhi-ming Ma, Tie-Yan Liu]
year: 2019
arxiv: "1903.02237"
summary: Shows standard weight flatness measures are not invariant to positive rescaling of hidden ReLU neurons, defines PSI-flatness on basis path values, and studies its generalization relation.
review: draft
---

## What it shows

- A positively scaling transformation multiplies the incoming weights of a hidden ReLU neuron by a positive constant and divides its outgoing weights by the same constant; the network computes the same function (Section 3).
- Theorem 3.1 states that a measure of a ReLU network that is not invariant to all such positive rescalings takes different values on two parameter vectors that compute the same function, and Theorem 3.2 shows that the three standard weight flatness measures are not invariant.
- Basis path values are invariant to positive rescaling and determine the ReLU network output. Definition 4.1 defines PSI-flatness on the vector of basis path values: PSI-epsilon flatness, PSI-trace flatness and PSI-expected flatness; Theorem 4.1 implies they are invariant.
- Theorem 5.1 gives an upper bound on empirical PSI-epsilon flatness for a deep ReLU network in terms of widths, depth and the ratio between the largest and smallest basis path values, under bounded layer-input norms and a Lipschitz loss (Assumptions 5.1 and 5.2). The bound is combined with a perturbed PAC-Bayes inequality in Equation (8).
- On CIFAR-10 with a ReLU PlainNet-18 trained by SGD, the model with batch size 128 reaches 87.78 percent test accuracy and has a flatter PSI-space loss landscape than the model with batch size 2048, which reaches 86.3 percent (Section 6, Figure 3).

## Limits

- The PSI-flatness measure is defined on basis path values of a ReLU network; the theory is for ReLU networks and the experiments use one architecture and one dataset.
- The generalization bound of Theorem 5.1 bounds empirical PSI-epsilon flatness in terms of basis path values; it is not a bound of test error in terms of PSI-flatness alone. The PAC-Bayes inequality of Equation (8) bounds a perturbed generalization error and contains a KL term and a perturbation.
- The empirical comparison is one pair of models from two batch sizes on CIFAR-10, with training losses below 10 to the minus 3 and no reported error bars.
