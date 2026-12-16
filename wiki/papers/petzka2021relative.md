---
type: paper
title: "Relative Flatness and Generalization"
authors: [Henning Petzka, Michael Kamp, Linara Adilova, Cristian Sminchisescu, Mario Boley]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2001.00939"
summary: Defines relative flatness, invariant to layerwise and neuronwise reparameterizations, connects it to feature robustness and generalization, and reports strong empirical correlation.
review: draft
---

## What it shows

- Decomposes the generalization gap into a representativeness term and a feature robustness term, using the identity that multiplying features by a matrix corresponds to perturbing the parameter matrix by the product of the parameters and that matrix (Section 2 and Equation 1).
- Defines relative flatness (Definition 3) as the sum over parameter blocks of the inner product of the parameters in the blocks times the trace of the corresponding Hessian block, with the loss evaluated on the feature representation of the training sample. For ordinary least squares with squared loss it reduces to a ridge penalty proportional to the squared norm of the parameters.
- Shows that relative flatness is invariant under layerwise reparameterizations and, after a variance preprocessing of the feature layer, under neuronwise reparameterizations as well (Theorem 4).
- Under locally constant labels in feature space, relative flatness approximates feature robustness (Theorem 5); if the data is also representative, this yields a generalization bound with a factor of relative flatness divided by twice the feature-space dimension $m$, and a sample-size prefactor $|S|^{-2/(4+m)}$ (Theorem 6 and Appendix D.4).
- In experiments with LeNet5 on CIFAR-10, across 110 local minima obtained with different learning rates, batch sizes, initializations and optimizers (SGD, Adam, RMSProp), relative flatness has a higher correlation with the generalization gap than the trace of the loss Hessian, the Fisher-Rao norm, a PAC-Bayes flatness measure and the weight norm (Section 6, Figure 5). After layerwise reparameterizations of the trained networks, relative flatness and the Fisher-Rao norm remain unchanged while the correlation of the other measures declines (Figure 7 and Appendix C.2).

## Limits

- The theoretical connection requires a smooth density on the feature space, approximately locally constant labels around the training examples, and representativeness of the sample; the paper states that flatness need not correlate with generalization when labels are not locally constant (Section 6 and Appendix B).
- The generalization bound depends on the dimension of the chosen feature space, and the paper notes the curse of dimensionality in the density-estimation step.
- Relative flatness is computed for a chosen layer decomposition of the network into a feature map and a classifier; the paper evaluates the penultimate layer and reports a weaker but still positive correlation for another layer (Appendix C.2).
- The empirical comparison is on one architecture (LeNet5) and one dataset (CIFAR-10), although the 110 minima vary the optimizer and hyperparameters.
