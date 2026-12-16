---
type: result
summary: In the MNIST multilayer perceptron and CIFAR-10 ResNet9 settings, separately reweighting two Bregman components of a removal group gives higher raw R-squared and rank correlation than scaling the standard group influence estimate.
rigor: empirical
provenance: published
source: "[[choi2026groups]]"
locator: "Section 5.3, Figure 4; Appendix D.1, Table 6"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Group influence measured against the proximal Bregman response function]]"]
unreported: [initialization]
uses: ["[[The linearized group influence objective is a Bregman centroid objective]]", "[[Effect of removing a group of training examples]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Influence functions and data attribution]]"]
review: draft
---

In the MNIST multilayer perceptron and CIFAR-10 ResNet9 settings of [[choi2026groups]], partition a removal group into two clusters, keep the component directions fixed and optimize their two coefficients under the E2 quadratic correction; the paper calls this Euclidean Joint E2, and an approximation that uses only within-component curvature is Euclidean Intra E2. Against the nonlinear PBRF change, the two-component estimates improve the median query-wise raw $R^2$ and Spearman correlation over single-component E2, which scales the standard group influence direction by one coefficient. At 10% removal on MNIST the median raw $R^2$ is 0.993 for single-component E2, 0.995 for Joint E2 and 0.994 for Intra E2; at 1% removal on CIFAR-10 ResNet9 the corresponding values are 0.965, 0.975 and 0.974 (Section 5.3, Figure 4).

```quote
Although GI already ranks groups accurately, consistent with Koh et al. (2019), single-component E2 improves raw $R^{2}$ over GI on all three models.
Joint E2 further raises median raw $R^{2}$ from $0.891$ to $0.945$ on Dogfish and from $0.965$ to $0.975$ on ResNet9; Intra E2 reaches $0.945$ and $0.974$, respectively.
On MNIST, where single-component E2 already achieves $0.993$, Joint and Intra E2 reach $0.995$ and $0.994$.
[...] Thus, separately reweighting the component contributions improves on rescaling the aggregate direction alone.
```

## Method

The models, training protocol, 100 fixed queries per dataset and damped generalized Gauss-Newton/PBRF evaluation follow those of [[Projected Bregman information is associated with the squared error of a group influence estimate]]. At 10% removal on MNIST and 1% removal on CIFAR-10 ResNet9, each of 100 random removal groups is partitioned into $k=2$ components by clustering the raw gradients with Euclidean distances. With the component directions fixed, Joint E2 minimizes the quadratic objective that adds the reweighted group's GGN curvature to the linearized group objective and jointly optimizes both coefficients; Intra E2 keeps only the within-component curvature terms. Raw $R^2$ and Spearman correlation are computed across the 100 groups for each fixed query against the nonlinear PBRF loss change, and the median over queries is reported (Sections 4.1, 4.2 and 5.3). The quoted passage reports all three models of the source; this note states the two whose datasets and architectures have pages in the wiki.

## Remarks

- The component directions are fitted once on the training side and reused across queries; the E2 coefficient solve is a reduced-space quadratic correction, not retraining (Section 4.1).
- The gain is measured against the PBRF reference and over the three models, removal ratios and 100 queries of the source; the paper reports no guarantee for other settings. Its Appendix D.1 Table 6 records that at 30% removal on MNIST the Intra E2 variant lowers raw $R^2$ significantly while improving Spearman correlation, so the approximation is not uniformly preferable.
