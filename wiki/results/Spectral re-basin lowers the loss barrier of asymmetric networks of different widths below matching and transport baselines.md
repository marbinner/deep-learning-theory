---
type: result
summary: On asymmetric networks of different widths whose permutation symmetries are broken, spectral re-basin reaches the lowest midpoint test loss barriers among the compared alignment methods on MNIST, CIFAR-10 and ogbn-arXiv.
rigor: empirical
provenance: published
source: "[[lin2026spectral]]"
locator: "Section 5.3, Figures 5 and 6"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[ogbn-arXiv]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Graph neural networks]]"]
shows: ["[[Linear mode connectivity]]"]
quantity: ["[[Loss barrier along a linear path]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Two networks of the same asymmetric architecture family but of different widths, trained with independently sampled symmetry-breaking masks and constants, are aligned layer by layer by [[lin2026spectral]]'s spectral re-basin — the map of each layer is the least-squares solution of a spectral objective that couples the weights or activations of the two networks with the commutation of their graph shift operators — and the midpoint test loss barrier of the straight path between the rebased model and the target is compared with the barriers of the other alignment methods. On multilayer perceptrons matching a width of 128 to a width of 256 on [[MNIST]], on ResNet20 matching width multipliers $\times 4$ to $\times 8$ on [[CIFAR-10]], and on graph neural networks matching a width of 128 to a width of 256 on [[ogbn-arXiv]], the activation-based variant of spectral re-basin reaches the lowest midpoint test loss barrier on CIFAR-10 and ogbn-arXiv and stays competitive on MNIST, while the weight-based variant is consistently strong; activation matching and optimal transport fusion recover only part of the connectivity on MNIST, and the covariance-based variants remain less effective even with regularisation. Weight matching is excluded from the comparison because the permutation symmetries it exploits are explicitly broken in these networks.

```quote
Finally, we consider matching asymmetric networks of different widths, where the usual parameter symmetries are explicitly broken [...]. We consider a harder setting: the two endpoints have different widths and are trained with independently sampled symmetry-breaking masks and constants. [...] Fig. 6 shows that width mismatch remains a nontrivial challenge even for asymmetric networks. Our methods substantially reduce the barrier. The activation-based variant achieves the lowest barriers on the more challenging CIFAR-10 and ogbn-arXiv benchmarks while remaining competitive on MNIST. Our weight-based variant is also consistently strong. By comparison, activation matching and OT fusion recover only part of the connectivity (on MNIST), while CCA-based variants remain less effective even with regularisation.
```

## Method

The two endpoints are trained independently, with different widths and different symmetry-breaking masks and constants, so they differ in width, random initialization and the mechanism that breaks the parameter symmetries. Each layer is represented as a graph of its neurons, built from the layer's weights or from its activations on the training data, with the normalized graph Laplacian as the graph shift operator; the layerwise map is the closed-form least-squares solution of the spectral objective that aligns the features and penalizes the commutator of the two shift operators, over a truncated spectrum. The quantity the source reports for these experiments is the signed midpoint excess — the test loss at the midpoint minus the mean of the two endpoint test losses, as in its equation (71) — and the baselines that are not designed for cross-width matching are applied to zero-padded, function-preserving expansions of the narrower endpoint. The setup is as reported in Section 5.3 and Appendix J of the source, which reports eight independently trained model pairs per setting and a 30-trial Optuna study per setting and variant for the spectral maps; the source does not report the training loss of the asymmetric experiments or the optimizer that trains the endpoints.

## Remarks

- The finding is empirical: the barriers are measurements on the listed architectures, datasets and widths, not theorems. The bound of [[The loss barrier of a linear path between two networks is at most an eighth of the curvature bound times the sum of the squared layerwise deviations]] says what would make the barrier small — a small alignment residual and a curvature bound along the segment — and the source reports that its methods reduce the measured barrier.
- The comparison excludes weight matching by construction: the source says the permutation symmetries exploited by weight matching are explicitly broken in asymmetric networks, so weight matching is not among the methods compared; activation matching, OT fusion and CCA merge are. The claim is therefore about the methods that can be applied at all in this setting.
- The activation-based variant is data dependent: its correspondences are estimated on the training data of the alignment set, and the source notes that they may deteriorate on unseen or distribution-shifted inputs (Section 6).
- The source reports the signed midpoint excess, not the whole curve; Figure 5 of the source shows the test loss along the interpolation path for one setting, asymmetric ResNet20 $\times 4 \to \times 8$ on CIFAR-10.
- The setting is the hardest of the three the source reports: the networks differ in width, initialization and symmetry-breaking mechanism at once. The same-width and identical-architecture settings of Sections 5.1 and 5.2 of the source report midpoint accuracy rather than a barrier, and are not part of this finding.
- The source reports the signed midpoint excess of the last two remarks; the wiki's [[Loss barrier along a linear path|loss barrier]] is the largest excess above the linear interpolation of the endpoint losses. The two differ unless the endpoint losses are equal; the source does not report how close the endpoint losses of its trained models are, and the sign of the midpoint excess does not by itself bound the whole path.