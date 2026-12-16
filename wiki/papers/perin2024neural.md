---
type: paper
title: "On the Ability of Deep Networks to Learn Symmetries from Data: A Neural Kernel Theory"
authors: ["Andrea Perin", "Stephane Deny"]
year: 2024
venue: "Journal of Machine Learning Research (JMLR), accepted version"
arxiv: "2412.11521"
summary: "A neural-kernel theory of learning a cyclic symmetry from partially observed classes, with a spectral error formula and empirical failure of standard architectures on rotated MNIST."
review: draft
---

## What it shows

- Setting: a classification dataset with cyclic-group symmetry where some classes contain full rotation orbits while a leave-out class omits one pose during training; the paper asks whether standard networks extrapolate the symmetry to the missing pose. It trains MLP, ConvNet and ViT-S models on partially observed rotated-MNIST and reports that out-test accuracy on the left-out pose is considerably lower than in-test accuracy for all three, that training longer than 1000 epochs does not improve it ("no grokking happens"), and that increasing the number of sampled angles improves out-test performance (Section 3).
- Proposition 4: on $2N$ points of two interleaved classes ordered so that the Gram matrix is circulant, kernel regression on a missing point has spectral error $\varepsilon = \nu_N^{-1} / \langle \nu^{-1} \rangle$, where $\nu_N$ is the eigenvalue of the largest frequency and $\langle \nu^{-1} \rangle$ is the average inverse eigenvalue over all frequencies.
- Lemma 5 and Lemma 6 identify when the Gram matrix is circulant: a stationary kernel over two geometrically interleaved cyclic orbits, and a dot-product kernel over a single cyclic orbit. The paper argues from the spectral formula that generalization succeeds only when local class structure dominates the non-local symmetry-induced structure; in the kernel limit, increasing orbit density or class separation lowers the spectral error (Section 4.3).
- The theory is extended to any finite group, including non-abelian groups (Theorem 15 in Appendix C), and applied to equivariant architectures: a convolutional network with global average pooling has constant kernel on a translation orbit and perfect generalization in the leave-out task (Section 4.6), while a fully connected convolutional network behaves like the non-equivariant kernel (Section 4.6.3).
- The paper concludes that conventional deep networks trained with supervision "lack a mechanism to learn symmetries that have not been explicitly embedded in their architecture a priori", and that generalization can occur when the kernel's local structure makes the missing point close to same-class points in feature space.

## Limits

- The theory is set in the infinite-width neural tangent kernel (lazy) regime with squared loss and kernel regression (Sections 1 and 4, and the discussion in Section 5); the authors state that they cannot exclude that finite-width networks in feature-learning regimes could learn symmetries in other settings.
- The spectral-error theorem is stated for two interleaved classes on a single cyclic orbit or for two orbits; applying it to pairs of rotated-MNIST digit orbits requires an explicit circularization of the Gram matrix and a symmetrization of the error, which the paper describes as an approximation not justified a priori (Section 4.4). The empirical failure of finite-width networks is measured on partially observed rotated-MNIST with MLP, ConvNet and ViT-S, not as a sample-complexity separation against an equivariant model.
- The paper's main empirical claim is about extrapolation to a missing pose of a class, not about recovering the group from data or bounding the sample complexity of a symmetry-aware learner; the group order and the number of sampled angles enter through the kernel spectrum.
- The authors note that their analysis focuses on symmetries acting in the data space and on the discrete cyclic group in the main text, and leave continuous groups, latent-space symmetries and other architectures for future work (Section 5).

> [!notation]
> - $N$ — the number of points in each of the two classes.
> - $\varepsilon$ — the spectral error of kernel regression on a missing point.
> - $\nu$ — the eigenvalue of the circulant Gram matrix at a Fourier frequency; $\nu_N$ is its value at the largest frequency. The source writes it as `\lambda`.
