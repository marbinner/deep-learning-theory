---
type: result
summary: Under an additive energy distribution with compositional shift, compositional risk minimization matches the test posterior on the discrete affine hull, and random training groups span the product with high probability.
rigor: proved
kind: theorem
provenance: published
source: "[[mahajan2024compositional]]"
locator: "Theorems 2 and 3"
assumes: ["[[Additive energy distribution under compositional shift]]"]
independent-of: [initialization]
shows: ["[[Compositional generalization (definition)]]"]
uses: ["[[Discrete affine hull (definition)]]"]
models: []
architectures: []
about: ["[[Compositional generalization]]"]
review: draft
---

Under an additive energy distribution and a compositional shift, consider the discrete affine hull of the training attribute vectors, the attribute vectors whose one-hot concatenations lie in the affine hull of the training vectors' encodings. The result concerns the additive energy classifier family of [[mahajan2024compositional]]: the classifier logits have the additive energy form with a learned energy vector and a learned offset for each attribute combination (equations 7 and 10 of the paper). Theorem 2 of [[mahajan2024compositional]] proves that, if the test attribute support lies inside this hull, the training-time classifier matches the training posterior on every training group, and the test attribute prior is known, then the compositional risk minimization classifier matches the test posterior on every test group, including unseen combinations. Theorem 3 proves that if the training attribute vectors are drawn uniformly at random from all attribute combinations, the alphabet size is sufficiently large, and the number of vectors is at least twice a constant times the sum of the number of attributes times the alphabet size and the alphabet size times the logarithm of the alphabet size, then the discrete affine hull contains every combination with probability greater than one minus the reciprocal of that constant. The paper states that confinement to the discrete affine hull is necessary for this extrapolation (Appendix D.6).

```quote
Consider the setting where $p(.|z)$ follows AED $\forall z\in{\mathcal{Z}^{\times}}$, $\mathcal{Z}^{\mathsf{train}}$ comprises of $s$ attribute vectors $z$ drawn uniformly at random from ${\mathcal{Z}^{\times}}$, and the test distribution $q$ satisfies compositional shift characterization with $\mathcal{Z}^{\mathsf{test}}=\mathcal{Z}^{\times}$. If $s\geq 2c(md+d\log(d))$, where $d$ is sufficiently large, $\hat{p}(z|x)=p(z|x),\forall z\in\mathcal{Z}^{\mathsf{train}},\forall x\in\mathbb{R}^{n}$, $\hat{q}(z)=q(z),\forall x\in{\mathcal{Z}^{\times}}$, then the output of CRM (equation 10) matches the test distribution, i.e., $\hat{q}(z|x)=q(z|x)$, $\forall z\in{\mathcal{Z}^{\times}},\forall x\in\mathbb{R}^{n}$, with probability greater than $1-\frac{1}{c}$.
```

## Proof

The extrapolation is proved in Appendix D.1 and D.2 of [[mahajan2024compositional]] via the linearity of the additive energy in the one-hot attribute encoding; the random-group guarantee is proved in Appendix D.3 and D.4 by a coupon-collector-style argument that expands the affine hull one attribute value at a time.

## Remarks

- Theorem 1 of the same paper proves the analogous exact extrapolation for conditional density estimation on the discrete affine hull (Section 3.2).
- The paper reports experiments on image and text datasets with held-out groups where the compositional risk minimization classifier is more robust than ERM, group DRO and logit-adjustment baselines, and where extrapolating the bias term is necessary (Section 5).
- The published theorem requires the classifier to fit the training posterior exactly and the test group prior to be known; the paper notes that a uniform prior is used when it is unknown, and that the exact training fit is an idealized condition.
