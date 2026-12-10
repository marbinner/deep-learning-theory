---
type: paper
title: "Average gradient outer product as a mechanism for deep neural collapse"
authors: [Daniel Beaglehole, Peter Súkeník, Marco Mondelli, Mikhail Belkin]
year: 2024
venue: "arXiv preprint (published in Advances in Neural Information Processing Systems 37 (NeurIPS 2024), Main Conference Track, DOI 10.52202/079017-4156)"
arxiv: "2402.13728"
summary: "Shows that projection onto the average gradient outer product induces deep neural collapse in the Deep Recursive Feature Machine, proves it in a high-dimensional limit, and finds the collapse of trained networks in their weight structure."
review: draft
---

## What it shows

- The Deep Recursive Feature Machine (Algorithm 1), a deep kernel machine that at each layer fits a kernel ridgeless regression, projects the data onto the square root of the average gradient outer product of the fit, and applies a random feature map, exhibits deep neural collapse: within-class variability goes to zero and the class means form a simplex equiangular tight frame (Sections 4 and 5).
- Theorem 5.3: in a high-dimensional setting with centered kernels that are a small linear perturbation of the dot-product kernel, the Gram matrix of the Deep RFM features converges exponentially, at a rate that can be made arbitrarily close to $1$ per layer, to the collapsed Gram matrix of the one-hot labels, up to an error of order $\widehat{\lambda}^2 / \lambda_{\mathrm{map}}^2$ (the source writes the labels as `Y`, the two perturbation parameters as `$\widehat{\lambda}$` and `$\lambda_{\mathrm{map}}$`).
- Theorem 5.4: the unique optimal solution of the relaxed parametrized kernel ridge regression objective is the collapsed kernel matrix, the Gram matrix of the one-hot labels, so neural collapse is an implicit bias of kernel learning over the choice of kernel.
- In MLP, VGG and ResNet networks trained by stochastic gradient descent with small initialization, the right singular structure of the weights (the singular vectors times the singular values, `S_l V_l^T` in the source) causes most of the per-layer drop of the within-class-to-between-class variability ratio; via the neural feature ansatz this reads as projection onto the average gradient outer product (Section 6). The equiangular-tight-frame property of the class means (DNC2) appears only in the final layer in this regime.
- Proposition A.1 (from Cho and Saul 2009): a random ReLU feature map separates nearby points, so the random feature map of Deep RFM cannot induce the within-class variability collapse; empirically it worsens the metric.

## Limits

- The theorem is about the Deep RFM, a kernel machine, not about a trained neural network; the step from the machine to the network goes through the neural feature ansatz, which the paper treats as empirically supported (correlations of about $0.74$ at the end of training) rather than proved.
- The asymptotic analysis takes the input dimension at least the number of samples and the initial Gram matrix full rank, and the kernels as exactly a linear perturbation; these are conditions, not measurements on the networks of Section 6.
- The measurements of Section 6 are of one metric (the trace ratio of within-class to between-class variability) in one training regime (small initialization, stochastic gradient descent); the paper itself notes that the equiangular-tight-frame property needs the large-initialization regime of earlier work.