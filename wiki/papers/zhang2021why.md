---
type: paper
title: "Why flatness does and does not correlate with generalization for deep neural networks"
authors: [Shuofeng Zhang, Isaac Reid, Guillermo Valle Pérez, Ard Louis]
year: 2021
arxiv: "2103.06219"
summary: Shows empirically that flatness can correlate with generalization for vanilla SGD but that Adam and Entropy-SGD can break the correlation, and proposes a function-space prior.
review: draft
---

## What it shows

- Measures a sharpness or flatness proxy proportional to the Frobenius norm of the Hessian on a two-hidden-layer fully connected network and a ResNet-50 for MNIST and CIFAR-10, varying generalization by training on an attack set of mislabeled examples (Section 5.2).
- For vanilla SGD, flatness correlates with generalization but more noisily than the log prior of the learned function, computed from a Gaussian-process approximation to the network's prior over functions (Sections 5.1 and 5.2).
- Changing the optimizer from vanilla SGD to Adam on MNIST and CIFAR-10, or to Entropy-SGD on MNIST, breaks the correlation between flatness and generalization on the fully connected network, while the correlation between the log prior and generalization remains intact (Section 5.3, Figure 4). The source reports that a similar breakdown appears with Hessian-eigenvalue measures and persists under overtraining (Section 5.3 and Appendix I).
- Parameter rescaling produces a sharp spike in the flatness measure while leaving the function and the prior unchanged; the sharpness then decays again under continued SGD training (Section 5.4, Figure 5).
- The paper notes less deterioration when comparing SGD with Adam for ResNet-50 on CIFAR-10, and says the exact nature of these optimizer effects remains subtle (Section 5.3).

## Limits

- The experiments are on small binary subsets of MNIST and CIFAR-10 (500 and 5000 training examples) and on two architectures; the prior is approximated by a Gaussian process or an empirical kernel, which the authors call a technical approximation.
- The paper's flatness proxy is not a reparameterization-invariant measure; the paper uses its failure under rescaling and under optimizer changes as an argument for the function-space prior rather than testing invariant measures.
- The paper says its main empirical finding about the log prior still requires a theoretical underpinning, and its bound is not tight at the level of individual functions (Section 6).
