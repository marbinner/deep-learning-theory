---
type: result
summary: "When SGD on a fixed sample has fitted a linear teacher from a small start, the part that each ReLU unit carries is proportional to the square of a number that can be read off from the unit at the start."
rigor: proved
kind: theorem
provenance: published
source: "[[tsikouras2026sgd]]"
locator: "Theorem 2, Section 5; Appendices E and F"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Noiseless linear target]]", "[[Two-layer ReLU network (definition)]]", "[[Small start with signed output weights and no ReLU unit turned far away from its side of a linear teacher]]", "[[Squared loss]]", "[[SGD on single examples drawn with replacement from one fixed sample]]", "[[Sample size and learning rate tied to the accuracy for SGD on a linear teacher]]"]
uses: ["[[SGD on single examples of a fixed sample turns every ReLU unit to the line of a linear teacher before it fits]]"]
models: ["[[Two-layer network]]"]
about: ["[[Neuron alignment and condensation]]", "[[Implicit bias of gradient descent]]"]
review: draft
---

Take the setting, the event and the steps $T_1 < T_2$ of [[SGD on single examples of a fixed sample turns every ReLU unit to the line of a linear teacher before it fits]]. For unit $j$, with output weight $a_j$ of sign $s_j$ at the start, define from the start

$$G_j = \tfrac12 \bigl( \lvert a_j \rvert + s_j v^\top w_j \bigr), \qquad \nu_j = \frac{G_j^2}{\sum_{i \,:\, s_i = s_j} G_i^2} .$$

So $\nu_j$ is a share: over all units with the same sign the shares add up to one. Then, for every unit $j$:

- At every step from $T_1$ to $T_2$, the share of unit $j$ in the sum of $\lvert a_i \rvert \lVert w_i \rVert$ over the units of its sign equals $\nu_j$ up to a factor between $\mathrm{e}^{-C\varepsilon}$ and $\mathrm{e}^{C\varepsilon}$.
- At step $T_2$, $\lvert a_j \rvert \lVert w_j \rVert$ equals $\beta \sqrt m\, \nu_j$ up to a relative error of $C\varepsilon$.
- At step $T_2$, all weights together are within a relative distance of $C\varepsilon$ of the network with $\lvert a_j \rvert^2 = \beta \sqrt m\, \nu_j$ and $w_j = a_j v$.

**This holds up to step $T_2$ and not beyond.** The data do not choose among the networks that fit. The start does.

```quote
Thus the initialization predicts both the relative share and the fitting-time effective mass of every neuron. It also identifies the balanced aligned representation approached at the fitting time. Phase I establishes these shares up to the stated error, and they change little during Phase II.
```

> [!notation]
> - $a_j$ — the output weight of unit $j$.
> - $G_j$ — the size at the start of the part of unit $j$ that will grow.
> - $\nu_j$ — the share of the teacher that unit $j$ is predicted to carry, among the units with the same sign of the output weight.
> - $C$ — a universal constant.

## Proof

In the source, Section 5 and Appendices E and F. While the network is small, the teacher makes $\lvert a_j \rvert$ and $s_j v^\top w_j$ drive each other. Their sum grows by the same factor for all units, and their difference shrinks. The product $\lvert a_j \rvert \lVert w_j \rVert$ is therefore proportional to $G_j^2$ when the units have turned. Later all units of one sign grow at about the same rate, so the shares are kept.

## Remarks

- For a linear teacher every division among aligned units gives the same function. The result is about which representation is reached, and not about the test error.
- **In simulations** with $n = 2000$, $d = 20$ and 20 runs for each of the widths 4, 16 and 64, the predicted and the observed shares have a correlation of at least $0.948$ on a logarithmic scale. The median error of the logarithm of the share is at most $0.086$ (Section 6).
- The source writes the share as `\lambda_j`. It depends on the direction $v$ of the teacher, so the prediction needs the teacher as well as the start.
